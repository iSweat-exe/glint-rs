// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Philips Hue, through the bridge's local API (developers.meethue.com):
//! pairing with the link button (`POST /api`), then CLIP v2 for the lights
//! (`/clip/v2/resource/light`). Always HTTPS, with the bridge's certificate
//! pinned at pairing (`glint_platform::http::pin`). Port of
//! OLD/src-tauri/src/home/hue.rs.

use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::time::Duration;

use glint_platform::http::{self, Request};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{Device, Kind, Source};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub(crate) struct Config {
    pub ip: String,
    /// The bridge ID, lowercase ("001788fffe23a4b5").
    pub id: String,
    /// The application key the bridge gave Glint when its button was pressed.
    pub key: String,
    /// SHA-256 of the bridge's certificate, hex.
    pub fp: String,
    pub name: String,
}

/// What the pairing attempt answers while nobody has pressed the button yet.
pub const PRESS: &str = "press";

/// A device on the LAN answers in well under a second; one that is off or
/// gone would otherwise keep the request open for the TCP timeout.
const TIMEOUT: Duration = Duration::from_secs(6);

fn url(ip: &str, path: &str) -> String {
    format!("https://{ip}{path}")
}

/// A Hue bridge address: a private IPv4 address, nothing else.
pub(crate) fn parse_ip(input: &str) -> Result<Ipv4Addr, String> {
    let ip: Ipv4Addr = input
        .trim()
        .parse()
        .map_err(|_| "enter the bridge's IP address, like 192.168.1.30".to_string())?;
    if ip.is_private() || ip.is_link_local() {
        Ok(ip)
    } else {
        Err(format!("{ip} is not a local address"))
    }
}

fn send(req: Request, ip: &str) -> Result<Value, String> {
    let r = req.pinned().timeout(TIMEOUT).send().map_err(|e| {
        if e == http::CERTIFICATE_CHANGED {
            "the bridge's certificate changed (after a firmware update, or another device took its address): pair the bridge again".to_string()
        } else {
            format!("cannot reach the Hue bridge at {ip}")
        }
    })?;
    let body: Value = serde_json::from_slice(&r.body).unwrap_or(Value::Null);
    let described = || {
        body["errors"][0]["description"]
            .as_str()
            .map(str::to_string)
    };
    match r.status {
        200..=299 if body.is_null() => Err("the bridge sent an answer Glint cannot read".into()),
        200..=299 => Ok(body),
        401 | 403 => Err("the bridge refused Glint's key: pair it again".into()),
        404 => Err(described().unwrap_or_else(|| {
            "not found: if the bridge is old, update it in the Hue app (Glint needs its CLIP v2 API)".into()
        })),
        429 | 503 => Err("the bridge is busy, try again in a moment".into()),
        s => Err(described()
            .map(|d| format!("the bridge refused: {d}"))
            .unwrap_or_else(|| format!("the bridge answered HTTP {s}"))),
    }
}

/// One pairing attempt with the bridge at `ip` (already checked to be private).
pub(crate) fn pair(ip: &str) -> Result<Config, String> {
    http::pin::learn(ip);
    // Unauthenticated: who the bridge is.
    let config = send(http::get(url(ip, "/api/0/config")), ip)?;
    let id = config["bridgeid"]
        .as_str()
        .filter(|s| s.len() == 16 && s.chars().all(|c| c.is_ascii_hexdigit()))
        .ok_or("this address does not look like a Hue bridge")?;
    let name = config["name"].as_str().unwrap_or("Hue Bridge").to_string();
    let body = json!({ "devicetype": "glint#windows" }).to_string();
    let answer = send(http::post(url(ip, "/api")).json(body), ip)?;
    let key = paired_key(&answer)?;
    let fp = http::pin::learned(ip).ok_or("could not read the bridge's certificate")?;
    Ok(Config {
        ip: ip.to_string(),
        id: id.to_ascii_lowercase(),
        key,
        fp,
        name,
    })
}

/// The key in the bridge's answer to a pairing attempt, or `PRESS`.
fn paired_key(answer: &Value) -> Result<String, String> {
    let first = &answer[0];
    if let Some(err) = first.get("error") {
        // 101: "link button not pressed".
        return Err(if err["type"].as_i64() == Some(101) {
            PRESS.into()
        } else {
            format!(
                "the bridge refused: {}",
                err["description"].as_str().unwrap_or("?")
            )
        });
    }
    first["success"]["username"]
        .as_str()
        .filter(|k| !k.is_empty() && k.len() <= 64)
        .map(str::to_string)
        .ok_or_else(|| "the bridge did not give Glint a key".into())
}

fn authed(c: &Config, req: Request) -> Request {
    req.header("hue-application-key", c.key.clone())
}

fn valid_id(id: &str) -> bool {
    id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

pub(crate) fn devices(c: &Config) -> Result<Vec<Device>, String> {
    let get = |path: &str| authed(c, http::get(url(&c.ip, path)));
    let lights = send(get("/clip/v2/resource/light"), &c.ip)?;
    // Reachability is per device; if it can't be read, assume reachable.
    let links = send(get("/clip/v2/resource/zigbee_connectivity"), &c.ip).unwrap_or(Value::Null);
    Ok(parse_lights(&lights, &links))
}

fn parse_lights(lights: &Value, links: &Value) -> Vec<Device> {
    let status: HashMap<&str, &str> = links["data"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|z| Some((z["owner"]["rid"].as_str()?, z["status"].as_str()?)))
                .collect()
        })
        .unwrap_or_default();
    let mut out: Vec<Device> = lights["data"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|l| {
                    let id = l["id"].as_str().filter(|id| valid_id(id))?;
                    let on = l["on"]["on"].as_bool();
                    let dimming = l["dimming"]["brightness"].as_f64();
                    let plug = l["metadata"]["archetype"].as_str() == Some("plug");
                    let owner = l["owner"]["rid"].as_str().unwrap_or("");
                    Some(Device {
                        id: format!("hue:{id}"),
                        source: Source::Hue,
                        name: l["metadata"]["name"]
                            .as_str()
                            .unwrap_or("Hue light")
                            .to_string(),
                        kind: if plug { Kind::Plug } else { Kind::Light },
                        on,
                        level: (on == Some(true))
                            .then_some(dimming)
                            .flatten()
                            .map(|b| (b / 100.0).clamp(0.01, 1.0) as f32),
                        dimmable: dimming.is_some(),
                        controllable: true,
                        value: None,
                        reachable: status.get(owner).is_none_or(|s| *s == "connected"),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort_by_key(|d| d.name.to_lowercase());
    out
}

/// What the bridge is told to make a light do: `level` is 0..1, 0 is off.
fn change_body(on: bool, level: Option<f32>) -> Value {
    match level {
        Some(l) if on && l > 0.0 => {
            json!({ "on": { "on": true }, "dimming": { "brightness": (l.clamp(0.0, 1.0) * 100.0).round().max(1.0) } })
        }
        _ => json!({ "on": { "on": on } }),
    }
}

pub(crate) fn set(c: &Config, light: &str, on: bool, level: Option<f32>) -> Result<(), String> {
    if !valid_id(light) {
        return Err("unknown device".into());
    }
    let req = http::put(url(&c.ip, &format!("/clip/v2/resource/light/{light}")))
        .json(change_body(on, level).to_string());
    send(authed(c, req), &c.ip).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIGHTS: &str = include_str!("fixtures/hue_lights.json");
    const LINKS: &str = include_str!("fixtures/hue_zigbee_connectivity.json");
    const DESK: &str = "3f4ac4e9-d67a-4dbd-8a16-5ea7e373f281";

    #[test]
    fn reads_recorded_lights() {
        let lights: Value = serde_json::from_str(LIGHTS).unwrap();
        let links: Value = serde_json::from_str(LINKS).unwrap();
        let d = parse_lights(&lights, &links);
        assert_eq!(
            d.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(),
            ["Bedroom lamp", "Desk", "Fan plug"]
        );
        let desk = d.iter().find(|x| x.id == format!("hue:{DESK}")).unwrap();
        assert_eq!(
            (desk.kind, desk.on, desk.dimmable, desk.reachable),
            (Kind::Light, Some(true), true, true)
        );
        assert!((desk.level.unwrap() - 0.56).abs() < 0.01);
        let lamp = &d[0];
        assert_eq!(
            (lamp.on, lamp.level, lamp.reachable),
            (Some(false), None, false)
        );
        let plug = &d[2];
        assert_eq!((plug.kind, plug.dimmable), (Kind::Plug, false));
    }

    #[test]
    fn lights_still_show_without_connectivity() {
        let lights: Value = serde_json::from_str(LIGHTS).unwrap();
        assert!(
            parse_lights(&lights, &Value::Null)
                .iter()
                .all(|d| d.reachable)
        );
    }

    #[test]
    fn asks_for_the_button() {
        let waiting =
            json!([{ "error": { "type": 101, "description": "link button not pressed" } }]);
        assert_eq!(paired_key(&waiting).unwrap_err(), PRESS);
        let refused = json!([{ "error": { "type": 7, "description": "nope" } }]);
        assert!(paired_key(&refused).unwrap_err().contains("nope"));
        let pressed = json!([{ "success": { "username": "83b7780291a6ceffbe0bd049104df" } }]);
        assert_eq!(
            paired_key(&pressed).unwrap(),
            "83b7780291a6ceffbe0bd049104df"
        );
        assert!(paired_key(&json!([{}])).is_err());
    }

    #[test]
    fn switches_and_dims() {
        assert_eq!(
            change_body(true, Some(0.3)),
            json!({ "on": { "on": true }, "dimming": { "brightness": 30.0 } })
        );
        assert_eq!(change_body(false, None), json!({ "on": { "on": false } }));
        assert_eq!(
            change_body(false, Some(0.0)),
            json!({ "on": { "on": false } })
        );
        assert_eq!(change_body(true, None), json!({ "on": { "on": true } }));
    }

    #[test]
    fn only_private_addresses_are_bridges() {
        assert!(parse_ip(" 192.168.1.30 ").is_ok());
        assert!(parse_ip("8.8.8.8").is_err());
        assert!(parse_ip("hue.local").is_err());
        let bad = Config {
            ip: "192.168.1.30".into(),
            id: String::new(),
            key: String::new(),
            fp: String::new(),
            name: String::new(),
        };
        assert!(set(&bad, "../config", true, None).is_err());
    }
}
