//! Launch at startup (the Run key of HKCU).
//! TODO(port): src-tauri/src/autostart.rs (`autostart_get`, `autostart_set`).

use std::sync::atomic::{AtomicBool, Ordering};

use super::mock;

static ON: AtomicBool = AtomicBool::new(true);

pub fn get() -> bool {
    ON.load(Ordering::Relaxed)
}

pub fn set(on: bool) -> bool {
    mock(format_args!("launch at startup: {on}"));
    ON.store(on, Ordering::Relaxed);
    on
}
