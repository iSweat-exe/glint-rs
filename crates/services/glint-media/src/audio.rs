// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Output device, master volume and per-app volumes.
//! TODO(port): OLD/src-tauri/src/mixer.rs (`audio_apps`, `audio_app_set`) and
//! controls.rs (`system_action("volume" | "mute-output" | "mute-mic")`).

use glint_core::mock;

#[derive(Clone, Debug)]
pub struct Device {
    pub name: &'static str,
    pub default: bool,
}

#[derive(Clone, Debug)]
pub struct AppVolume {
    /// Its exe, or `SYSTEM_SOUNDS`.
    pub id: &'static str,
    pub name: &'static str,
    /// 0..1.
    pub volume: f32,
    pub muted: bool,
    /// What is heard from it right now, 0..1.
    pub peak: f32,
    /// Playing something (it is dimmed otherwise).
    pub active: bool,
}

pub fn devices() -> Vec<Device> {
    vec![Device {
        name: "Speakers",
        default: true,
    }]
}

pub fn master() -> f32 {
    1.0
}

/// The id of Windows' own sounds.
pub const SYSTEM_SOUNDS: &str = "system-sounds";

pub fn apps() -> Vec<AppVolume> {
    let app = |id, name, volume, active| AppVolume {
        id,
        name,
        volume,
        muted: false,
        peak: 0.0,
        active,
    };
    vec![
        app(SYSTEM_SOUNDS, "System sounds", 1.0, false),
        app("steam.exe", "Steam", 1.0, false),
        app("wallpaper64.exe", "wallpaper64", 1.0, false),
        app("brave.exe", "Brave Browser", 0.3, true),
    ]
}

pub fn set_master(v: f32) {
    mock(format_args!("master volume {:.0} %", v * 100.0));
}

pub fn set_app(id: &str, volume: f32, muted: bool) {
    mock(format_args!(
        "volume of {id}: {:.0} %, muted {muted}",
        volume * 100.0
    ));
}

pub fn mute_master(muted: bool) {
    mock(format_args!("master muted: {muted}"));
}

/// Opens Windows' volume settings.
pub fn open_settings() {
    mock("open ms-settings:apps-volume");
}
