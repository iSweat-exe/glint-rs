// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The dock's motion as functions of time, shared by the UI and the glass:
//! the slide (away when the cursor leaves it, back at the screen edge), on a
//! spring, and the menus' curves.
//!
//! Two windows, two swap chains: DWM shows whatever each one last presented.
//! If the UI moved the pill frame by frame and told the glass where it went,
//! the glass would always be a frame (or an IPC round trip) behind. Instead
//! both get the same `Slide` once, when it starts, and each evaluates it for
//! the vblank its frame will be shown at (`clock::next_vblank`): two frames
//! made independently, for the same instant.

use std::time::{Duration, Instant};

/// Easing as a CSS `cubic-bezier(x1, y1, x2, y2)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curve(pub f32, pub f32, pub f32, pub f32);

/// Sliding away: ease-in.
pub const SINK: Curve = Curve(0.4, 0.0, 1.0, 1.0);
pub const SINK_TIME: Duration = Duration::from_millis(170);
/// Coming back: an ease-out standing in for a gentle spring.
pub const RISE: Curve = Curve(0.2, 0.9, 0.3, 1.0);
pub const RISE_TIME: Duration = Duration::from_millis(280);

impl Curve {
    /// Progress (0..1) of the eased value at time fraction `p` (0..1).
    pub fn ease(&self, p: f32) -> f32 {
        let p = p.clamp(0.0, 1.0);
        let Curve(x1, y1, x2, y2) = *self;
        let bez = |a: f32, b: f32, t: f32| {
            let u = 1.0 - t;
            3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
        };
        let dbez = |a: f32, b: f32, t: f32| {
            let u = 1.0 - t;
            3.0 * u * u * a + 6.0 * u * t * (b - a) + 3.0 * t * t * (1.0 - b)
        };
        // Solve x(t) = p: Newton first, bisection if the slope is flat.
        let mut t = p;
        for _ in 0..8 {
            let err = bez(x1, x2, t) - p;
            if err.abs() < 1e-6 {
                return bez(y1, y2, t);
            }
            let d = dbez(x1, x2, t);
            if d.abs() < 1e-6 {
                break;
            }
            t = (t - err / d).clamp(0.0, 1.0);
        }
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        t = p;
        for _ in 0..32 {
            let x = bez(x1, x2, t);
            if (x - p).abs() < 1e-6 {
                break;
            }
            if x < p {
                lo = t;
            } else {
                hi = t;
            }
            t = (lo + hi) * 0.5;
        }
        bez(y1, y2, t)
    }
}

/// How far along its way a spring is when its time is up: `omega * duration`.
/// At 8, less than half a px of 100 is left.
const SETTLE: f32 = 8.0;

/// A critically damped spring `t` seconds after being `offset` from its
/// target at `velocity` (per second): its offset and velocity then. No
/// bounce, and exact at any `t`: both windows can evaluate it for a vblank.
pub fn spring(offset: f32, velocity: f32, omega: f32, t: f32) -> (f32, f32) {
    let c = velocity + omega * offset;
    let decay = (-omega * t).exp();
    ((offset + c * t) * decay, (velocity - omega * c * t) * decay)
}

/// How a `Slide` gets there.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Path {
    Eased(Curve),
    /// A spring leaving `from` at `velocity` per second.
    Sprung {
        velocity: f32,
    },
}

/// A value going from `from` to `to` over `duration`, starting at `start`
/// (logical px of vertical offset, here).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slide {
    from: f32,
    to: f32,
    /// None: not moving, at `to`.
    start: Option<Instant>,
    duration: Duration,
    path: Path,
}

impl Slide {
    pub const fn still(at: f32) -> Self {
        Self {
            from: at,
            to: at,
            start: None,
            duration: Duration::ZERO,
            path: Path::Eased(SINK),
        }
    }

    pub fn new(from: f32, to: f32, start: Instant, duration: Duration, curve: Curve) -> Self {
        Self {
            from,
            to,
            start: Some(start),
            duration,
            path: Path::Eased(curve),
        }
    }

    /// A new slide to `to` starting where this one is at `now`: a slide
    /// interrupted half way turns around without a jump.
    pub fn retarget(&self, now: Instant, to: f32, duration: Duration, curve: Curve) -> Self {
        Self::new(self.at(now), to, now, duration, curve)
    }

    /// A spring to `to`, from where this slide is at `now` and as fast as it
    /// is going: turned around half way, it slows down before coming back.
    pub fn spring_to(&self, now: Instant, to: f32, duration: Duration) -> Self {
        Self {
            from: self.at(now),
            to,
            start: Some(now),
            duration,
            path: Path::Sprung {
                velocity: self.velocity(now),
            },
        }
    }

    /// Per second, at `t`.
    fn velocity(&self, t: Instant) -> f32 {
        let Some(start) = self.start else {
            return 0.0;
        };
        if self.done(t) || self.duration.is_zero() {
            return 0.0;
        }
        match self.path {
            Path::Sprung { velocity } => {
                let omega = SETTLE / self.duration.as_secs_f32();
                let t = t.saturating_duration_since(start).as_secs_f32();
                spring(self.from - self.to, velocity, omega, t).1
            }
            Path::Eased(_) => {
                const STEP: Duration = Duration::from_millis(1);
                (self.at(t + STEP) - self.at(t)) / STEP.as_secs_f32()
            }
        }
    }

    /// Where the slide goes (where it stays once done).
    pub fn target(&self) -> f32 {
        self.to
    }

    pub fn at(&self, t: Instant) -> f32 {
        let Some(start) = self.start else {
            return self.to;
        };
        if self.duration.is_zero() {
            return self.to;
        }
        let elapsed = t.saturating_duration_since(start).as_secs_f32();
        let p = elapsed / self.duration.as_secs_f32();
        if p >= 1.0 {
            return self.to;
        }
        match self.path {
            Path::Eased(curve) => self.from + (self.to - self.from) * curve.ease(p),
            Path::Sprung { velocity } => {
                let omega = SETTLE / self.duration.as_secs_f32();
                self.to + spring(self.from - self.to, velocity, omega, elapsed).0
            }
        }
    }

    pub fn done(&self, t: Instant) -> bool {
        self.start.is_none_or(|s| t >= s + self.duration)
    }
}

// ---------------------------------------------------------------- shapes

/// A rounded rectangle the dock draws (pill, menu, panel): logical px of
/// the dock window, with its opacity. The glass draws one surface per shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// Corner radius.
    pub r: f32,
    pub opacity: f32,
}

/// Opens with a spring-like overshoot (the popovers).
pub const OPEN: Curve = Curve(0.3, 1.25, 0.5, 1.0);
pub const OPEN_TIME: Duration = Duration::from_millis(340);
/// Closes into its anchor, ease-in.
pub const CLOSE: Curve = Curve(0.4, 0.0, 0.9, 0.6);
pub const CLOSE_TIME: Duration = Duration::from_millis(220);
/// The right-click menu appears at once and fades out (macOS menus).
pub const MENU_IN: Duration = Duration::from_millis(60);
pub const MENU_OUT: Duration = Duration::from_millis(200);
pub const LINEAR: Curve = Curve(0.0, 0.0, 1.0, 1.0);

/// How a shape opens and closes: `progress` goes 0 -> 1 (open) and back to
/// 0 (closed). At 0 the shape is `from_scale` of its size around `origin`,
/// `nudge` px lower, and transparent. Like `Slide`, it is handed to the glass
/// once, and both sides evaluate it for the same vblank.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grow {
    pub progress: Slide,
    /// The point it grows from (the anchor's edge), logical px.
    pub origin: (f32, f32),
    pub from_scale: f32,
    pub nudge: f32,
}

impl Grow {
    /// A fade in place (the right-click menu).
    pub fn fade(progress: Slide) -> Self {
        Self {
            progress,
            origin: (0.0, 0.0),
            from_scale: 1.0,
            nudge: 0.0,
        }
    }

    /// `shape` as it is at time `t`.
    pub fn apply(&self, shape: Shape, t: Instant) -> Shape {
        let p = self.progress.at(t);
        let k = self.from_scale + (1.0 - self.from_scale) * p;
        let (ox, oy) = self.origin;
        Shape {
            x: ox + (shape.x - ox) * k,
            y: oy + (shape.y - oy) * k + self.nudge * (1.0 - p),
            w: shape.w * k,
            h: shape.h * k,
            r: shape.r * k,
            // Opacity arrives early (popovers fade in fast) and stays in 0..1
            // through the overshoot.
            // What grows is there almost at once: its content is not faded with
            // it, and must not be ahead of it.
            opacity: shape.opacity
                * (p * if self.from_scale < 1.0 { 4.0 } else { 1.6 }).clamp(0.0, 1.0),
        }
    }

    pub fn done(&self, t: Instant) -> bool {
        self.progress.done(t)
    }

    /// Closed (or closing and done): the shape can go.
    pub fn closed(&self, t: Instant) -> bool {
        self.progress.target() == 0.0 && self.progress.done(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curves_start_at_0_and_end_at_1() {
        for c in [SINK, RISE, Curve(0.25, 0.1, 0.25, 1.0)] {
            assert!(c.ease(0.0).abs() < 1e-4);
            assert!((c.ease(1.0) - 1.0).abs() < 1e-4);
        }
    }

    #[test]
    fn curves_are_monotonic() {
        for c in [SINK, RISE] {
            let mut last = 0.0;
            for i in 0..=100 {
                let v = c.ease(i as f32 / 100.0);
                assert!(v + 1e-4 >= last, "{c:?} at {i}: {v} < {last}");
                last = v;
            }
        }
    }

    #[test]
    fn ease_in_is_slow_first_and_ease_out_fast_first() {
        assert!(SINK.ease(0.5) < 0.5);
        assert!(RISE.ease(0.5) > 0.5);
    }

    #[test]
    fn slide_goes_from_to_and_ends() {
        let t0 = Instant::now();
        let s = Slide::new(0.0, 80.0, t0, Duration::from_millis(200), SINK);
        assert_eq!(s.at(t0), 0.0);
        assert!(!s.done(t0 + Duration::from_millis(100)));
        let mid = s.at(t0 + Duration::from_millis(100));
        assert!(mid > 0.0 && mid < 80.0);
        assert_eq!(s.at(t0 + Duration::from_millis(200)), 80.0);
        assert!(s.done(t0 + Duration::from_millis(200)));
        // Before its start (a vblank prediction can be early): still at `from`.
        assert_eq!(
            s.at(t0.checked_sub(Duration::from_millis(5)).unwrap_or(t0)),
            0.0
        );
    }

    #[test]
    fn retarget_starts_where_the_slide_is() {
        let t0 = Instant::now();
        let s = Slide::new(0.0, 80.0, t0, Duration::from_millis(200), SINK);
        let t1 = t0 + Duration::from_millis(120);
        let back = s.retarget(t1, 0.0, RISE_TIME, RISE);
        assert!((back.at(t1) - s.at(t1)).abs() < 1e-4);
        assert_eq!(back.target(), 0.0);
    }

    #[test]
    fn a_spring_reaches_its_target_without_passing_it() {
        let t0 = Instant::now();
        let time = Duration::from_millis(280);
        let s = Slide::still(100.0).spring_to(t0, 0.0, time);
        assert_eq!(s.at(t0), 100.0);
        let mut last = 100.0;
        for ms in 1..280 {
            let v = s.at(t0 + Duration::from_millis(ms));
            assert!((0.0..=last).contains(&v), "{ms} ms: {v}");
            last = v;
        }
        // Nearly there before it snaps.
        assert!(last < 0.5);
        assert_eq!(s.at(t0 + time), 0.0);
    }

    #[test]
    fn a_spring_turned_around_keeps_its_speed() {
        let t0 = Instant::now();
        let time = Duration::from_millis(280);
        let away = Slide::still(0.0).spring_to(t0, 100.0, time);
        let t1 = t0 + Duration::from_millis(60);
        let back = away.spring_to(t1, 0.0, time);
        assert!((back.at(t1) - away.at(t1)).abs() < 1e-4);
        // Still on its way out for a moment, then back without passing 0.
        assert!(back.at(t1 + Duration::from_millis(8)) > back.at(t1));
        for ms in 0..280 {
            assert!(back.at(t1 + Duration::from_millis(ms)) >= 0.0);
        }
    }

    #[test]
    fn a_spring_of_no_time_is_there_at_once() {
        let t0 = Instant::now();
        let s = Slide::still(100.0).spring_to(t0, 0.0, Duration::ZERO);
        assert_eq!(s.at(t0), 0.0);
        assert!(s.done(t0));
    }

    #[test]
    fn still_is_done_and_stays() {
        let s = Slide::still(12.0);
        assert!(s.done(Instant::now()));
        assert_eq!(s.at(Instant::now()), 12.0);
    }

    fn shape() -> Shape {
        Shape {
            x: 100.0,
            y: 200.0,
            w: 300.0,
            h: 100.0,
            r: 20.0,
            opacity: 1.0,
        }
    }

    #[test]
    fn grow_starts_small_at_its_origin_and_ends_as_the_shape() {
        let t0 = Instant::now();
        let g = Grow {
            progress: Slide::new(0.0, 1.0, t0, OPEN_TIME, OPEN),
            origin: (250.0, 300.0),
            from_scale: 0.5,
            nudge: 10.0,
        };
        let s0 = g.apply(shape(), t0);
        assert_eq!(
            (s0.x, s0.y, s0.w, s0.h, s0.r),
            (175.0, 260.0, 150.0, 50.0, 10.0)
        );
        assert_eq!(s0.opacity, 0.0);
        let s1 = g.apply(shape(), t0 + OPEN_TIME);
        assert_eq!(s1, shape());
        assert!(g.done(t0 + OPEN_TIME) && !g.closed(t0 + OPEN_TIME));
    }

    #[test]
    fn grow_overshoots_but_opacity_stays_in_range() {
        let t0 = Instant::now();
        let g = Grow {
            progress: Slide::new(0.0, 1.0, t0, OPEN_TIME, OPEN),
            origin: (250.0, 300.0),
            from_scale: 0.35,
            nudge: 10.0,
        };
        let peak = (1..100)
            .map(|i| g.apply(shape(), t0 + OPEN_TIME * i / 100).w)
            .fold(0.0, f32::max);
        assert!(peak > 300.0, "the open curve overshoots");
        for i in 0..=100 {
            let o = g.apply(shape(), t0 + OPEN_TIME * i / 100).opacity;
            assert!((0.0..=1.0).contains(&o));
        }
    }

    #[test]
    fn fade_keeps_the_shape_and_closes() {
        let t0 = Instant::now();
        let g = Grow::fade(Slide::new(1.0, 0.0, t0, MENU_OUT, LINEAR));
        let mid = g.apply(shape(), t0 + MENU_OUT / 2);
        assert_eq!((mid.x, mid.y, mid.w, mid.h), (100.0, 200.0, 300.0, 100.0));
        assert!(mid.opacity > 0.0 && mid.opacity <= 1.0);
        assert!(g.closed(t0 + MENU_OUT));
    }
}
