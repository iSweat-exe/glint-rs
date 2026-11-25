// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Logs and the last crash.
//! TODO(port): OLD/src-tauri/src/diagnostics.rs (`diagnostics_open_logs`,
//! `diagnostics_last_crash`, file logging with secrets removed).

use glint_core::mock;

pub fn open_logs() {
    mock("open the logs folder");
}

/// When the last crash happened, if the last run crashed.
pub fn last_crash() -> Option<String> {
    None
}
