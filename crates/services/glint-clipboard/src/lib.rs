// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Clipboard history.
//! TODO(port): OLD/src-tauri/src/providers/clipboard.rs (`clipboard_use`,
//! `clipboard_pin`, `clipboard_delete`).

use glint_core::mock;

#[derive(Clone, Debug)]
pub struct Entry {
    pub id: u32,
    pub text: &'static str,
    pub app: &'static str,
    pub minutes_ago: u32,
    pub pinned: bool,
}

pub fn history() -> Vec<Entry> {
    let e = |id, text, app, minutes_ago, pinned| Entry {
        id,
        text,
        app,
        minutes_ago,
        pinned,
    };
    vec![
        e(1, "cargo run --release", "Terminal", 2, true),
        e(
            2,
            "https://github.com/zed-industries/zed",
            "Brave",
            9,
            false,
        ),
        e(3, "Rendez-vous jeudi 14 h, salle 3", "Discord", 31, false),
        e(4, "#0A84FF", "Visual Studio Code", 58, true),
        e(
            5,
            "fn render(&mut self, window: &mut Window)",
            "Visual Studio Code",
            75,
            false,
        ),
    ]
}

/// Puts the entry back on the clipboard.
pub fn use_entry(id: u32) {
    mock(format_args!("clipboard use {id}"));
}

pub fn pin(id: u32, pinned: bool) {
    mock(format_args!("clipboard pin {id}: {pinned}"));
}

pub fn delete(id: u32) {
    mock(format_args!("clipboard delete {id}"));
}
