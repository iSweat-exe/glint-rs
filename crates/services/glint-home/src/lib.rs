// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Smart home: lights, plugs, switches and sensors of Home Assistant, by its
//! local REST API (OLD/src-tauri/src/home/). Nothing goes through a cloud, and
//! nothing but the local network is ever asked.
//!
//! The address and the token are one entry of the Windows Credential Manager:
//! a saved token cannot be sent to another address.
//!
//! TODO(port): Philips Hue (OLD/src-tauri/src/home/hue.rs, mdns.rs). Its
//! bridges show a certificate Windows does not trust, which OLD pinned.

#![cfg(windows)]
#![forbid(unsafe_code)]

mod address;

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

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    /// `light.kitchen`.
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub on: Option<bool>,
    /// 0..1, of a light that is on and dimmable.
    pub level: Option<f32>,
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

static FEED: Feed<Vec<Device>> = Feed::new("home", Duration::from_secs(5), || {
    let c = config().ok_or("not connected")?;
    Ok(parse(&answer(request(&c, "/api/states", false)?)?))
});

/// The devices, those that can be switched first.
pub fn devices() -> Option<Arc<Vec<Device>>> {
    FEED.get()
}

pub fn error() -> Option<String> {
    FEED.error()
}

fn config() -> Option<Config> {
    serde_json::from_str(&secrets::get(SECRET)?).ok()
}

/// Where Home Assistant is, when connected.
pub fn connected() -> Option<String> {
    config().map(|c| c.url)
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
