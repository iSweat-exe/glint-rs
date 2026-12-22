// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What the mascot does: it walks and pauses, sleeps when the PC is left,
//! reacts to a click and celebrates a notification.

use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Act {
    Idle,
    Walk,
    Sleep,
    React,
    Happy,
}

impl Act {
    pub const ALL: [Self; 5] = [
        Self::Idle,
        Self::Walk,
        Self::Sleep,
        Self::React,
        Self::Happy,
    ];

    /// Its name in `mascot.json`, and its file's.
    pub fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Walk => "walk",
            Self::Sleep => "sleep",
            Self::React => "react",
            Self::Happy => "happy",
        }
    }
}

/// Walking, px a second.
const SPEED: f32 = 26.0;
/// The PC left alone this long: it sleeps.
const DOZE: Duration = Duration::from_secs(60);
const REACT: Duration = Duration::from_millis(1400);
const HAPPY: Duration = Duration::from_millis(2600);

pub(crate) struct Life {
    pub act: Act,
    /// When the act started, and when it ends.
    pub since: Instant,
    until: Instant,
    /// Along its perch, 0..1.
    pub at: f32,
    /// 1: to the right; -1: to the left.
    heading: f32,
    stepped: Instant,
    /// A notification was waiting at the last step.
    excited: bool,
    seed: u32,
}

impl Life {
    pub fn new(now: Instant, seed: u32) -> Self {
        Self {
            act: Act::Idle,
            since: now,
            until: now + Duration::from_secs(2),
            at: 0.5,
            heading: 1.0,
            stepped: now,
            excited: false,
            seed: seed | 1,
        }
    }

    /// Between `from` and `to` ms, at random (xorshift).
    fn some(&mut self, from: u64, to: u64) -> Duration {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        Duration::from_millis(from + u64::from(self.seed) % (to - from))
    }

    fn start(&mut self, act: Act, now: Instant, lasts: Duration) {
        self.act = act;
        self.since = now;
        self.until = now + lasts;
    }

    pub fn clicked(&mut self, now: Instant) {
        self.start(Act::React, now, REACT);
    }

    /// `width`: of the perch, px. `away`: how long the user has done nothing.
    pub fn step(&mut self, now: Instant, width: f32, away: Duration, excited: bool) {
        let dt = now.saturating_duration_since(self.stepped).as_secs_f32();
        self.stepped = now;
        // A new notification is worth a party, asleep or not.
        if excited && !self.excited {
            self.start(Act::Happy, now, HAPPY);
        }
        self.excited = excited;
        let busy = matches!(self.act, Act::React | Act::Happy) && now < self.until;
        if busy {
            return;
        }
        if away >= DOZE {
            if self.act != Act::Sleep {
                self.start(Act::Sleep, now, Duration::ZERO);
            }
            return;
        }
        if self.act == Act::Walk && width > 0.0 {
            // A late tick does not make it jump.
            self.at += self.heading * SPEED * dt.min(0.2) / width;
            if !(0.0..=1.0).contains(&self.at) {
                self.at = self.at.clamp(0.0, 1.0);
                self.heading = -self.heading;
            }
        }
        if now < self.until && self.act != Act::Sleep {
            return;
        }
        if self.act == Act::Walk {
            let rest = self.some(1500, 5000);
            self.start(Act::Idle, now, rest);
        } else {
            let walk = self.some(3000, 9000);
            if walk.as_millis().is_multiple_of(3) {
                self.heading = -self.heading;
            }
            self.start(Act::Walk, now, walk);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AWAKE: Duration = Duration::ZERO;

    fn after(t: Instant, ms: u64) -> Instant {
        t + Duration::from_millis(ms)
    }

    #[test]
    fn it_walks_and_stays_on_its_perch() {
        let t = Instant::now();
        let mut life = Life::new(t, 7);
        let mut walked = false;
        for i in 1..4000 {
            life.step(after(t, i * 50), 300.0, AWAKE, false);
            assert!((0.0..=1.0).contains(&life.at));
            walked |= life.act == Act::Walk;
        }
        assert!(walked);
    }

    #[test]
    fn it_sleeps_when_left_and_wakes_up() {
        let t = Instant::now();
        let mut life = Life::new(t, 7);
        life.step(after(t, 100), 300.0, DOZE, false);
        assert_eq!(life.act, Act::Sleep);
        life.step(after(t, 200), 300.0, AWAKE, false);
        assert_ne!(life.act, Act::Sleep);
    }

    #[test]
    fn a_notification_is_celebrated_once() {
        let t = Instant::now();
        let mut life = Life::new(t, 7);
        life.step(after(t, 100), 300.0, AWAKE, true);
        assert_eq!(life.act, Act::Happy);
        life.step(after(t, 4000), 300.0, AWAKE, true);
        assert_ne!(life.act, Act::Happy);
    }

    #[test]
    fn a_click_makes_it_react() {
        let t = Instant::now();
        let mut life = Life::new(t, 7);
        life.clicked(t);
        life.step(after(t, 100), 300.0, DOZE, false);
        assert_eq!(life.act, Act::React);
    }
}
