//! Philips Hue, through the bridge's local API (developers.meethue.com):
//! pairing with the link button (`POST /api`), then CLIP v2 for the lights
//! (`/clip/v2/resource/light`). Always HTTPS, with the bridge's certificate
//! pinned at pairing (see `net::Pin` for why).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;

use super::net::{Method, Req, Transport};
use super::{Change, Device};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct HueConfig {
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

fn url(ip: &str, path: &str) -> String {
    format!("https://{ip}{path}")
}

fn send(t: &dyn Transport, ip: &str, req: Req) -> Result<Value, String> {
    let r = t.send(&req).map_err(|e| {
        if e == "certificate changed" {
            "The bridge's certificate changed (after a firmware update, or another device took its address). Pair the bridge again.".to_string()
        } else {
            format!("Can't reach the Hue bridge at {ip}")
        }
    })?;
    let body: Value = serde_json::from_str(&r.body).unwrap_or(Value::Null);
    let described = || {
        body["errors"][0]["description"]
            .as_str()
            .map(str::to_string)
    };
    match r.status {
        200..=299 => {
            if body.is_null() {
                return Err(crate::i18n::tr(crate::i18n::Msg::HueBadAnswer));
            }
            Ok(body)
        }
        401 | 403 => Err(crate::i18n::tr(crate::i18n::Msg::HuePairAgain)),
        404 => Err(described().unwrap_or_else(|| "Not found. If the bridge is old, update it in the Hue app (Glint needs its CLIP v2 API).".into())),
        429 | 503 => Err(crate::i18n::tr(crate::i18n::Msg::HueBusy)),
        s => Err(described().map(|d| crate::i18n::tr(crate::i18n::Msg::HueRefused(&d))).unwrap_or_else(|| crate::i18n::tr(crate::i18n::Msg::HueError(s)))),
    }
}

/// One pairing attempt with the bridge at `ip` (already checked to be private).
pub fn pair(t: &dyn Transport, ip: &str) -> Result<HueConfig, String> {
    t.begin_pairing(ip);
    // Unauthenticated: who the bridge is.
    let config = send(t, ip, Req::new(Method::Get, url(ip, "/api/0/config")))?;
    let id = config["bridgeid"]
        .as_str()
        .filter(|s| s.len() == 16 && s.chars().all(|c| c.is_ascii_hexdigit()))
        .ok_or("This address doesn't look like a Hue bridge")?;
    let name = config["name"].as_str().unwrap_or("Hue Bridge").to_string();
    let body = json!({ "devicetype": "glint#windows" }).to_string();
    let answer = send(t, ip, Req::new(Method::Post, url(ip, "/api")).json(body))?;
    let first = &answer[0];
    if let Some(err) = first.get("error") {
        // 101: "link button not pressed".
        return Err(if err["type"].as_i64() == Some(101) {
            PRESS.into()
        } else {
            crate::i18n::tr(crate::i18n::Msg::HueRefused(
                err["description"].as_str().unwrap_or("?"),
            ))
        });
    }
    let key = first["success"]["username"]
        .as_str()
        .filter(|k| !k.is_empty() && k.len() <= 64)
        .ok_or("The bridge didn't give Glint a key")?;
    let fp = t
        .learned(ip)
        .ok_or("Couldn't read the bridge's certificate")?;
    Ok(HueConfig {
        ip: ip.to_string(),
        id: id.to_ascii_lowercase(),
        key: key.to_string(),
        fp,
        name,
    })
}

fn authed(c: &HueConfig, method: Method, path: &str) -> Req {
    Req::new(method, url(&c.ip, path)).header("hue-application-key", c.key.clone())
}

fn valid_id(id: &str) -> bool {
    id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

pub fn devices(t: &dyn Transport, c: &HueConfig) -> Result<Vec<Device>, String> {
    let lights = send(t, &c.ip, authed(c, Method::Get, "/clip/v2/resource/light"))?;
    // Reachability is per device; if it can't be read, assume reachable.
    let links = send(
        t,
        &c.ip,
        authed(c, Method::Get, "/clip/v2/resource/zigbee_connectivity"),
    )
    .unwrap_or(Value::Null);
    Ok(parse_lights(&lights, &links))
}

pub fn parse_lights(lights: &Value, links: &Value) -> Vec<Device> {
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
                    let name = l["metadata"]["name"]
                        .as_str()
                        .unwrap_or("Hue light")
                        .to_string();
                    let on = l["on"]["on"].as_bool();
                    let dimming = l["dimming"]["brightness"].as_f64();
                    let plug = l["metadata"]["archetype"].as_str() == Some("plug");
                    let owner = l["owner"]["rid"].as_str().unwrap_or("");
                    let reachable = status.get(owner).is_none_or(|s| *s == "connected");
                    Some(Device {
                        id: format!("hue:{id}"),
                        source: "hue",
                        name,
                        kind: if plug { "plug" } else { "light" },
                        on,
                        brightness: if on == Some(true) {
                            dimming.map(|b| b.round().clamp(1.0, 100.0) as u8)
                        } else {
                            None
                        },
                        dimmable: dimming.is_some(),
                        controllable: true,
                        value: None,
                        unit: None,
                        reachable,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort_by_key(|d| d.name.to_lowercase());
    out
}

pub fn set(t: &dyn Transport, c: &HueConfig, light: &str, change: Change) -> Result<(), String> {
    if !valid_id(light) {
        return Err("unknown device".into());
    }
    let body = match (change.brightness, change.on) {
        (Some(b), _) if b > 0 => {
            json!({ "on": { "on": true }, "dimming": { "brightness": b.min(100) } })
        }
        (Some(_), _) => json!({ "on": { "on": false } }),
        (None, Some(on)) => json!({ "on": { "on": on } }),
        _ => return Err("nothing to change".into()),
    };
    send(
        t,
        &c.ip,
        authed(c, Method::Put, &format!("/clip/v2/resource/light/{light}")).json(body.to_string()),
    )
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::super::net::fake::Fake;
    use super::*;

    const IP: &str = "192.168.1.30";
    const LIGHTS: &str = include_str!("fixtures/hue_lights.json");
    const LINKS: &str = include_str!("fixtures/hue_zigbee_connectivity.json");
    const CONFIG: &str = include_str!("fixtures/hue_config.json");
    const DESK: &str = "3f4ac4e9-d67a-4dbd-8a16-5ea7e373f281";

    fn cfg() -> HueConfig {
        HueConfig {
            ip: IP.into(),
            id: "001788fffe23a4b5".into(),
            key: "k3y".into(),
            fp: "ab".repeat(32),
            name: "Hue Bridge".into(),
        }
    }

    fn fake() -> Fake {
        Fake {
            fingerprint: Some("ab".repeat(32)),
            ..Fake::default()
        }
    }

    #[test]
    fn pairs_once_the_button_is_pressed() {
        let pressed = r#"[{"success":{"username":"83b7780291a6ceffbe0bd049104df"}}]"#;
        let t = fake()
            .on(Method::Get, &url(IP, "/api/0/config"), 200, CONFIG)
            .on(Method::Post, &url(IP, "/api"), 200, pressed);
        let c = pair(&t, IP).unwrap();
        assert_eq!(
            c,
            HueConfig {
                key: "83b7780291a6ceffbe0bd049104df".into(),
                name: "Philips hue".into(),
                ..cfg()
            }
        );
        assert_eq!(t.pairing.borrow().as_slice(), [IP.to_string()]);
        let sent = t.sent.borrow();
        assert_eq!(
            serde_json::from_str::<Value>(sent[1].3.as_deref().unwrap()).unwrap(),
            json!({ "devicetype": "glint#windows" })
        );
    }

    #[test]
    fn asks_for_the_button() {
        let waiting =
            r#"[{"error":{"type":101,"address":"","description":"link button not pressed"}}]"#;
        let t = fake()
            .on(Method::Get, &url(IP, "/api/0/config"), 200, CONFIG)
            .on(Method::Post, &url(IP, "/api"), 200, waiting);
        assert_eq!(pair(&t, IP).unwrap_err(), PRESS);
    }

    #[test]
    fn refuses_what_is_not_a_bridge() {
        let t = fake().on(
            Method::Get,
            &url(IP, "/api/0/config"),
            200,
            r#"{"name":"router"}"#,
        );
        assert!(
            pair(&t, IP)
                .unwrap_err()
                .contains("doesn't look like a Hue bridge")
        );
        assert!(pair(&fake(), IP).unwrap_err().contains("Can't reach"));
    }

    #[test]
    fn reads_recorded_lights() {
        let t = fake()
            .on(
                Method::Get,
                &url(IP, "/clip/v2/resource/light"),
                200,
                LIGHTS,
            )
            .on(
                Method::Get,
                &url(IP, "/clip/v2/resource/zigbee_connectivity"),
                200,
                LINKS,
            );
        let d = devices(&t, &cfg()).unwrap();
        assert_eq!(
            d.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(),
            ["Bedroom lamp", "Desk", "Fan plug"]
        );
        let desk = d.iter().find(|x| x.id == format!("hue:{DESK}")).unwrap();
        assert_eq!(
            (
                desk.kind,
                desk.on,
                desk.brightness,
                desk.dimmable,
                desk.reachable
            ),
            ("light", Some(true), Some(56), true, true)
        );
        let lamp = &d[0];
        assert_eq!(
            (lamp.on, lamp.brightness, lamp.reachable),
            (Some(false), None, false)
        );
        let plug = &d[2];
        assert_eq!((plug.kind, plug.dimmable), ("plug", false));
        assert!(
            t.sent
                .borrow()
                .iter()
                .all(|s| s.2.contains(&("hue-application-key", "k3y".into())))
        );
    }

    #[test]
    fn lights_still_show_without_connectivity() {
        let t = fake().on(
            Method::Get,
            &url(IP, "/clip/v2/resource/light"),
            200,
            LIGHTS,
        );
        assert!(devices(&t, &cfg()).unwrap().iter().all(|d| d.reachable));
    }

    #[test]
    fn plain_errors() {
        let gone = fake().on(
            Method::Get,
            &url(IP, "/clip/v2/resource/light"),
            403,
            r#"{"errors":[{"description":"unauthorized user"}],"data":[]}"#,
        );
        assert!(
            devices(&gone, &cfg())
                .unwrap_err()
                .contains("Pair it again")
        );
        let old = fake().on(Method::Get, &url(IP, "/clip/v2/resource/light"), 404, "");
        assert!(devices(&old, &cfg()).unwrap_err().contains("CLIP v2"));
    }

    #[test]
    fn switches_and_dims() {
        let path = url(IP, &format!("/clip/v2/resource/light/{DESK}"));
        let ok = format!(r#"{{"data":[{{"rid":"{DESK}","rtype":"light"}}],"errors":[]}}"#);
        let t = fake().on(Method::Put, &path, 200, &ok);
        set(
            &t,
            &cfg(),
            DESK,
            Change {
                on: None,
                brightness: Some(30),
            },
        )
        .unwrap();
        set(
            &t,
            &cfg(),
            DESK,
            Change {
                on: Some(false),
                brightness: None,
            },
        )
        .unwrap();
        set(
            &t,
            &cfg(),
            DESK,
            Change {
                on: None,
                brightness: Some(0),
            },
        )
        .unwrap();
        let bodies: Vec<Value> = t
            .sent
            .borrow()
            .iter()
            .map(|s| serde_json::from_str(s.3.as_deref().unwrap()).unwrap())
            .collect();
        assert_eq!(
            bodies[0],
            json!({ "on": { "on": true }, "dimming": { "brightness": 30 } })
        );
        assert_eq!(bodies[1], json!({ "on": { "on": false } }));
        assert_eq!(bodies[2], json!({ "on": { "on": false } }));
        assert!(
            set(
                &t,
                &cfg(),
                "../config",
                Change {
                    on: Some(true),
                    brightness: None
                }
            )
            .is_err()
        );
    }
}
