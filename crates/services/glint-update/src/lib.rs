// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Updates (checked every 6 hours).
//! TODO(port): OLD/src-tauri/src/updates.rs (`update_check`, `update_install`)
//! and OLD/src/lib/updates.ts.

use glint_core::mock;

pub use glint_core::product::VERSION;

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
