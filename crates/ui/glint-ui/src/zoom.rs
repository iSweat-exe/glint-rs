// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Drawing a part of the interface smaller: GPUI does not scale elements, so
//! their sizes are scaled as they are built.

use std::cell::Cell;

use gpui::{Pixels, px};

thread_local! {
    static ZOOM: Cell<f32> = const { Cell::new(1.0) };
}

/// Builds elements whose sizes (`zpx`, texts, icons) are multiplied by `k`.
pub fn zoom<T>(k: f32, build: impl FnOnce() -> T) -> T {
    let before = ZOOM.replace(k);
    let built = build();
    ZOOM.set(before);
    built
}

/// A size as it is drawn now.
pub fn zoomed(v: f32) -> f32 {
    v * ZOOM.get()
}

pub fn zpx(v: f32) -> Pixels {
    px(zoomed(v))
}
