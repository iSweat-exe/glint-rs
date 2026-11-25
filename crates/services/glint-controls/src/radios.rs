// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Wi-Fi, Bluetooth and airplane mode (`Windows.Devices.Radios`).
//!
//! Windows has no public API for its own airplane mode: here it means every
//! radio off. Off again, those that were on before come back.

use std::sync::Arc;
use std::time::Duration;

use glint_core::feed::Feed;
use glint_platform::winrt::{self, wait};
use parking_lot::Mutex;
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};

const LIMIT: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Radios {
    /// None: the PC has no such radio.
    pub wifi: Option<bool>,
    pub bluetooth: Option<bool>,
    pub airplane: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    Wifi,
    Bluetooth,
    Airplane,
}

static FEED: Feed<Radios> = Feed::new("radios", Duration::from_secs(4), || Ok(read()));

pub fn state() -> Option<Arc<Radios>> {
    FEED.get()
}

/// Radios that were on when airplane mode was switched on.
static BEFORE: Mutex<Vec<i32>> = Mutex::new(Vec::new());

fn all() -> Vec<Radio> {
    winrt::multithreaded();
    let list = Radio::GetRadiosAsync()
        .map_err(|e| e.message())
        .and_then(|op| wait(&op, LIMIT));
    list.map(|l| l.into_iter().collect()).unwrap_or_default()
}

fn on(r: &Radio) -> bool {
    r.State().is_ok_and(|s| s == RadioState::On)
}

fn kind(r: &Radio) -> RadioKind {
    r.Kind().unwrap_or(RadioKind::Other)
}

fn wireless(r: &Radio) -> bool {
    matches!(
        kind(r),
        RadioKind::WiFi | RadioKind::Bluetooth | RadioKind::MobileBroadband
    )
}

pub(crate) fn read() -> Radios {
    let all = all();
    let of = |k: RadioKind| {
        let mut mine = all.iter().filter(|r| kind(r) == k).peekable();
        mine.peek()?;
        Some(mine.any(on))
    };
    Radios {
        wifi: of(RadioKind::WiFi),
        bluetooth: of(RadioKind::Bluetooth),
        airplane: !all.is_empty() && !all.iter().filter(|r| wireless(r)).any(on),
    }
}

fn set(r: &Radio, state: bool) -> Result<(), String> {
    let target = if state {
        RadioState::On
    } else {
        RadioState::Off
    };
    let op = r.SetStateAsync(target).map_err(|e| e.message())?;
    match wait(&op, LIMIT)? {
        RadioAccessStatus::Allowed => Ok(()),
        _ => Err("Windows refused".into()),
    }
}

/// Switches radios, in the background.
pub fn switch(which: Switch, to: bool) {
    // Shown at once.
    FEED.update(|r| match which {
        Switch::Wifi => r.wifi = r.wifi.map(|_| to),
        Switch::Bluetooth => r.bluetooth = r.bluetooth.map(|_| to),
        Switch::Airplane => {
            r.airplane = to;
            if to {
                r.wifi = r.wifi.map(|_| false);
                r.bluetooth = r.bluetooth.map(|_| false);
            }
        }
    });
    std::thread::spawn(move || {
        if let Err(e) = toggle(which, to) {
            log::warn!("radios: {e}");
        }
        FEED.refresh();
    });
}

fn toggle(which: Switch, to: bool) -> Result<(), String> {
    winrt::multithreaded();
    if let Ok(op) = Radio::RequestAccessAsync() {
        let _ = wait(&op, LIMIT);
    }
    let all = all();
    let of = |k: RadioKind| all.iter().filter(move |r| kind(r) == k);
    match which {
        Switch::Wifi => of(RadioKind::WiFi).try_for_each(|r| set(r, to)),
        Switch::Bluetooth => of(RadioKind::Bluetooth).try_for_each(|r| set(r, to)),
        Switch::Airplane if to => {
            let wireless = || all.iter().filter(|r| wireless(r));
            *BEFORE.lock() = wireless().filter(|r| on(r)).map(|r| kind(r).0).collect();
            wireless().try_for_each(|r| set(r, false))
        }
        Switch::Airplane => {
            let mut before = std::mem::take(&mut *BEFORE.lock());
            if before.is_empty() {
                before = vec![RadioKind::WiFi.0, RadioKind::Bluetooth.0];
            }
            all.iter()
                .filter(|r| before.contains(&kind(r).0))
                .try_for_each(|r| set(r, true))
        }
    }
}
