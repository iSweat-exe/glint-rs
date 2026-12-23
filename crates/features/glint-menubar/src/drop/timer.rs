// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The drop's countdown: a plain one, or a Pomodoro (25 minutes of work, then
//! 5 of break). It is made of times, not of frames, and ends with Glint.

use std::time::{Duration, Instant};

const FOCUS: u64 = 25;
const BREAK: u64 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Plain,
    Focus,
    Break,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Timer {
    #[default]
    Idle,
    Running {
        end: Instant,
        phase: Phase,
    },
    Paused {
        left: Duration,
        phase: Phase,
    },
    Done {
        phase: Phase,
    },
}

impl Timer {
    pub fn plain(now: Instant, minutes: u64) -> Self {
        Self::Running {
            end: now + Duration::from_secs(minutes * 60),
            phase: Phase::Plain,
        }
    }

    pub fn pomodoro(now: Instant) -> Self {
        Self::Running {
            end: now + Duration::from_secs(FOCUS * 60),
            phase: Phase::Focus,
        }
    }

    pub fn left(&self, now: Instant) -> Duration {
        match *self {
            Self::Running { end, .. } => end.saturating_duration_since(now),
            Self::Paused { left, .. } => left,
            _ => Duration::ZERO,
        }
    }

    /// Pause, or go on.
    pub fn toggled(self, now: Instant) -> Self {
        match self {
            Self::Running { phase, .. } => Self::Paused {
                left: self.left(now),
                phase,
            },
            Self::Paused { left, phase } => Self::Running {
                end: now + left,
                phase,
            },
            other => other,
        }
    }

    /// Once per tick: the phase that just ended. Work goes on to its break.
    pub fn step(&mut self, now: Instant) -> Option<Phase> {
        let Self::Running { end, phase } = *self else {
            return None;
        };
        if now < end {
            return None;
        }
        *self = match phase {
            Phase::Focus => Self::Running {
                end: now + Duration::from_secs(BREAK * 60),
                phase: Phase::Break,
            },
            _ => Self::Done { phase },
        };
        Some(phase)
    }

    /// "24:59".
    pub fn text(&self, now: Instant) -> String {
        // The second being run counts whole.
        let s = self.left(now).as_millis().div_ceil(1000);
        format!("{}:{:02}", s / 60, s % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_pauses_and_goes_on_where_it_was() {
        let start = Instant::now();
        let t = Timer::plain(start, 5);
        assert_eq!(t.text(start), "5:00");
        let later = start + Duration::from_secs(61);
        let held = t.toggled(later);
        assert_eq!(held.text(later + Duration::from_secs(600)), "3:59");
        let on = held.toggled(later + Duration::from_secs(600));
        assert_eq!(on.text(later + Duration::from_secs(600)), "3:59");
    }

    #[test]
    fn work_goes_on_to_its_break_and_a_plain_one_ends() {
        let start = Instant::now();
        let mut t = Timer::pomodoro(start);
        assert_eq!(t.step(start), None);
        let done = start + Duration::from_secs(FOCUS * 60);
        assert_eq!(t.step(done), Some(Phase::Focus));
        assert_eq!(t.text(done), "5:00");
        let rested = done + Duration::from_secs(BREAK * 60);
        assert_eq!(t.step(rested), Some(Phase::Break));
        assert!(matches!(t, Timer::Done { .. }));
        let mut plain = Timer::plain(start, 1);
        assert_eq!(
            plain.step(start + Duration::from_secs(60)),
            Some(Phase::Plain)
        );
        assert_eq!(plain.step(start + Duration::from_secs(61)), None);
    }
}
