// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The wiggle of the edit mode (Dock.module.css `.wiggle`: 0.32 s, back and
//! forth, each item out of phase).
//!
//! The previous app rocked items by 0.6°, which moved their edges by about a
//! pixel. GPUI cannot rotate elements: here each item goes round a circle of
//! one pixel instead.

use std::f32::consts::TAU;
use std::time::Duration;

/// Back and forth: twice 0.32 s.
const PERIOD: f32 = 0.64;
const RADIUS: f32 = 1.0;

/// Where an item is at `t` into the edit mode (logical px from its place).
pub(super) fn wiggle(id: &str, t: Duration) -> (f32, f32) {
    let turn = t.as_secs_f32() / PERIOD + phase(id);
    let (sin, cos) = (turn.fract() * TAU).sin_cos();
    (RADIUS * sin, RADIUS * cos)
}

/// Stable pseudo-random phase (0..1), so that items are not in step.
fn phase(id: &str) -> f32 {
    let hash = id
        .bytes()
        .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
    (hash % 400) as f32 / 400.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stays_within_a_pixel_and_loops() {
        for ms in (0..2000).step_by(7) {
            let t = Duration::from_millis(ms);
            let (x, y) = wiggle("tray", t);
            assert!(x.abs() <= 1.001 && y.abs() <= 1.001);
            let (x2, y2) = wiggle("tray", t + Duration::from_millis(640));
            assert!((x - x2).abs() < 0.01 && (y - y2).abs() < 0.01);
        }
    }

    #[test]
    fn items_are_out_of_phase() {
        assert_ne!(
            wiggle("wallpaper", Duration::ZERO),
            wiggle("tray", Duration::ZERO)
        );
    }
}
