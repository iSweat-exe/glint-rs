// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Launch at startup: the user's Run key, which Windows' Settings › Apps ›
//! Startup and Task Manager list and switch (OLD/src-tauri/src/autostart.rs).

use glint_platform::registry;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Where Windows keeps what the user turned off there.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const NAME: &str = glint_core::product::NAME;

/// What Windows runs when the session opens: this exe, quoted.
fn command() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(format!("\"{}\"", exe.display()))
}

/// Windows starts this exe when the session opens.
pub fn get() -> bool {
    let ours = registry::string(RUN, NAME)
        .zip(command())
        .is_some_and(|(v, c)| v.eq_ignore_ascii_case(&c));
    // 12 bytes; an odd first one: turned off in Task Manager.
    let off =
        registry::binary(APPROVED, NAME).is_some_and(|b| b.first().is_some_and(|b| b & 1 == 1));
    ours && !off
}

/// Returns what is now true.
pub fn set(on: bool) -> bool {
    if on {
        if let Some(c) = command() {
            match registry::set_string(RUN, NAME, &c) {
                // Turned off in Task Manager earlier: on here means on.
                Ok(()) => registry::delete(APPROVED, NAME),
                Err(e) => log::warn!("launch at startup: {e}"),
            }
        }
    } else {
        registry::delete(RUN, NAME);
    }
    get()
}
