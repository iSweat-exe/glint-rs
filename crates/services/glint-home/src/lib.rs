// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Smart home: lights, plugs, switches and sensors of Home Assistant (its
//! local REST API) and Philips Hue (the bridge's local CLIP v2 API), as in
//! OLD/src-tauri/src/home/. Nothing goes through a cloud, and nothing but the
//! local network is ever asked.
//!
//! Each connection is one entry of the Windows Credential Manager: the
//! address and the token (or key) are saved together, so a saved token cannot
//! be sent to another address. A Hue bridge's certificate is pinned at
//! pairing (`glint_platform::http::pin`).
//!
//! A Home Assistant device is named by its entity (`light.kitchen`), a Hue
//! one by `hue:<uuid>`.

#![cfg(windows)]
#![forbid(unsafe_code)]

mod address;
mod hue;
mod mdns;

pub use mdns::Bridge;

use std::sync::Arc;
use std::time::Duration;

use glint_core::feed::Feed;
use glint_platform::{http, secrets};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Light,
    Plug,
    Switch,
    Sensor,
    Binary,
}

/// Which service a device comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    HomeAssistant,
    Hue,
}

impl Source {
    /// "Home Assistant" / "Philips Hue".
    pub fn name(self) -> &'static str {
        match self {
            Source::HomeAssistant => "Home Assistant",
            Source::Hue => "Philips Hue",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    /// `light.kitchen` (Home Assistant) or `hue:<uuid>`.
    pub id: String,
    pub source: Source,
    pub name: String,
    pub kind: Kind,
    pub on: Option<bool>,
    /// 0..1, of a light that is on and dimmable.
    pub level: Option<f32>,
    /// A light with a brightness.
    pub dimmable: bool,
    /// Glint can switch it.
    pub controllable: bool,
    /// What a sensor reads ("21.5 °C").
    pub value: Option<String>,
    pub reachable: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Config {
    /// `scheme://host[:port]`.
    url: String,
    token: String,
}

const SECRET: &str = "home.ha";
const HUE_SECRET: &str = "home.hue";

static FEED: Feed<Vec<Device>> = Feed::new("home", Duration::from_secs(5), read);

/// What the last read could not get, by service: one failing does not hide
/// the other's devices.
static ERRORS: Mutex<Vec<(Source, String)>> = Mutex::new(Vec::new());

fn read() -> Result<Vec<Device>, String> {
    let (ha, hue) = (config(), hue_config());
    if ha.is_none() && hue.is_none() {
        return Err("not connected".into());
    }
    let mut devices = Vec::new();
    let mut errors = Vec::new();
    let mut fail = |source: Source, e: String| {
        log::warn!("home {}: {e}", source.name());
        errors.push((source, e));
    };
    if let Some(c) = ha {
        match request(&c, "/api/states", false)
            .and_then(answer)
            .map(|s| parse(&s))
        {
            Ok(d) => devices.extend(d),
            Err(e) => fail(Source::HomeAssistant, e),
        }
    }
    if let Some(c) = hue {
        match hue::devices(&c) {
            Ok(d) => devices.extend(d),
            Err(e) => fail(Source::Hue, e),
        }
    }
    let all_failed = devices.is_empty() && !errors.is_empty();
    let message = errors
        .iter()
        .map(|(s, e)| format!("{}: {e}", s.name()))
        .collect::<Vec<_>>()
        .join(" · ");
    *ERRORS.lock() = errors;
    if all_failed {
        return Err(message);
    }
    // What can be switched first.
    devices.sort_by_key(|d| (!d.controllable, d.name.to_lowercase()));
    Ok(devices)
}

/// The devices of every connected service, those that can be switched first.
pub fn devices() -> Option<Arc<Vec<Device>>> {
    FEED.get()
}

pub fn error() -> Option<String> {
    FEED.error()
}

/// A service that failed while the other one answered.
pub fn errors() -> Vec<(Source, String)> {
    ERRORS.lock().clone()
}

fn config() -> Option<Config> {
    serde_json::from_str(&secrets::get(SECRET)?).ok()
}

fn hue_config() -> Option<hue::Config> {
    let c: hue::Config = serde_json::from_str(&secrets::get(HUE_SECRET)?).ok()?;
    glint_platform::http::pin::expect(&c.ip, &c.fp);
    Some(c)
}

/// Where Home Assistant is, when connected.
pub fn connected() -> Option<String> {
    config().map(|c| c.url)
}

/// The paired Hue bridge.
#[derive(Clone, Debug, PartialEq)]
pub struct BridgeInfo {
    pub ip: String,
    pub name: String,
}

pub fn bridge() -> Option<BridgeInfo> {
    let c: hue::Config = serde_json::from_str(&secrets::get(HUE_SECRET)?).ok()?;
    Some(BridgeInfo {
        ip: c.ip,
        name: c.name,
    })
}

/// Either service is connected.
pub fn any_connected() -> bool {
    connected().is_some() || bridge().is_some()
}

/// A connection being tried, or why the last one failed.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Attempt {
    #[default]
    None,
    Trying,
    Failed(String),
}

static ATTEMPT: Mutex<Attempt> = Mutex::new(Attempt::None);

pub fn attempt() -> Attempt {
    ATTEMPT.lock().clone()
}

fn set_attempt(a: Attempt) {
    *ATTEMPT.lock() = a;
    glint_core::feed::changed();
}

/// Checks the address and the token, in the background, and keeps them.
pub fn connect(address: &str, token: &str) {
    let (address, token) = (address.to_string(), token.trim().to_string());
    set_attempt(Attempt::Trying);
    std::thread::spawn(move || {
        let done = try_connect(&address, token);
        set_attempt(match done {
            Ok(()) => Attempt::None,
            Err(e) => Attempt::Failed(e),
        });
        FEED.clear();
    });
}

fn try_connect(address: &str, token: String) -> Result<(), String> {
    let url = address::parse(address)?.url();
    if token.is_empty() {
        return Err("paste a long-lived access token".into());
    }
    let c = Config { url, token };
    // Needs the token.
    let info = answer(request(&c, "/api/config", false)?)?;
    if info.get("version").is_none() {
        return Err("this does not look like Home Assistant".into());
    }
    secrets::set(
        SECRET,
        &serde_json::to_string(&c).map_err(|e| e.to_string())?,
    )
}

pub fn forget() {
    secrets::delete(SECRET);
    set_attempt(Attempt::None);
    FEED.clear();
}

// ---------------------------------------------------------------- Hue

/// Looking for bridges, pairing with one.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Pairing {
    #[default]
    Idle,
    /// Asking the network.
    Searching,
    /// What the search found (maybe nothing).
    Found(Vec<Bridge>),
    /// Waiting for the button of the bridge at this address.
    Waiting {
        ip: String,
        left: Duration,
    },
    Failed(String),
}

static PAIRING: Mutex<Pairing> = Mutex::new(Pairing::Idle);
/// Bumped to end a pairing loop that is running.
static PAIR_RUN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The bridge accepts new apps for 30 s after its button is pressed.
const PAIR_WINDOW: Duration = Duration::from_secs(45);

pub fn pairing() -> Pairing {
    let mut p = PAIRING.lock().clone();
    // The seconds left are counted at each look.
    if let Pairing::Waiting { left, .. } = &mut p
        && let Some(until) = *PAIR_UNTIL.lock()
    {
        *left = until.saturating_duration_since(std::time::Instant::now());
    }
    p
}

static PAIR_UNTIL: Mutex<Option<std::time::Instant>> = Mutex::new(None);

fn set_pairing(p: Pairing) {
    *PAIRING.lock() = p;
    glint_core::feed::changed();
}

/// Asks the network for bridges (mDNS), in the background.
pub fn search_bridges() {
    PAIR_RUN.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    set_pairing(Pairing::Searching);
    std::thread::spawn(|| {
        set_pairing(match mdns::discover() {
            Ok(found) => Pairing::Found(found),
            Err(e) => Pairing::Failed(e),
        });
    });
}

/// Pairs with the bridge at `ip`: tries every 2.5 seconds while the user
/// walks to the bridge, until its button is pressed or the window closes.
pub fn pair(ip: &str) {
    let ip = match hue::parse_ip(ip) {
        Ok(ip) => ip.to_string(),
        Err(e) => return set_pairing(Pairing::Failed(e)),
    };
    use std::sync::atomic::Ordering::SeqCst;
    let me = PAIR_RUN.fetch_add(1, SeqCst) + 1;
    let until = std::time::Instant::now() + PAIR_WINDOW;
    *PAIR_UNTIL.lock() = Some(until);
    set_pairing(Pairing::Waiting {
        ip: ip.clone(),
        left: PAIR_WINDOW,
    });
    std::thread::spawn(move || {
        let mut step = 0u32;
        while PAIR_RUN.load(SeqCst) == me && std::time::Instant::now() < until {
            if step.is_multiple_of(5) {
                match hue::pair(&ip) {
                    Ok(config) => {
                        if PAIR_RUN.load(SeqCst) != me {
                            return;
                        }
                        let saved = serde_json::to_string(&config)
                            .map_err(|e| e.to_string())
                            .and_then(|t| secrets::set(HUE_SECRET, &t));
                        set_pairing(match saved {
                            Ok(()) => Pairing::Idle,
                            Err(e) => Pairing::Failed(e),
                        });
                        FEED.clear();
                        return;
                    }
                    Err(e) if e == hue::PRESS => {}
                    Err(e) => {
                        if PAIR_RUN.load(SeqCst) == me {
                            set_pairing(Pairing::Failed(e));
                        }
                        return;
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(500));
            step += 1;
            // The seconds left on screen.
            if step.is_multiple_of(2) {
                glint_core::feed::changed();
            }
        }
        if PAIR_RUN.load(SeqCst) == me {
            set_pairing(Pairing::Failed("the button was not pressed in time".into()));
        }
    });
}

/// Stops looking or pairing.
pub fn cancel_pairing() {
    PAIR_RUN.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    set_pairing(Pairing::Idle);
}

/// Forgets the paired bridge and its key.
pub fn forget_bridge() {
    if let Ok(c) =
        serde_json::from_str::<hue::Config>(&secrets::get(HUE_SECRET).unwrap_or_default())
    {
        glint_platform::http::pin::forget(&c.ip);
    }
    secrets::delete(HUE_SECRET);
    cancel_pairing();
    FEED.clear();
}

/// Switches a device.
pub fn set(id: &str, on: bool) {
    change(id, on, None);
}

/// Dims a light (0..1; 0 turns it off).
pub fn set_level(id: &str, level: f32) {
    change(id, level > 0.0, Some(level));
}

fn change(id: &str, on: bool, level: Option<f32>) {
    FEED.update(|all| {
        if let Some(d) = all.iter_mut().find(|d| d.id == id) {
            d.on = Some(on);
            d.level = level.filter(|_| on).or(d.level.filter(|_| on));
        }
    });
    let id = id.to_string();
    std::thread::spawn(move || {
        if let Err(e) = send_change(&id, on, level) {
            log::warn!("home: {e}");
        }
        FEED.refresh();
    });
}

fn send_change(id: &str, on: bool, level: Option<f32>) -> Result<(), String> {
    if let Some(light) = id.strip_prefix("hue:") {
        let c = hue_config().ok_or("no Hue bridge is paired")?;
        return hue::set(&c, light, on, level);
    }
    let c = config().ok_or("not connected")?;
    let (path, body) = service(id, on, level)?;
    answer(request(&c, &path, true)?.json(body.to_string())).map(|_| ())
}

/// The service that does it, and what it is told.
fn service(id: &str, on: bool, level: Option<f32>) -> Result<(String, Value), String> {
    let domain = domain(id).ok_or("unknown device")?;
    if !controllable(domain) {
        return Err("this device cannot be switched".into());
    }
    let mut body = json!({ "entity_id": id });
    if let Some(l) = level.filter(|_| on && domain == "light") {
        body["brightness_pct"] = json!((l.clamp(0.01, 1.0) * 100.0).round() as u32);
    }
    let verb = if on { "turn_on" } else { "turn_off" };
    Ok((format!("/api/services/{domain}/{verb}"), body))
}

/// A request to the saved address, which is checked to be local every time.
fn request(c: &Config, path: &str, post: bool) -> Result<http::Request, String> {
    let base = address::parse(&c.url)?;
    address::check_local(&base)?;
    let url = format!("{}{path}", base.url());
    let r = if post {
        http::post(url)
    } else {
        http::get(url)
    };
    // A redirect could carry the token elsewhere. A device of the local
    // network answers at once, or is off.
    Ok(r.bearer(&c.token)
        .no_redirect()
        .timeout(Duration::from_secs(6)))
}

fn answer(r: http::Request) -> Result<Value, String> {
    let r = r
        .send()
        .map_err(|e| format!("cannot reach Home Assistant ({e})"))?;
    match r.status {
        200..=299 => serde_json::from_str(&r.text()).map_err(|_| "unexpected answer".into()),
        401 | 403 => Err("Home Assistant refused the token".into()),
        s => Err(format!("Home Assistant answered HTTP {s}")),
    }
}

/// `light.kitchen` -> `light`: a domain and an object id.
fn domain(id: &str) -> Option<&str> {
    let part = |s: &str| {
        !s.is_empty()
            && s.len() <= 100
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    };
    let (d, o) = id.split_once('.')?;
    (part(d) && part(o)).then_some(d)
}

fn controllable(domain: &str) -> bool {
    matches!(domain, "light" | "switch" | "input_boolean" | "fan")
}

/// The domains shown: others have controls a tile cannot do justice to.
fn kind_of(domain: &str, class: Option<&str>) -> Option<Kind> {
    Some(match domain {
        "light" => Kind::Light,
        "switch" if class == Some("outlet") => Kind::Plug,
        "switch" | "input_boolean" | "fan" => Kind::Switch,
        "sensor" => Kind::Sensor,
        "binary_sensor" => Kind::Binary,
        _ => return None,
    })
}

fn parse(states: &Value) -> Vec<Device> {
    let mut out: Vec<Device> = states
        .as_array()
        .map(|a| a.iter().filter_map(device).collect())
        .unwrap_or_default();
    out.sort_by_key(|d| (!d.controllable, d.name.to_lowercase()));
    out
}

fn device(e: &Value) -> Option<Device> {
    let id = e["entity_id"].as_str()?;
    let domain = domain(id)?;
    let attrs = &e["attributes"];
    let kind = kind_of(domain, attrs["device_class"].as_str())?;
    let state = e["state"].as_str().unwrap_or("unknown");
    let reachable = state != "unavailable";
    let on = match state {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    };
    let dimmable = attrs["supported_color_modes"]
        .as_array()
        .is_some_and(|m| m.iter().any(|v| v.as_str().is_some_and(|s| s != "onoff")));
    let value = (kind == Kind::Sensor && reachable && state != "unknown").then(|| {
        match attrs["unit_of_measurement"].as_str() {
            Some(unit) => format!("{} {unit}", tidy(state)),
            None => tidy(state),
        }
    });
    Some(Device {
        id: id.into(),
        source: Source::HomeAssistant,
        dimmable: kind == Kind::Light && dimmable,
        name: attrs["friendly_name"]
            .as_str()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or(id)
            .into(),
        kind,
        on: on.filter(|_| kind != Kind::Sensor),
        level: (kind == Kind::Light && dimmable && on == Some(true))
            .then(|| {
                attrs["brightness"]
                    .as_f64()
                    .map(|b| (b / 255.0).clamp(0.01, 1.0) as f32)
            })
            .flatten(),
        controllable: controllable(domain),
        value,
        reachable,
    })
}

/// "21.456789" -> "21.46".
fn tidy(s: &str) -> String {
    match (s.parse::<f64>(), s.split_once('.')) {
        (Ok(v), Some((_, decimals))) if decimals.len() > 2 && v.is_finite() => {
            format!("{}", (v * 100.0).round() / 100.0)
        }
        _ => s.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_are_read() {
        let d = parse(&json!([
            { "entity_id": "sensor.t", "state": "21.456789",
              "attributes": { "friendly_name": "Temp", "unit_of_measurement": "°C" } },
            { "entity_id": "light.kitchen", "state": "on",
              "attributes": { "friendly_name": "Kitchen", "brightness": 180,
                              "supported_color_modes": ["brightness"] } },
            { "entity_id": "light.porch", "state": "unavailable",
              "attributes": { "supported_color_modes": ["onoff"] } },
            { "entity_id": "switch.coffee", "state": "off",
              "attributes": { "device_class": "outlet" } },
            { "entity_id": "automation.x", "state": "on", "attributes": {} },
            { "entity_id": "light.bad/../id", "state": "on", "attributes": {} },
        ]));
        let ids: Vec<_> = d.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(
            ids,
            ["light.kitchen", "light.porch", "switch.coffee", "sensor.t"]
        );
        assert_eq!(d[0].on, Some(true));
        assert!((d[0].level.unwrap() - 0.706).abs() < 0.001);
        assert!(!d[1].reachable && d[1].on.is_none() && d[1].level.is_none());
        assert_eq!((d[2].kind, d[2].on), (Kind::Plug, Some(false)));
        assert_eq!(d[3].value.as_deref(), Some("21.46 °C"));
    }

    #[test]
    fn devices_are_switched_and_dimmed() {
        let (path, body) = service("light.kitchen", true, Some(0.4)).unwrap();
        assert_eq!(path, "/api/services/light/turn_on");
        assert_eq!(
            body,
            json!({ "entity_id": "light.kitchen", "brightness_pct": 40 })
        );
        let (path, body) = service("switch.coffee", false, None).unwrap();
        assert_eq!(path, "/api/services/switch/turn_off");
        assert_eq!(body, json!({ "entity_id": "switch.coffee" }));
        assert!(service("sensor.t", true, None).is_err());
        assert!(service("lock.front", true, None).is_err());
        assert!(service("light.kitchen/../x", true, None).is_err());
    }

    #[test]
    fn the_token_never_leaves_the_local_network() {
        let c = Config {
            url: "http://8.8.8.8:8123".into(),
            token: "t".into(),
        };
        assert!(request(&c, "/api/states", false).is_err());
    }
}
