// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Glint's own footprint (Settings › General › Performance).
//! TODO(port): OLD/src-tauri/src/stats.rs (`app_stats`): here the memory and
//! CPU of this process only (no WebView2 any more).

#[derive(Clone, Debug)]
pub struct Stats {
    pub memory_mb: f32,
    /// 0..1, averaged over one second.
    pub cpu: f32,
    pub processes: u32,
    pub startup_ms: u32,
}

pub fn measure() -> Stats {
    Stats {
        memory_mb: 92.4,
        cpu: 0.004,
        processes: 1,
        startup_ms: 180,
    }
}
