//! Output device, master volume and per-app volumes.
//! TODO(port): src-tauri/src/mixer.rs (`audio_apps`, `audio_app_set`) and
//! controls.rs (`system_action("volume" | "mute-output" | "mute-mic")`).

use super::mock;

#[derive(Clone, Debug)]
pub struct Device {
    pub name: &'static str,
    pub default: bool,
}

#[derive(Clone, Debug)]
pub struct AppVolume {
    pub id: &'static str,
    pub name: &'static str,
    /// 0..1.
    pub volume: f32,
    pub muted: bool,
}

pub fn devices() -> Vec<Device> {
    vec![
        Device {
            name: "Speakers (Realtek Audio)",
            default: true,
        },
        Device {
            name: "Headphones (WH-1000XM4)",
            default: false,
        },
    ]
}

pub fn master() -> f32 {
    0.62
}

pub fn apps() -> Vec<AppVolume> {
    vec![
        AppVolume {
            id: "spotify",
            name: "Spotify",
            volume: 0.8,
            muted: false,
        },
        AppVolume {
            id: "brave",
            name: "Brave",
            volume: 0.55,
            muted: false,
        },
        AppVolume {
            id: "discord",
            name: "Discord",
            volume: 0.7,
            muted: true,
        },
        AppVolume {
            id: "system",
            name: "System sounds",
            volume: 0.4,
            muted: false,
        },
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

pub fn set_default_device(name: &str) {
    mock(format_args!("default output: {name}"));
}
