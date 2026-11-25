// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Desktop wallpaper: the current picture, the gallery, applying one.
//! TODO(port): OLD/src-tauri/src/controls.rs (`wallpaper_current`,
//! `wallpaper_gallery`, `wallpaper_apply`) and wallpaper_engine.rs.

use glint_core::mock;

#[derive(Clone, Debug)]
pub struct Picture {
    pub index: usize,
    pub name: &'static str,
    /// Placeholder until thumbnails are read: two colours of a gradient.
    pub colors: (u32, u32),
}

pub fn gallery() -> Vec<Picture> {
    let p = |index, name, colors| Picture {
        index,
        name,
        colors,
    };
    vec![
        p(0, "Rooftops", (0xc0562f, 0xf2a65a)),
        p(1, "Bloom", (0x1e3a8a, 0x60a5fa)),
        p(2, "Glow", (0x4c1d95, 0xf472b6)),
        p(3, "Captured motion", (0x064e3b, 0x34d399)),
        p(4, "Sunrise", (0x7c2d12, 0xfcd34d)),
        p(5, "Flow", (0x111827, 0x6b7280)),
    ]
}

pub fn current() -> usize {
    0
}

pub fn apply(index: usize) {
    mock(format_args!("apply wallpaper {index}"));
}
