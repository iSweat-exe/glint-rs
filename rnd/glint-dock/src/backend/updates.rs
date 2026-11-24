//! Updates (checked every 6 hours).
//! TODO(port): src-tauri/src/updates.rs (`update_check`, `update_install`)
//! and src/lib/updates.ts.

use super::mock;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, PartialEq)]
pub enum Check {
    UpToDate,
    Available(String),
    Failed,
}

/// Slow in the real service (network): views run it in the background.
pub fn check() -> Check {
    mock("check for updates");
    Check::UpToDate
}

/// The update found by the last check, for the dock menu's entry.
pub fn available() -> Option<String> {
    None
}

pub fn install() {
    mock("install the update and restart");
}
