//! The dock as the desktop's shell: hiding the Windows taskbar, reserving
//! space (app bar), following the active screen.
//! TODO(port): src-tauri/src/shell/ (`shell_set_hide_taskbar`,
//! `shell_set_reserve`, `shell_set_follow`, `shell_info`). Applied when the
//! setting changes (dock.rs `apply_settings`).

use super::mock;

pub fn set_hide_taskbar(on: bool) {
    mock(format_args!("hide the Windows taskbar: {on}"));
}

pub fn set_reserve(on: bool) {
    mock(format_args!("reserve space for the dock: {on}"));
}

pub fn set_follow(on: bool) {
    mock(format_args!("follow the active screen: {on}"));
}
