// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Apps: the first-run pins, Start's "All apps", the apps with a window
//! open, their icons, launching them. Ported from OLD/src-tauri/src/apps.rs
//! (`default_pins`, `installed_apps`, `app_icon`, `app_activate`), without
//! its icons' disk cache and window previews.

#![cfg(windows)]

mod find;
mod icons;
mod installed;
mod launch;
mod loader;
mod pins;
mod running;

pub use find::{icon_path, path_of};
pub use icons::AppIcon;
pub use installed::installed_apps;
pub use launch::{activate, activate_path};
pub use loader::{
    ask_icon, drop_untaken_icons, forget_icon, icons_version, prepare_installed, take_icon,
};
pub use pins::pinned;
pub use running::running_unpinned;

/// The Start button's path (the Tauri app's `START_MENU`).
pub const START: &str = "start:";

#[derive(Clone, Debug, PartialEq)]
pub struct App {
    pub name: String,
    /// An .exe, a .lnk, or `shell:AppsFolder\<id>`; `START` for Start.
    pub path: String,
    /// Exe file names (lowercase) whose windows are this app's.
    pub matches: Vec<String>,
    pub pinned: bool,
    pub running: bool,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// `C:\X\Brave.exe` -> `brave.exe`.
fn file_key(path: &str) -> String {
    path.rsplit(['\\', '/'])
        .next()
        .unwrap_or(path)
        .to_lowercase()
}

impl App {
    fn new(name: &str, path: String, mut matches: Vec<String>) -> Self {
        if path.to_lowercase().ends_with(".exe") {
            matches.push(file_key(&path));
        }
        Self {
            name: name.to_string(),
            path,
            matches,
            pinned: true,
            running: false,
        }
    }
}
