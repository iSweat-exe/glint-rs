// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! A widget that opens something sinks a little under the press: down while
//! the button is held, back up on its release.

use std::time::{Duration, Instant};

use glint_geometry::motion::{RISE, Slide};

/// How much smaller a widget is drawn, all the way down.
const DEPTH: f32 = 0.06;
const DOWN: Duration = Duration::from_millis(90);
const UP: Duration = Duration::from_millis(220);

/// A widget pressed, or coming back up.
#[derive(Clone, Copy)]
pub(super) struct Sink {
    /// Its slot.
    slot: &'static str,
    /// 0: at rest, 1: all the way down.
    depth: Slide,
    held: bool,
}

impl Sink {
    pub(super) fn press(slot: &'static str, now: Instant) -> Self {
        Self {
            slot,
            depth: Slide::new(0.0, 1.0, now, DOWN, RISE),
            held: true,
        }
    }

    pub(super) fn held(&self) -> bool {
        self.held
    }

    /// The button went up.
    pub(super) fn release(&mut self) {
        self.held = false;
    }

    /// Turns back up once released, but only after reaching the bottom: a
    /// quick click is seen too.
    pub(super) fn step(&mut self, at: Instant) {
        if !self.held && self.depth.target() == 1.0 && self.depth.done(at) {
            self.depth = self.depth.retarget(at, 0.0, UP, RISE);
        }
    }

    /// Frames are needed.
    pub(super) fn moving(&self, at: Instant) -> bool {
        !self.depth.done(at) || (!self.held && self.depth.target() == 1.0)
    }

    /// Back at rest.
    pub(super) fn over(&self, at: Instant) -> bool {
        !self.held && self.depth.target() == 0.0 && self.depth.done(at)
    }

    /// The size the widget in `slot` is drawn at (1: its own).
    pub(super) fn scale(&self, slot: &str, at: Instant) -> f32 {
        if slot == self.slot {
            1.0 - DEPTH * self.depth.at(at)
        } else {
            1.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stays_down_while_held() {
        let start = Instant::now();
        let mut sink = Sink::press("clock", start);
        assert_eq!(sink.scale("clock", start), 1.0);
        let later = start + Duration::from_secs(2);
        sink.step(later);
        assert!((sink.scale("clock", later) - 0.94).abs() < 1e-4);
        assert!(!sink.moving(later) && !sink.over(later));
        // The others do not move.
        assert_eq!(sink.scale("weather", later), 1.0);
    }

    #[test]
    fn a_quick_click_goes_all_the_way_down_then_up() {
        let start = Instant::now();
        let mut sink = Sink::press("clock", start);
        sink.release();
        sink.step(start + Duration::from_millis(10));
        assert!(sink.moving(start + Duration::from_millis(10)));
        let down = start + DOWN;
        assert!((sink.scale("clock", down) - 0.94).abs() < 1e-4);
        sink.step(down);
        let up = down + UP;
        assert_eq!(sink.scale("clock", up), 1.0);
        assert!(sink.over(up) && !sink.moving(up));
    }
}
