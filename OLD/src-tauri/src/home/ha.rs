//! Home Assistant's REST API (developers.home-assistant.io/docs/api/rest):
//! `GET /api/states` for every entity, `POST /api/services/<domain>/<service>`
//! to switch one. Auth is a long-lived access token the user creates in their
//! Home Assistant profile.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::net::{self, Base, Method, Req, Transport};
use super::{Change, Device};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct HaConfig {
    /// `scheme://host[:port]`, normalised.
    pub url: String,
    pub token: String,
}

/// Domains shown and what Glint calls them. Others (covers, climate, media
/// players...) have controls of their own that a dock tile can't do justice.
fn kind_of(domain: &str, device_class: Option<&str>) -> Option<&'static str> {
    Some(match domain {
        "light" => "light",
        "switch" if device_class == Some("outlet") => "plug",
        "switch" | "input_boolean" | "fan" => "switch",
        "sensor" => "sensor",
        "binary_sensor" => "binary",
        _ => return None,
    })
}

fn controllable(domain: &str) -> bool {
    matches!(domain, "light" | "switch" | "input_boolean" | "fan")
}

/// `light.kitchen`: a domain and an object id, lowercase, digits and `_`.
fn valid_entity(id: &str) -> bool {
    let part = |s: &str| {
        !s.is_empty()
            && s.len() <= 100
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    };
    matches!(id.split_once('.'), Some((d, o)) if part(d) && part(o))
}

fn request(t: &dyn Transport, c: &HaConfig, method: Method, path: &str) -> Result<Req, String> {
    let base = net::parse_base(&c.url)?;
    net::check_local(t, &base)?;
    Ok(Req::new(method, format!("{}{path}", base.url()))
        .header("Authorization", format!("Bearer {}", c.token)))
}

fn answer(t: &dyn Transport, req: Req) -> Result<Value, String> {
    let r = t.send(&req).map_err(|e| {
        if e == "certificate changed" {
            e
        } else {
            crate::i18n::tr(crate::i18n::Msg::HaUnreachable(&e))
        }
    })?;
    match r.status {
        200..=299 => serde_json::from_str(&r.body)
            .map_err(|_| crate::i18n::tr(crate::i18n::Msg::HaBadAnswer)),
        401 | 403 => Err(crate::i18n::tr(crate::i18n::Msg::HaTokenRefused)),
        404 => Err(crate::i18n::tr(crate::i18n::Msg::HaNotFound)),
        400 => Err(crate::i18n::tr(crate::i18n::Msg::HaRequestRefused)),
        s => Err(crate::i18n::tr(crate::i18n::Msg::HaError(s))),
    }
}

/// Checks the address and token (`GET /api/config` needs the token).
pub fn connect(t: &dyn Transport, base: &Base, token: String) -> Result<HaConfig, String> {
    let config = HaConfig {
        url: base.url(),
        token,
    };
    let info = answer(t, request(t, &config, Method::Get, "/api/config")?)?;
    if info.get("version").is_none() {
        return Err(crate::i18n::tr(crate::i18n::Msg::HaNotHa));
    }
    Ok(config)
}

pub fn devices(t: &dyn Transport, c: &HaConfig) -> Result<Vec<Device>, String> {
    let states = answer(t, request(t, c, Method::Get, "/api/states")?)?;
    Ok(parse_states(&states))
}

/// Sensor readings like "21.456789" are cut to two decimals.
fn tidy_number(s: &str) -> String {
    match (s.parse::<f64>(), s.split_once('.')) {
        (Ok(v), Some((_, dec))) if dec.len() > 2 && v.is_finite() => {
            format!("{}", (v * 100.0).round() / 100.0)
        }
        _ => s.to_string(),
    }
}

/// Words for a binary sensor, by its device class.
fn binary_words(class: Option<&str>, on: bool) -> &'static str {
    match (class, on) {
        (Some("door" | "window" | "opening" | "garage_door"), true) => "Open",
        (Some("door" | "window" | "opening" | "garage_door"), false) => "Closed",
        (Some("motion" | "occupancy" | "presence"), true) => "Detected",
        (Some("motion" | "occupancy" | "presence"), false) => "Clear",
        (Some("moisture"), true) => "Wet",
        (Some("moisture"), false) => "Dry",
        (Some("lock"), true) => "Unlocked",
        (Some("lock"), false) => "Locked",
        (_, true) => "On",
        (_, false) => "Off",
    }
}

pub fn parse_states(states: &Value) -> Vec<Device> {
    let mut out: Vec<Device> = states
        .as_array()
        .map(|a| a.iter().filter_map(parse_entity).collect())
        .unwrap_or_default();
    out.sort_by_key(|d| d.name.to_lowercase());
    out
}

fn parse_entity(e: &Value) -> Option<Device> {
    let id = e["entity_id"].as_str()?;
    if !valid_entity(id) {
        return None;
    }
    let (domain, _) = id.split_once('.')?;
    let attrs = &e["attributes"];
    let class = attrs["device_class"].as_str();
    let kind = kind_of(domain, class)?;
    let state = e["state"].as_str().unwrap_or("unknown");
    let reachable = state != "unavailable";
    let name = attrs["friendly_name"]
        .as_str()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or(id)
        .to_string();
    let mut d = Device {
        id: format!("ha:{id}"),
        source: "ha",
        name,
        kind,
        on: None,
        brightness: None,
        dimmable: false,
        controllable: controllable(domain),
        value: None,
        unit: None,
        reachable,
    };
    match kind {
        "sensor" => {
            if reachable && state != "unknown" {
                d.value = Some(tidy_number(state));
                d.unit = attrs["unit_of_measurement"].as_str().map(str::to_string);
            }
        }
        _ => {
            d.on = match state {
                "on" => Some(true),
                "off" => Some(false),
                _ => None,
            };
            if kind == "binary" {
                d.value = d.on.map(|on| binary_words(class, on).to_string());
            }
        }
    }
    if domain == "light" {
        let modes = attrs["supported_color_modes"].as_array();
        d.dimmable =
            modes.is_some_and(|m| m.iter().any(|v| v.as_str().is_some_and(|s| s != "onoff")));
        if d.on == Some(true) {
            d.brightness = attrs["brightness"]
                .as_f64()
                .map(|b| ((b / 255.0) * 100.0).round().clamp(1.0, 100.0) as u8);
        }
    }
    Some(d)
}

pub fn set(t: &dyn Transport, c: &HaConfig, entity: &str, change: Change) -> Result<(), String> {
    if !valid_entity(entity) {
        return Err("unknown device".into());
    }
    let (domain, _) = entity.split_once('.').unwrap_or_default();
    if !controllable(domain) {
        return Err(crate::i18n::tr(crate::i18n::Msg::CantSwitch));
    }
    let mut body = json!({ "entity_id": entity });
    let on = match (change.brightness, change.on) {
        (Some(b), _) if domain == "light" && b > 0 => {
            body["brightness_pct"] = json!(b.min(100));
            true
        }
        (Some(0), _) => false,
        (_, Some(on)) => on,
        _ => return Err("nothing to change".into()),
    };
    let service = if on { "turn_on" } else { "turn_off" };
    let req = request(
        t,
        c,
        Method::Post,
        &format!("/api/services/{domain}/{service}"),
    )?
    .json(body.to_string());
    answer(t, req).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::super::net::fake::Fake;
    use super::*;

    const STATES: &str = include_str!("fixtures/ha_states.json");
    const CONFIG: &str = include_str!("fixtures/ha_config.json");
    const BASE: &str = "http://192.168.1.20:8123";

    fn cfg() -> HaConfig {
        HaConfig {
            url: BASE.into(),
            token: "tok".into(),
        }
    }

    #[test]
    fn reads_recorded_states() {
        let t = Fake::default().on(Method::Get, &format!("{BASE}/api/states"), 200, STATES);
        let d = devices(&t, &cfg()).unwrap();
        let by = |id: &str| {
            d.iter()
                .find(|x| x.id == id)
                .unwrap_or_else(|| panic!("{id}"))
                .clone()
        };

        let kitchen = by("ha:light.kitchen");
        assert_eq!(
            (
                kitchen.name.as_str(),
                kitchen.kind,
                kitchen.on,
                kitchen.brightness,
                kitchen.dimmable
            ),
            ("Kitchen", "light", Some(true), Some(71), true)
        );
        let hall = by("ha:light.hallway");
        assert_eq!(
            (hall.on, hall.brightness, hall.dimmable),
            (Some(false), None, true)
        );
        let strip = by("ha:light.porch");
        assert!(!strip.dimmable && !strip.reachable && strip.on.is_none());
        assert_eq!(by("ha:switch.coffee_maker").kind, "plug");
        assert_eq!(by("ha:switch.vpn").kind, "switch");
        let temp = by("ha:sensor.living_room_temperature");
        assert_eq!(
            (
                temp.value.as_deref(),
                temp.unit.as_deref(),
                temp.controllable
            ),
            (Some("21.46"), Some("°C"), false)
        );
        assert_eq!(
            by("ha:binary_sensor.front_door").value.as_deref(),
            Some("Closed")
        );
        assert_eq!(
            by("ha:binary_sensor.hall_motion").value.as_deref(),
            Some("Detected")
        );
        // Unsupported domains are left out.
        assert!(
            d.iter()
                .all(|x| !x.id.starts_with("ha:automation.") && !x.id.starts_with("ha:sun."))
        );
        // Sorted by name for the picker.
        let names: Vec<_> = d.iter().map(|x| x.name.to_lowercase()).collect();
        let mut sorted = names.clone();
        sorted.sort();
        assert_eq!(names, sorted);

        let (_, url, headers, _) = &t.sent.borrow()[0];
        assert_eq!(url, &format!("{BASE}/api/states"));
        assert!(headers.contains(&("Authorization", "Bearer tok".into())));
    }

    #[test]
    fn connect_checks_the_token() {
        let base = net::parse_base(BASE).unwrap();
        let ok = Fake::default().on(Method::Get, &format!("{BASE}/api/config"), 200, CONFIG);
        assert_eq!(connect(&ok, &base, "tok".into()).unwrap(), cfg());
        let refused = Fake::default().on(
            Method::Get,
            &format!("{BASE}/api/config"),
            401,
            "401: Unauthorized",
        );
        assert!(
            connect(&refused, &base, "bad".into())
                .unwrap_err()
                .contains("refused the token")
        );
        let other = Fake::default().on(
            Method::Get,
            &format!("{BASE}/api/config"),
            200,
            "{\"hello\":1}",
        );
        assert!(
            connect(&other, &base, "tok".into())
                .unwrap_err()
                .contains("doesn't look like")
        );
        let down = Fake::default();
        assert!(
            connect(&down, &base, "tok".into())
                .unwrap_err()
                .starts_with("Can't reach Home Assistant")
        );
    }

    #[test]
    fn refuses_public_addresses_before_sending() {
        let t = Fake::default();
        let c = HaConfig {
            url: "http://8.8.8.8:8123".into(),
            token: "tok".into(),
        };
        assert!(
            devices(&t, &c)
                .unwrap_err()
                .contains("not on your local network")
        );
        assert!(t.sent.borrow().is_empty(), "the token never left");
    }

    #[test]
    fn switches_and_dims() {
        let turn_on = format!("{BASE}/api/services/light/turn_on");
        let turn_off = format!("{BASE}/api/services/light/turn_off");
        let plug_off = format!("{BASE}/api/services/switch/turn_off");
        let t = Fake::default()
            .on(Method::Post, &turn_on, 200, "[]")
            .on(Method::Post, &turn_off, 200, "[]")
            .on(Method::Post, &plug_off, 200, "[]");
        set(
            &t,
            &cfg(),
            "light.kitchen",
            Change {
                on: None,
                brightness: Some(40),
            },
        )
        .unwrap();
        set(
            &t,
            &cfg(),
            "light.kitchen",
            Change {
                on: Some(false),
                brightness: None,
            },
        )
        .unwrap();
        set(
            &t,
            &cfg(),
            "light.kitchen",
            Change {
                on: None,
                brightness: Some(0),
            },
        )
        .unwrap();
        set(
            &t,
            &cfg(),
            "switch.coffee_maker",
            Change {
                on: Some(false),
                brightness: None,
            },
        )
        .unwrap();
        let sent = t.sent.borrow();
        assert_eq!(sent[0].1, turn_on);
        assert_eq!(
            serde_json::from_str::<Value>(sent[0].3.as_deref().unwrap()).unwrap(),
            json!({ "entity_id": "light.kitchen", "brightness_pct": 40 })
        );
        assert_eq!(sent[1].1, turn_off);
        assert_eq!(sent[2].1, turn_off);
        assert_eq!(sent[3].1, plug_off);
    }

    #[test]
    fn refuses_bad_or_read_only_entities() {
        let t = Fake::default();
        let c = Change {
            on: Some(true),
            brightness: None,
        };
        assert!(set(&t, &cfg(), "sensor.temp", c).is_err());
        assert!(set(&t, &cfg(), "light.kitchen/../../x", c).is_err());
        assert!(set(&t, &cfg(), "lock.front", c).is_err());
        assert!(t.sent.borrow().is_empty());
    }
}
