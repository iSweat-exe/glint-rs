// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Dock magnification: icons near the cursor grow
//! along a smooth bell, their neighbours less, and the bar widens around them.
//!
//! Positions are the row's *base* ones (as laid out without magnification).
//! The bar widens on both sides of its centre, so near the cursor base and
//! on-screen positions agree, and the icon under the cursor is the largest.

use std::time::Duration;

use crate::motion;

/// The sizes the setting allows.
pub const MIN: f32 = 1.2;
pub const MAX: f32 = 2.0;
/// Below this, magnifying is not worth it: the row is too full to grow.
pub const USEFUL: f32 = 1.08;
/// How many slots away icons still grow.
const REACH: f32 = 3.0;

/// The largest scale that fits in `room` free px. The bell's weights add up
/// to `REACH` slots, so the row grows by `REACH * slot * (max - 1)` at most.
pub fn fit(max: f32, room: f32, slot: f32) -> f32 {
    if max <= 1.0 {
        return 1.0;
    }
    max.min(1.0 + room.max(0.0) / (REACH * slot))
}

/// Scale of an icon whose centre is `distance` from the cursor (raised cosine).
pub fn scale(distance: f32, max: f32, slot: f32) -> f32 {
    let (d, span) = (distance.abs(), REACH * slot);
    if max <= 1.0 || d >= span {
        return 1.0;
    }
    1.0 + (max - 1.0) * ((std::f32::consts::PI * d / span).cos() + 1.0) / 2.0
}

/// How much the row widens at its peak.
pub fn extra(max: f32, slot: f32) -> f32 {
    if max <= 1.0 {
        return 0.0;
    }
    (REACH * slot * (max - 1.0)).ceil()
}

/// Where the cursor is on a row of `n` icons at rest, when it is `at` px from
/// the end of the row that stays put and the row grows towards it. The icons
/// before the cursor push it on: what is magnified must be what it is on.
pub fn unstretch(at: f32, n: usize, max: f32, slot: f32) -> f32 {
    // Where a point of the row at rest is once the icons have grown.
    let grown = |x: f32| {
        x + (0..n)
            .map(|i| {
                let under = ((x - slot * i as f32) / slot).clamp(0.0, 1.0);
                slot * (scale(x - slot * (i as f32 + 0.5), max, slot) - 1.0) * under
            })
            .sum::<f32>()
    };
    // Never further than `at` itself: growing only pushes on.
    let (mut lo, mut hi) = (at - extra(max, slot), at);
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if grown(mid) < at {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

/// How fast the magnification comes and goes: about 0.2 s.
const OMEGA: f32 = 28.0;

/// How much of the magnification is on, 0 (at rest) to 1, following its
/// target on a spring. The icons themselves follow the cursor at once: only
/// its coming and going are animated.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    value: f32,
    velocity: f32,
}

impl Spring {
    pub const fn still(value: f32) -> Self {
        Self {
            value,
            velocity: 0.0,
        }
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    /// `dt` later.
    pub fn step(&mut self, target: f32, dt: Duration) {
        // A long pause (hidden, suspended) is not simulated through.
        let dt = dt.as_secs_f32().min(0.1);
        let (offset, velocity) = motion::spring(self.value - target, self.velocity, OMEGA, dt);
        self.value = target + offset;
        self.velocity = velocity;
        if offset.abs() < 0.001 && velocity.abs() < 0.02 {
            *self = Self::still(target);
        }
    }

    /// At `target`, and staying there.
    pub fn settled(&self, target: f32) -> bool {
        self.value == target && self.velocity == 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLOT: f32 = 52.0;

    #[test]
    fn it_peaks_under_the_cursor_and_falls_to_1() {
        assert_eq!(scale(0.0, 1.6, SLOT), 1.6);
        assert_eq!(scale(3.0 * SLOT, 1.6, SLOT), 1.0);
        assert_eq!(scale(f32::INFINITY, 1.6, SLOT), 1.0);
        assert_eq!(scale(-30.0, 2.0, SLOT), scale(30.0, 2.0, SLOT));
        assert!(scale(60.0, 2.0, SLOT) < scale(30.0, 2.0, SLOT));
    }

    #[test]
    fn it_does_nothing_when_off() {
        assert_eq!(scale(0.0, 1.0, SLOT), 1.0);
        assert_eq!(extra(1.0, SLOT), 0.0);
        assert_eq!(fit(1.0, 500.0, SLOT), 1.0);
    }

    #[test]
    fn a_full_bar_magnifies_as_much_as_it_can() {
        assert_eq!(fit(1.6, 1000.0, SLOT), 1.6);
        let less = fit(1.6, 60.0, SLOT);
        assert!(less > 1.0 && less < 1.6);
        assert!(extra(less, SLOT) <= 61.0);
        assert_eq!(fit(1.6, -20.0, SLOT), 1.0);
    }

    #[test]
    fn the_icon_under_the_cursor_is_the_magnified_one() {
        for at in [5.0, 60.0, 130.0, 250.0, 400.0] {
            let x = unstretch(at, 8, 1.6, SLOT);
            // Grown again, it is where the cursor was.
            let back: f32 = x
                + (0..8)
                    .map(|i| {
                        let under = ((x - SLOT * i as f32) / SLOT).clamp(0.0, 1.0);
                        let center = SLOT * (i as f32 + 0.5);
                        SLOT * (scale(x - center, 1.6, SLOT) - 1.0) * under
                    })
                    .sum::<f32>();
            assert!((back - at).abs() < 0.1, "{at}: {x} -> {back}");
        }
        assert_eq!(unstretch(100.0, 8, 1.0, SLOT), 100.0);
    }

    #[test]
    fn the_row_never_widens_past_extra() {
        // Wherever the cursor is over a long row.
        for x in 0..520 {
            let grown: f32 = (0..20)
                .map(|i| {
                    let center = SLOT * (i as f32 + 0.5);
                    SLOT * (scale(center - x as f32, 2.0, SLOT) - 1.0)
                })
                .sum();
            assert!(grown <= extra(2.0, SLOT) + 0.01, "{x}: {grown}");
        }
    }

    #[test]
    fn the_spring_settles_without_overshoot() {
        let mut s = Spring::still(0.0);
        for _ in 0..60 {
            s.step(1.0, Duration::from_millis(16));
            assert!(s.value() <= 1.0);
        }
        assert!(s.settled(1.0));
    }
}
