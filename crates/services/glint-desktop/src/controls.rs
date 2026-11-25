// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! One-shot system actions (the Tauri `system_action`), and opening
//! Windows' own pages.
//! TODO(port): OLD/src-tauri/src/controls.rs (`system_action`, `system_open`),
//! radios.rs (`radios_state`, `radio_set`), bluetooth.rs.

use glint_core::mock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    ShowDesktop,
    Notifications,
    Lock,
    Screenshot,
    ThemeToggle,
    DndToggle,
    MuteOutput,
    MuteMic,
    EmptyBin,
    WallpaperNext,
}

pub fn run(a: Action) {
    mock(format_args!("system action {a:?}"));
}

/// Opens a Windows settings page (`ms-settings:` URI) or a folder.
pub fn open(target: &str) {
    mock(format_args!("open {target}"));
}
