// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Notification-area icons (the system tray), and their menus.
//! TODO(port): OLD/src-tauri/src/tray.rs (`tray_items`) and tray_spy.rs
//! (`tray_menu`).

use glint_core::mock;

#[derive(Clone, Debug)]
pub struct Item {
    pub id: &'static str,
    pub tooltip: &'static str,
    /// Placeholder until the icons are read: a glyph and a colour.
    pub glyph: &'static str,
    pub color: u32,
}

pub fn items() -> Vec<Item> {
    let item = |id, tooltip, glyph, color| Item {
        id,
        tooltip,
        glyph,
        color,
    };
    vec![
        item("onedrive", "OneDrive", "\u{E753}", 0x0a84ff),
        item("discord", "Discord", "\u{E8BD}", 0x5865f2),
        item("steam", "Steam", "\u{E7FC}", 0x8e8e93),
        item("defender", "Windows Security", "\u{E83D}", 0x30d158),
        item("nvidia", "Radeon Software", "\u{E950}", 0xff453a),
        item("bluetooth", "Bluetooth", "\u{E702}", 0x0a84ff),
        item("usb", "Safely Remove Hardware", "\u{E88E}", 0x8e8e93),
        item("ps", "PowerToys", "\u{E945}", 0xffd60a),
    ]
}

/// Opens the icon's own menu (`left`: its left-click action instead).
pub fn activate(item: &Item, left: bool) {
    mock(format_args!(
        "tray {}: {}",
        item.id,
        if left { "click" } else { "menu" }
    ));
}
