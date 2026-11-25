//! Smart home: lights, plugs and sensors from Home Assistant and Philips Hue,
//! through their official local APIs only (Home Assistant's REST API, the
//! Hue bridge's CLIP v2 API). Nothing goes through a cloud.
//!
//! Each connection (address + token or key) is saved as one entry in the
//! Windows Credential Manager. The address and the secret are saved
//! together, so the page can't later point a saved token at another host:
//! changing the address means entering the token again.
//!
//! The page only names devices by id ("ha:light.kitchen", "hue:<uuid>") and
//! asks for on/off or a brightness; Rust builds every request.

mod ha;
mod hue;
mod mdns;
mod net;

use serde::{Deserialize, Serialize};

use crate::secrets;
pub use ha::HaConfig;
pub use hue::HueConfig;
use net::Net;

const HA_SECRET: &str = "home.ha";
const HUE_SECRET: &str = "home.hue";

/// One light, plug, switch or sensor, from either service.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    /// "ha:<entity_id>" or "hue:<light id>".
    pub id: String,
    /// "ha" | "hue"
    pub source: &'static str,
    pub name: String,
    /// "light" | "plug" | "switch" | "sensor" | "binary"
    pub kind: &'static str,
    /// Lights, plugs, switches and binary sensors.
    pub on: Option<bool>,
    /// 0..100, lights that are on and dimmable.
    pub brightness: Option<u8>,
    pub dimmable: bool,
    /// Glint can switch it (sensors can't).
    pub controllable: bool,
    /// What a sensor reads ("21.5", "Open").
    pub value: Option<String>,
    pub unit: Option<String>,
    /// False when the service says the device is offline.
    pub reachable: bool,
}

/// What the page asks a device to do.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Change {
    pub on: Option<bool>,
    /// 0..100; 0 turns the light off.
    pub brightness: Option<u8>,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// The Home Assistant address, when connected.
    pub ha: Option<String>,
    pub hue: Option<HueStatus>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct HueStatus {
    pub ip: String,
    pub bridge_id: String,
    pub name: String,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub devices: Vec<Device>,
    /// One service failing doesn't hide the other's devices.
    pub errors: Vec<SourceError>,
}

#[derive(Serialize, Clone, Debug)]
pub struct SourceError {
    pub source: &'static str,
    pub message: String,
}

fn load<T: for<'de> Deserialize<'de>>(key: &str) -> Option<T> {
    secrets::get(key).and_then(|s| serde_json::from_str(&s).ok())
}

fn save<T: Serialize>(key: &str, value: &T) -> Result<(), String> {
    let text = serde_json::to_string(value).map_err(|e| e.to_string())?;
    secrets::secret_set(key.into(), text)
}

fn status() -> Status {
    Status {
        ha: load::<HaConfig>(HA_SECRET).map(|c| c.url),
        hue: load::<HueConfig>(HUE_SECRET).map(|c| HueStatus {
            ip: c.ip,
            bridge_id: c.id,
            name: c.name,
        }),
    }
}

/// Runs blocking network work off the main thread.
async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())?
}

fn hue_config() -> Option<HueConfig> {
    let c = load::<HueConfig>(HUE_SECRET)?;
    net::pin_expect(&c.ip, &c.fp);
    Some(c)
}

/// The devices of every connected service (or only those in `ids`).
fn snapshot(ids: Option<&[String]>) -> Result<Snapshot, String> {
    let ha = load::<HaConfig>(HA_SECRET);
    let hue = hue_config();
    if ha.is_none() && hue.is_none() {
        return Err("unconfigured".into());
    }
    let wants = |prefix: &str| ids.is_none_or(|ids| ids.iter().any(|i| i.starts_with(prefix)));
    let mut out = Snapshot::default();
    if let Some(c) = ha.filter(|_| wants("ha:")) {
        match ha::devices(&Net { hue: false }, &c) {
            Ok(d) => out.devices.extend(d),
            Err(e) => out.errors.push(SourceError {
                source: "ha",
                message: e,
            }),
        }
    }
    if let Some(c) = hue.filter(|_| wants("hue:")) {
        match hue::devices(&Net { hue: true }, &c) {
            Ok(d) => out.devices.extend(d),
            Err(e) => out.errors.push(SourceError {
                source: "hue",
                message: e,
            }),
        }
    }
    if let Some(ids) = ids {
        out.devices.retain(|d| ids.contains(&d.id));
    }
    for e in &out.errors {
        log::warn!(
            "home {}: {}",
            e.source,
            crate::diagnostics::redact(&e.message)
        );
    }
    Ok(out)
}

#[tauri::command]
pub fn home_status() -> Status {
    status()
}

#[tauri::command]
pub async fn home_devices(ids: Option<Vec<String>>) -> Result<Snapshot, String> {
    blocking(move || snapshot(ids.as_deref())).await
}

#[tauri::command]
pub async fn home_set(id: String, change: Change) -> Result<(), String> {
    blocking(move || {
        if let Some(entity) = id.strip_prefix("ha:") {
            let c = load::<HaConfig>(HA_SECRET).ok_or("Home Assistant is not connected")?;
            ha::set(&Net { hue: false }, &c, entity, change)
        } else if let Some(light) = id.strip_prefix("hue:") {
            let c = hue_config().ok_or("No Hue bridge is paired")?;
            hue::set(&Net { hue: true }, &c, light, change)
        } else {
            Err("unknown device".into())
        }
    })
    .await
}

/// Connects Home Assistant. Without a token, keeps the saved one, but only
/// for the same address.
#[tauri::command]
pub async fn home_ha_connect(url: String, token: Option<String>) -> Result<Status, String> {
    blocking(move || {
        let base = net::parse_base(&url)?;
        let token = match token
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
        {
            Some(t) => t,
            None => load::<HaConfig>(HA_SECRET)
                .filter(|c| c.url == base.url())
                .map(|c| c.token)
                .ok_or("Paste a long-lived access token")?,
        };
        let config = ha::connect(&Net { hue: false }, &base, token)?;
        save(HA_SECRET, &config)?;
        Ok(status())
    })
    .await
}

#[tauri::command]
pub async fn home_hue_discover() -> Result<Vec<mdns::Bridge>, String> {
    blocking(mdns::discover).await
}

/// One pairing attempt. The page calls it every few seconds while the user
/// walks to the bridge; until the button is pressed it fails with "press".
#[tauri::command]
pub async fn home_hue_pair(ip: String) -> Result<Status, String> {
    blocking(move || {
        let ip = net::parse_bridge_ip(&ip)?.to_string();
        let config = hue::pair(&Net { hue: true }, &ip)?;
        save(HUE_SECRET, &config)?;
        Ok(status())
    })
    .await
}

#[tauri::command]
pub fn home_forget(service: String) -> Result<Status, String> {
    match service.as_str() {
        "ha" => {
            let _ = secrets::secret_delete(HA_SECRET.into());
        }
        "hue" => {
            if let Some(c) = load::<HueConfig>(HUE_SECRET) {
                net::pin_forget(&c.ip);
            }
            let _ = secrets::secret_delete(HUE_SECRET.into());
        }
        _ => return Err("unknown service".into()),
    }
    Ok(status())
}
