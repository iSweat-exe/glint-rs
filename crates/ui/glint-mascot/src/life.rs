// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What the mascot does: it walks, takes breaks, hops and parachutes, sleeps
//! when the PC is left, and reacts to clicks, notifications, music, the night
//! and AI limits nearly used up.

use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Act {
    Idle,
    Walk,
    Sleep,
    React,
    Happy,
    /// One of the mascot's own breaks, by its place in `pauses`.
    Pause(u8),
    /// An AI limit is nearly used up.
    Limit,
    Late,
    /// Clicked too much.
    Dizzy,
    Music,
    /// A hop.
    Jump,
    /// Up high, to come down by parachute.
    Leap,
    Chute,
    /// In the user's hand.
    Held,
    /// Let go from low down.
    Fall,
    /// Claude Code is working: so is it.
    Work,
    /// Claude Code waits for the user: it hops and calls.
    Call,
    /// Claude Code is compacting its context.
    Compact,
    /// Fading away, away, and coming back.
    Vanish,
    Gone,
    Appear,
}

impl Act {
    /// All but the breaks, which each mascot names.
    pub const BASE: [Self; 17] = [
        Self::Idle,
        Self::Walk,
        Self::Sleep,
        Self::React,
        Self::Happy,
        Self::Limit,
        Self::Late,
        Self::Dizzy,
        Self::Music,
        Self::Jump,
        Self::Leap,
        Self::Chute,
        Self::Held,
        Self::Fall,
        Self::Work,
        Self::Call,
        Self::Compact,
    ];

    /// Its name in `mascot.json`, and its file's (a break has its own).
    pub fn name(self) -> &'static str {
        match self {
            Self::Idle | Self::Pause(_) | Self::Vanish | Self::Gone | Self::Appear => "idle",
            Self::Walk => "walk",
            Self::Sleep => "sleep",
            Self::React => "react",
            Self::Happy => "happy",
            Self::Limit => "limit",
            Self::Late => "late",
            Self::Dizzy => "dizzy",
            Self::Music => "music",
            Self::Jump | Self::Leap => "jump",
            Self::Chute => "chute",
            Self::Held => "held",
            Self::Fall => "jump",
            Self::Work => "work",
            Self::Call => "call",
            Self::Compact => "compact",
        }
    }

    pub fn airborne(self) -> bool {
        matches!(self, Self::Jump | Self::Leap | Self::Chute | Self::Fall)
    }
}

/// What is around the mascot, as of a step.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct World {
    /// Of the perch, px.
    pub width: f32,
    /// How long the user has done nothing.
    pub away: Duration,
    /// A notification is waiting.
    pub excited: bool,
    /// An AI limit is nearly used up.
    pub limit: bool,
    pub night: bool,
    pub music: bool,
    /// Claude Code is at work, waits for the user, or compacts.
    pub working: bool,
    pub waiting: bool,
    pub compacting: bool,
    /// When a turn of it last ended well, and badly (0: never).
    pub done: u64,
    pub failed: u64,
    /// Room above, and the pictures for it.
    pub hops: bool,
    pub chutes: bool,
    /// The mascot's breaks.
    pub pauses: u8,
}

/// Walking, px a second.
const SPEED: f32 = 26.0;
/// Drifting under the parachute.
const DRIFT: f32 = 14.0;
/// The PC left alone this long: it sleeps.
const DOZE: Duration = Duration::from_secs(60);
const REACT: Duration = Duration::from_millis(1400);
const HAPPY: Duration = Duration::from_millis(2600);
const DIZZY: Duration = Duration::from_millis(3200);
const LIMIT: Duration = Duration::from_secs(6);
const JUMP: Duration = Duration::from_millis(650);
const LEAP: Duration = Duration::from_millis(650);
const FALL: Duration = Duration::from_millis(3000);
/// Between two hops when it calls.
const CALL: Duration = Duration::from_millis(1100);
/// How high a hop and a leap go, px.
const HOP_HEIGHT: f32 = 22.0;
const LEAP_HEIGHT: f32 = 96.0;
/// Clicks this close together add up; three make it dizzy.
const STREAK: Duration = Duration::from_millis(700);
/// Falling from higher than this, px, it opens its parachute.
const HIGH: f32 = 40.0;
/// The parachute's and a plain fall's speed, px a second (and a second²).
const SINK: f32 = 45.0;
const GRAVITY: f32 = 1400.0;
/// How long it takes to fade, away or back.
const FADE: Duration = Duration::from_millis(700);
/// How long it stays about, and away, with nothing going on, ms.
const ABOUT: (u32, u32) = (180_000, 360_000);
const AWAY: (u32, u32) = (60_000, 180_000);
/// After something went on, it stays at least this long.
const LINGER: Duration = Duration::from_secs(60);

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
    /// A notification was waiting, a limit nearly used up, at the last step.
    excited: bool,
    limited: bool,
    /// The last `done` and `failed` seen; `None` before the first step.
    ended: Option<(u64, u64)>,
    clicked: Option<Instant>,
    streak: u8,
    seed: u32,
    /// When it may next hide.
    about_until: Instant,
    /// The height a fall or a parachute started at, px.
    from: f32,
    /// How far past its perch's end a fall started, px.
    aside: f32,
    /// Let go by the user: it is glad once down.
    dropped: bool,
}

impl Life {
    pub fn new(now: Instant, seed: u32) -> Self {
        let mut life = Self {
            act: Act::Idle,
            since: now,
            until: now + Duration::from_secs(2),
            at: 0.5,
            heading: 1.0,
            stepped: now,
            excited: false,
            limited: false,
            ended: None,
            clicked: None,
            streak: 0,
            seed: seed | 1,
            about_until: now,
            from: 0.0,
            aside: 0.0,
            dropped: false,
        };
        life.about_until = now + life.some(ABOUT.0, ABOUT.1);
        life
    }

    pub fn goes_left(&self) -> bool {
        self.heading < 0.0
    }

    /// A number at random under `to` (xorshift).
    fn roll(&mut self, to: u32) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed % to.max(1)
    }

    /// Between `from` and `to` ms.
    fn some(&mut self, from: u32, to: u32) -> Duration {
        Duration::from_millis(u64::from(from + self.roll(to - from)))
    }

    fn start(&mut self, act: Act, now: Instant, lasts: Duration) {
        self.act = act;
        self.since = now;
        self.until = now + lasts;
    }

    pub fn grab(&mut self, now: Instant) {
        self.start(Act::Held, now, Duration::ZERO);
    }

    /// Let go at `height` px over its perch, `at` along it and `aside` px past
    /// its end.
    pub fn release(&mut self, now: Instant, at: f32, aside: f32, height: f32, chutes: bool) {
        self.at = at.clamp(0.0, 1.0);
        self.aside = aside;
        self.from = height.max(0.0);
        self.dropped = true;
        self.about_until = self.about_until.max(now + LINGER);
        if chutes && self.from > HIGH {
            let lasts = Duration::from_secs_f32((self.from / SINK).clamp(0.8, 10.0));
            self.start(Act::Chute, now, lasts);
        } else {
            // Past the end of the perch with no height, it still hops back.
            let t = (2.0 * self.from / GRAVITY).sqrt().max(0.25);
            self.start(Act::Fall, now, Duration::from_secs_f32(t));
        }
    }

    /// How far into the act, 0..1.
    fn progress(&self, now: Instant) -> f32 {
        let lasts = self
            .until
            .saturating_duration_since(self.since)
            .as_secs_f32();
        (now.saturating_duration_since(self.since).as_secs_f32() / lasts.max(0.001)).clamp(0.0, 1.0)
    }

    /// How far past its perch's end it is, px.
    pub fn aside(&self, now: Instant) -> f32 {
        match self.act {
            Act::Chute | Act::Fall => self.aside * (1.0 - self.progress(now)),
            _ => 0.0,
        }
    }

    /// 1 is there, 0 invisible.
    pub fn opacity(&self, now: Instant) -> f32 {
        match self.act {
            Act::Vanish => 1.0 - self.progress(now),
            Act::Appear => self.progress(now),
            Act::Gone => 0.0,
            _ => 1.0,
        }
    }

    pub fn clicked(&mut self, now: Instant) {
        let again = self
            .clicked
            .is_some_and(|c| now.saturating_duration_since(c) < STREAK);
        self.streak = if again { self.streak + 1 } else { 1 };
        self.clicked = Some(now);
        self.about_until = self.about_until.max(now + LINGER);
        // In the air, or fading, it has other things to do.
        if self.act.airborne() || matches!(self.act, Act::Vanish | Act::Gone | Act::Appear) {
            return;
        }
        if self.streak >= 3 {
            self.start(Act::Dizzy, now, DIZZY);
        } else if self.act != Act::Dizzy {
            self.start(Act::React, now, REACT);
        }
    }

    /// How high over its perch it is, px.
    pub fn lift(&self, now: Instant) -> f32 {
        let u = self.progress(now);
        match self.act {
            Act::Jump => 4.0 * u * (1.0 - u) * HOP_HEIGHT,
            Act::Leap => (1.0 - (1.0 - u) * (1.0 - u)) * LEAP_HEIGHT,
            Act::Chute => (1.0 - u) * self.from,
            Act::Fall => (1.0 - u * u) * self.from,
            // A hop, a rest, a hop.
            Act::Call => {
                let into = now.saturating_duration_since(self.since).as_millis();
                let u = (into % CALL.as_millis()) as f32 / JUMP.as_millis() as f32;
                if u < 1.0 {
                    4.0 * u * (1.0 - u) * HOP_HEIGHT
                } else {
                    0.0
                }
            }
            _ => 0.0,
        }
    }

    /// Moves along the perch, turning at its ends.
    fn advance(&mut self, speed: f32, dt: f32, width: f32) {
        if width <= 0.0 {
            return;
        }
        // A late tick does not make it jump.
        self.at += self.heading * speed * dt.min(0.2) / width;
        if !(0.0..=1.0).contains(&self.at) {
            self.at = self.at.clamp(0.0, 1.0);
            self.heading = -self.heading;
        }
    }

    pub fn step(&mut self, now: Instant, world: World) {
        let dt = now.saturating_duration_since(self.stepped).as_secs_f32();
        self.stepped = now;
        if self.act == Act::Held {
            return;
        }
        // What goes up comes down before anything else.
        if self.act.airborne() {
            if !(self.dropped && self.act != Act::Jump) {
                let speed = if self.act == Act::Jump { SPEED } else { DRIFT };
                self.advance(speed, dt, world.width);
            }
            if now >= self.until {
                if self.act == Act::Leap {
                    self.from = LEAP_HEIGHT;
                    self.aside = 0.0;
                    self.start(Act::Chute, now, FALL);
                } else if std::mem::take(&mut self.dropped) {
                    self.start(Act::React, now, REACT);
                } else {
                    let rest = self.some(600, 1500);
                    self.start(Act::Idle, now, rest);
                }
            }
            return;
        }
        // Anything going on keeps it about, and brings it back.
        let busy = world.excited
            || world.limit
            || world.music
            || world.working
            || world.waiting
            || world.compacting;
        if busy {
            self.about_until = self.about_until.max(now + LINGER);
        }
        match self.act {
            Act::Gone if busy || now >= self.until => {
                self.start(Act::Appear, now, FADE);
                return;
            }
            Act::Appear if now >= self.until => {
                let about = self.some(ABOUT.0, ABOUT.1);
                self.about_until = self.about_until.max(now + about);
                self.start(Act::Idle, now, Duration::from_millis(800));
            }
            Act::Vanish if busy => {
                self.start(Act::Appear, now, FADE);
                return;
            }
            Act::Vanish if now >= self.until => {
                let away = self.some(AWAY.0, AWAY.1);
                self.start(Act::Gone, now, away);
                return;
            }
            Act::Gone | Act::Appear | Act::Vanish => return,
            _ if !busy && now >= self.about_until => {
                self.start(Act::Vanish, now, FADE);
                return;
            }
            _ => {}
        }
        // A turn that ended since the last step: not the ones before Glint.
        let (done, failed) = self.ended.unwrap_or((world.done, world.failed));
        self.ended = Some((world.done, world.failed));
        // A new notification is worth a party, asleep or not.
        let party = (world.excited && !self.excited) || world.done > done;
        self.excited = world.excited;
        if world.failed > failed {
            self.start(Act::Dizzy, now, DIZZY);
            return;
        }
        if party {
            self.start(Act::Happy, now, HAPPY);
            return;
        }
        let newly_limited = world.limit && !self.limited;
        self.limited = world.limit;
        if matches!(self.act, Act::React | Act::Happy | Act::Dizzy) && now < self.until {
            return;
        }
        // Claude Code first: it calls until answered.
        if world.waiting {
            if self.act != Act::Call {
                self.start(Act::Call, now, Duration::ZERO);
            }
            return;
        }
        if world.compacting {
            if self.act != Act::Compact {
                self.start(Act::Compact, now, Duration::ZERO);
            }
            return;
        }
        if newly_limited {
            self.start(Act::Limit, now, LIMIT);
            return;
        }
        // At work until the answer is finished.
        if world.working {
            if self.act == Act::Limit && now < self.until {
                return;
            }
            if self.act != Act::Work {
                self.start(Act::Work, now, Duration::ZERO);
            }
            return;
        }
        if world.away >= DOZE {
            if self.act != Act::Sleep {
                self.start(Act::Sleep, now, Duration::ZERO);
            }
            return;
        }
        if self.act == Act::Walk {
            self.advance(SPEED, dt, world.width);
        }
        let over = now >= self.until
            || (self.act == Act::Music && !world.music)
            || matches!(self.act, Act::Work | Act::Call | Act::Compact);
        if !over && self.act != Act::Sleep {
            return;
        }
        if self.act == Act::Walk {
            self.rest(now, world);
        } else {
            let walk = self.some(3000, 9000);
            if self.roll(3) == 0 {
                self.heading = -self.heading;
            }
            self.start(Act::Walk, now, walk);
        }
    }

    /// What it does between two walks: what goes on around it first.
    fn rest(&mut self, now: Instant, world: World) {
        let roll = self.roll(100);
        if world.limit && roll < 35 {
            self.start(Act::Limit, now, LIMIT);
        } else if world.music && roll < 70 {
            let lasts = self.some(5000, 9000);
            self.start(Act::Music, now, lasts);
        } else if world.night && roll < 55 {
            let lasts = self.some(6000, 10_000);
            self.start(Act::Late, now, lasts);
        } else if world.hops && (20..32).contains(&roll) {
            self.start(Act::Jump, now, JUMP);
        } else if world.chutes && (32..40).contains(&roll) {
            self.start(Act::Leap, now, LEAP);
        } else if world.pauses > 0 && roll >= 40 {
            let which = self.roll(u32::from(world.pauses)) as u8;
            let lasts = self.some(4000, 7000);
            self.start(Act::Pause(which), now, lasts);
        } else {
            let lasts = self.some(1500, 5000);
            self.start(Act::Idle, now, lasts);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(t: Instant, ms: u64) -> Instant {
        t + Duration::from_millis(ms)
    }

    fn world() -> World {
        World {
            width: 300.0,
            hops: true,
            chutes: true,
            pauses: 6,
            ..World::default()
        }
    }

    #[test]
    fn it_walks_takes_breaks_flies_and_stays_on_its_perch() {
        let t = Instant::now();
        let mut life = Life::new(t, 7);
        let (mut walked, mut paused, mut flew) = (false, false, false);
        for i in 1..40_000 {
            let now = after(t, i * 50);
            life.step(now, world());
            assert!((0.0..=1.0).contains(&life.at));
            assert!(life.act.airborne() || life.lift(now) == 0.0);
            walked |= life.act == Act::Walk;
            paused |= matches!(life.act, Act::Pause(_));
            flew |= life.act == Act::Chute;
        }
        assert!(walked && paused && flew);
    }

    #[test]
    fn it_sleeps_when_left_and_wakes_up() {
        let t = Instant::now();
        let mut life = Life::new(t, 7);
        let away = World {
            away: DOZE,
            ..world()
        };
        life.step(after(t, 100), away);
        assert_eq!(life.act, Act::Sleep);
        life.step(after(t, 200), world());
        assert_ne!(life.act, Act::Sleep);
    }

    #[test]
    fn a_notification_is_celebrated_once() {
        let t = Instant::now();
        let mut life = Life::new(t, 7);
        let notified = World {
            excited: true,
            ..world()
        };
        life.step(after(t, 100), notified);
        assert_eq!(life.act, Act::Happy);
        life.step(after(t, 4000), notified);
        assert_ne!(life.act, Act::Happy);
    }

    #[test]
    fn claude_code_is_shown_as_it_goes() {
        let t = Instant::now();
        let mut life = Life::new(t, 7);
        let mut step = |i: u64, world: World| {
            life.step(after(t, i * 100), world);
            life.act
        };
        let claude = World {
            working: true,
            done: 5,
            ..world()
        };
        // An end from before is not celebrated.
        assert_eq!(step(1, claude), Act::Work);
        let asks = World {
            working: false,
            waiting: true,
            ..claude
        };
        assert_eq!(step(2, asks), Act::Call);
        assert_eq!(step(100, asks), Act::Call);
        let compacts = World {
            waiting: false,
            compacting: true,
            ..asks
        };
        assert_eq!(step(101, compacts), Act::Compact);
        let done = World {
            compacting: false,
            done: 6,
            ..compacts
        };
        assert_eq!(step(102, done), Act::Happy);
        assert_eq!(step(200, World { failed: 1, ..done }), Act::Dizzy);
    }

    #[test]
    fn three_quick_clicks_make_it_dizzy() {
        let t = Instant::now();
        let mut life = Life::new(t, 7);
        life.clicked(t);
        assert_eq!(life.act, Act::React);
        life.clicked(after(t, 200));
        life.clicked(after(t, 400));
        assert_eq!(life.act, Act::Dizzy);
    }

    #[test]
    fn it_hides_when_nothing_goes_on_and_not_when_busy() {
        let t = Instant::now();
        let mut life = Life::new(t, 7);
        let mut gone = false;
        for i in 1..20_000 {
            life.step(after(t, i * 100), world());
            gone |= life.act == Act::Gone;
        }
        assert!(gone);
        let busy = World {
            working: true,
            ..world()
        };
        let mut life = Life::new(t, 7);
        for i in 1..20_000 {
            life.step(after(t, i * 100), busy);
            assert!(!matches!(life.act, Act::Gone | Act::Vanish));
        }
    }

    #[test]
    fn dropped_from_high_it_parachutes_down_to_its_perch() {
        let t = Instant::now();
        let mut life = Life::new(t, 7);
        life.grab(t);
        life.step(after(t, 100), world());
        assert_eq!(life.act, Act::Held);
        life.release(after(t, 200), 0.3, -40.0, 450.0, true);
        assert_eq!(life.act, Act::Chute);
        assert!(life.lift(after(t, 300)) > 400.0);
        assert!(life.aside(after(t, 300)) < -30.0);
        for i in 3..200 {
            life.step(after(t, i * 100), world());
        }
        assert!(!life.act.airborne());
        assert_eq!(life.lift(after(t, 20_000)), 0.0);
        assert!((life.at - 0.3).abs() < 0.5);
    }

    #[test]
    fn a_limit_nearly_used_up_is_shown_at_once() {
        let t = Instant::now();
        let mut life = Life::new(t, 7);
        let short = World {
            limit: true,
            ..world()
        };
        life.step(after(t, 100), short);
        assert_eq!(life.act, Act::Limit);
    }
}
