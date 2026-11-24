//! The dock's backend: one module per service of the Tauri app
//! (`src-tauri/src`), as plain Rust the views call directly. No IPC, no
//! events: a view calls a function, and a service that changes on its own
//! (media, battery...) will get a GPUI entity the views observe, like
//! `settings::Settings`.
//!
//! **Mocks for now.** Every function returns believable data with the
//! shape the real service will return, and says which Tauri file to port in
//! a `TODO(port)`. Actions log what they would do. `settings` is real (saved
//! to a JSON file).

// The services' API is laid out in full before every view calls all of it.
#![allow(dead_code)]

pub mod accent;
pub mod ai_usage;
pub mod apps;
pub mod audio;
pub mod autostart;
pub mod calendar;
pub mod clipboard;
pub mod config_file;
pub mod controls;
pub mod diagnostics;
pub mod home;
pub mod media;
pub mod online;
pub mod screen_time;
pub mod settings;
pub mod shell;
pub mod stats;
pub mod system;
pub mod tray;
pub mod updates;
pub mod wallpaper;
pub mod weather;

/// Logs an action a mock does not perform.
pub(crate) fn mock(what: impl std::fmt::Display) {
    log::info!("backend (mock): {what}");
}
