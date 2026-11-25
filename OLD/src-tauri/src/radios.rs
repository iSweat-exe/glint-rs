//! Quick toggles: Wi-Fi, Bluetooth and airplane mode through
//! `Windows.Devices.Radios`, plus opening the matching Settings pages.
//!
//! Windows has no public API for its own airplane-mode switch, so "airplane"
//! here means what it does in practice: every radio off. Turning it off again
//! restores the radios that were on before.

use parking_lot::Mutex;
use serde::Serialize;
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};

#[derive(Serialize, Default)]
pub struct RadiosState {
    /// `None` when the machine has no such radio.
    pub wifi: Option<bool>,
    pub bluetooth: Option<bool>,
    pub airplane: bool,
}

/// Radios that were on when airplane mode was switched on.
static BEFORE_AIRPLANE: Mutex<Vec<i32>> = Mutex::new(Vec::new());

fn radios() -> Vec<Radio> {
    let Ok(op) = Radio::GetRadiosAsync() else {
        return vec![];
    };
    let Ok(list) = op.get() else { return vec![] };
    list.into_iter().collect()
}

fn on(r: &Radio) -> bool {
    r.State().is_ok_and(|s| s == RadioState::On)
}

fn kind(r: &Radio) -> RadioKind {
    r.Kind().unwrap_or(RadioKind::Other)
}

pub(crate) fn read() -> RadiosState {
    let all = radios();
    let of = |k: RadioKind| {
        let mine: Vec<_> = all.iter().filter(|r| kind(r) == k).collect();
        (!mine.is_empty()).then(|| mine.iter().any(|r| on(r)))
    };
    let wifi = of(RadioKind::WiFi);
    let bluetooth = of(RadioKind::Bluetooth);
    let any_on = all
        .iter()
        .filter(|r| {
            matches!(
                kind(r),
                RadioKind::WiFi | RadioKind::Bluetooth | RadioKind::MobileBroadband
            )
        })
        .any(on);
    RadiosState {
        wifi,
        bluetooth,
        airplane: !all.is_empty() && !any_on,
    }
}

fn set(r: &Radio, state: bool) -> Result<(), String> {
    let target = if state {
        RadioState::On
    } else {
        RadioState::Off
    };
    let op = r.SetStateAsync(target).map_err(|e| e.to_string())?;
    match op.get().map_err(|e| e.to_string())? {
        RadioAccessStatus::Allowed => Ok(()),
        _ => Err(crate::i18n::tr(crate::i18n::Msg::RadioRefused)),
    }
}

fn request_access() {
    if let Ok(op) = Radio::RequestAccessAsync() {
        let _ = op.get();
    }
}

fn toggle(which: &str, state: bool) -> Result<(), String> {
    request_access();
    let all = radios();
    match which {
        "wifi" | "bluetooth" => {
            let k = if which == "wifi" {
                RadioKind::WiFi
            } else {
                RadioKind::Bluetooth
            };
            for r in all.iter().filter(|r| kind(r) == k) {
                set(r, state)?;
            }
        }
        "airplane" => {
            let wireless = |r: &&Radio| {
                matches!(
                    kind(r),
                    RadioKind::WiFi | RadioKind::Bluetooth | RadioKind::MobileBroadband
                )
            };
            if state {
                *BEFORE_AIRPLANE.lock() = all
                    .iter()
                    .filter(wireless)
                    .filter(|r| on(r))
                    .map(|r| kind(r).0)
                    .collect();
                for r in all.iter().filter(wireless) {
                    set(r, false)?;
                }
            } else {
                let mut before = std::mem::take(&mut *BEFORE_AIRPLANE.lock());
                if before.is_empty() {
                    before = vec![RadioKind::WiFi.0, RadioKind::Bluetooth.0];
                }
                for r in all.iter().filter(|r| before.contains(&kind(r).0)) {
                    set(r, true)?;
                }
            }
        }
        _ => return Err(format!("unknown radio {which}")),
    }
    Ok(())
}

#[tauri::command]
pub async fn radios_state() -> RadiosState {
    tauri::async_runtime::spawn_blocking(read)
        .await
        .unwrap_or_default()
}

#[tauri::command]
pub async fn radio_set(which: String, on: bool) -> Result<RadiosState, String> {
    tauri::async_runtime::spawn_blocking(move || toggle(&which, on).map(|_| read()))
        .await
        .map_err(|e| e.to_string())?
}

/// Opens a Windows Settings page (only `ms-settings:` URIs are accepted).
#[tauri::command]
pub fn open_settings(uri: String) -> Result<(), String> {
    if !uri.starts_with("ms-settings:") || uri.contains(char::is_whitespace) {
        return Err("only ms-settings: pages can be opened".into());
    }
    crate::apps::launch(&uri, None)
}
