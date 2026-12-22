// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Claude Code's official ways in: its hooks tell what it is doing, its status
//! line what is left of the plan. Claude Code runs `glint.exe` for both
//! (`hook`, `status_line`); the dock reads what they leave in
//! `%APPDATA%\Glint` (`activity`). `install` sets them up in Claude Code's
//! settings. `usage.rs` reads the text of `/usage` (not an official format).

#![forbid(unsafe_code)]

mod activity;
mod install;
mod run;
mod usage;

pub use activity::{Activity, activity};
pub use install::{install, installed, uninstall};
pub use run::{PROBE, hook, status_line};
pub use usage::parse_usage;

use std::path::PathBuf;

/// `%APPDATA%\Glint`.
fn glint_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("Glint"))
}

/// Where the sessions' states and the user's own status line are kept.
fn state_dir() -> Option<PathBuf> {
    glint_dir().map(|d| d.join("claude"))
}

/// Claude Code's folder.
fn claude_dir() -> Option<PathBuf> {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|d| PathBuf::from(d).join(".claude")))
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// Writes a file whole: a reader never sees half of it.
fn write(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let part = path.with_extension(format!("{}.part", std::process::id()));
    std::fs::write(&part, text)?;
    // On Windows a reader may hold the file for a moment.
    let mut tries = 0;
    loop {
        match std::fs::rename(&part, path) {
            Err(_) if tries < 20 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            done => return done,
        }
    }
}

fn read_json(path: &std::path::Path) -> Option<serde_json::Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}
