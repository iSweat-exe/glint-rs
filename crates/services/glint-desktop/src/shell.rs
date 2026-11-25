// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The dock as the desktop's shell: hiding the Windows taskbar, reserving
//! space (app bar), following the active screen.
//! TODO(port): OLD/src-tauri/src/shell/ (`shell_set_reserve`,
//! `shell_set_follow`, `shell_info`). Applied when the
//! setting changes (glint-dock's `apply_settings`).

use glint_core::mock;
use glint_platform::taskbar;

/// Hides Windows' taskbar (and keeps it hidden), or puts it back.
pub fn set_hide_taskbar(on: bool) {
    if let Some(dir) = glint_core::paths::config_dir() {
        taskbar::set_hidden(on, dir.join("taskbar-state.txt"));
    }
}

/// Puts the taskbar back: Glint is ending.
pub fn restore_taskbar() {
    taskbar::restore();
}

pub fn set_reserve(on: bool) {
    mock(format_args!("reserve space for the dock: {on}"));
}

pub fn set_follow(on: bool) {
    mock(format_args!("follow the active screen: {on}"));
}
