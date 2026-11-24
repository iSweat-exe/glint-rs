//! Logs and the last crash.
//! TODO(port): src-tauri/src/diagnostics.rs (`diagnostics_open_logs`,
//! `diagnostics_last_crash`, file logging with secrets removed).

use super::mock;

pub fn open_logs() {
    mock("open the logs folder");
}

/// When the last crash happened, if the last run crashed.
pub fn last_crash() -> Option<String> {
    None
}
