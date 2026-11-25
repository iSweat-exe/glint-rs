// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Glint's own footprint (Settings › General › Performance; OLD's stats.rs).

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use crate::processes;

#[derive(Clone, Debug, PartialEq)]
pub struct Stats {
    pub memory_mb: f32,
    /// 0..1 of the whole PC, averaged over one second.
    pub cpu: f32,
    pub processes: u32,
    /// From the start of the process to the dock on screen.
    pub startup_ms: Option<u32>,
}

static BOOT: OnceLock<Instant> = OnceLock::new();
static VISIBLE: OnceLock<Duration> = OnceLock::new();

/// Called first thing in `main`.
pub fn mark_boot() {
    let _ = BOOT.set(Instant::now());
}

/// Called when the dock first shows.
pub fn mark_visible() {
    if let Some(boot) = BOOT.get()
        && VISIBLE.set(boot.elapsed()).is_ok()
    {
        log::info!("dock visible after {} ms", boot.elapsed().as_millis());
    }
}

/// Measures for one second: not on the interface's thread.
pub fn measure() -> Stats {
    let me = std::process::id();
    let (_, before) = processes::cost(me).unwrap_or_default();
    let start = Instant::now();
    std::thread::sleep(Duration::from_secs(1));
    let (bytes, after) = processes::cost(me).unwrap_or_default();
    let used = after.saturating_sub(before) as f64 / 1e7;
    Stats {
        memory_mb: (bytes as f64 / 1024.0 / 1024.0) as f32,
        cpu: (used / start.elapsed().as_secs_f64() / processes::cores()) as f32,
        processes: 1,
        startup_ms: VISIBLE.get().map(|d| d.as_millis() as u32),
    }
}
