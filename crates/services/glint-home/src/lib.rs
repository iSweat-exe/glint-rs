// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Smart home: Home Assistant and Philips Hue.
//! TODO(port): OLD/src-tauri/src/home/ (`home_status`, `home_devices`,
//! `home_set`, `home_ha_connect`, `home_hue_discover`, `home_hue_pair`,
//! `home_forget`).

use glint_core::mock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    HomeAssistant,
    Hue,
}

#[derive(Clone, Debug)]
pub struct Status {
    pub service: Service,
    pub connected: bool,
    pub detail: &'static str,
}

#[derive(Clone, Debug)]
pub struct Device {
    pub id: &'static str,
    pub name: &'static str,
    pub room: &'static str,
    pub glyph: &'static str,
    pub on: bool,
    /// 0..1 for dimmable lights.
    pub level: Option<f32>,
}

pub fn status() -> Vec<Status> {
    vec![
        Status {
            service: Service::HomeAssistant,
            connected: true,
            detail: "homeassistant.local",
        },
        Status {
            service: Service::Hue,
            connected: false,
            detail: "",
        },
    ]
}

pub fn devices() -> Vec<Device> {
    let d = |id, name, room, glyph, on, level| Device {
        id,
        name,
        room,
        glyph,
        on,
        level,
    };
    vec![
        d(
            "light.desk",
            "Desk lamp",
            "Office",
            "\u{EA80}",
            true,
            Some(0.7),
        ),
        d(
            "light.ceiling",
            "Ceiling",
            "Living room",
            "\u{EA80}",
            false,
            Some(0.0),
        ),
        d("switch.fan", "Fan", "Bedroom", "\u{E9CA}", false, None),
        d(
            "switch.coffee",
            "Coffee machine",
            "Kitchen",
            "\u{E7EC}",
            true,
            None,
        ),
    ]
}

pub fn set(id: &str, on: bool) {
    mock(format_args!("home {id}: {}", if on { "on" } else { "off" }));
}

pub fn connect(service: Service) {
    mock(format_args!("home connect {service:?}"));
}

pub fn forget(service: Service) {
    mock(format_args!("home forget {service:?}"));
}
