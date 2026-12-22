// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! An app being started jumps in the bar until it has a window, as on macOS:
//! the click was taken.

use std::time::{Duration, Instant};

use crate::bar::{self, JUMP};

/// An app that shows no window by then is left alone.
const PATIENCE: Duration = Duration::from_secs(8);

#[derive(Clone, Copy)]
pub(super) struct Launch {
    since: Instant,
    /// When its window was seen.
    there: Option<Instant>,
}

impl Launch {
    pub(super) fn new(now: Instant) -> Self {
        Self {
            since: now,
            there: None,
        }
    }

    pub(super) fn there(&mut self, at: Instant) {
        self.there.get_or_insert(at);
    }

    /// It ends on a landing: whole jumps, one at least.
    fn end(&self) -> Instant {
        let latest = self.since + PATIENCE;
        let stop = self.there.map_or(latest, |t| t.min(latest));
        let jumps = (stop.saturating_duration_since(self.since).as_secs_f32() / JUMP).ceil();
        self.since + Duration::from_secs_f32(jumps.max(1.0) * JUMP)
    }

    pub(super) fn over(&self, at: Instant) -> bool {
        at >= self.end()
    }

    /// How far up the icon is, px.
    pub(super) fn rise(&self, at: Instant) -> f32 {
        if self.over(at) {
            0.0
        } else {
            bar::bounce(self.since, at)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jumps(n: f32) -> Duration {
        Duration::from_secs_f32(n * JUMP)
    }

    #[test]
    fn it_finishes_its_jump_once_the_window_is_there() {
        let start = Instant::now();
        let mut l = Launch::new(start);
        l.there(start + jumps(1.5));
        assert!(!l.over(start + jumps(1.75)));
        assert!(l.rise(start + jumps(1.5)) > 0.0);
        assert!(l.over(start + jumps(2.01)));
        assert_eq!(l.rise(start + jumps(2.01)), 0.0);
    }

    #[test]
    fn one_jump_even_for_an_app_there_at_once() {
        let start = Instant::now();
        let mut l = Launch::new(start);
        l.there(start);
        assert!(!l.over(start + jumps(0.5)));
        assert!(l.over(start + jumps(1.01)));
    }

    #[test]
    fn it_gives_up_on_an_app_that_shows_nothing() {
        let start = Instant::now();
        let l = Launch::new(start);
        assert!(!l.over(start + PATIENCE - jumps(1.0)));
        assert!(l.over(start + PATIENCE + jumps(1.0)));
    }
}
