//! The dock's slide (away when the cursor leaves it, back at the screen
//! edge) as a function of time, shared by the UI and the glass.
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

/// Sliding away: the Tauri dock's `sink` (Dock.tsx), ease-in.
pub const SINK: Curve = Curve(0.4, 0.0, 1.0, 1.0);
pub const SINK_TIME: Duration = Duration::from_millis(170);
/// Coming back: an ease-out standing in for the Tauri dock's gentle spring.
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

/// A value going from `from` to `to` over `duration`, starting at `start`
/// (logical px of vertical offset, here).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slide {
    from: f32,
    to: f32,
    /// None: not moving, at `to`.
    start: Option<Instant>,
    duration: Duration,
    curve: Curve,
}

impl Slide {
    pub const fn still(at: f32) -> Self {
        Self {
            from: at,
            to: at,
            start: None,
            duration: Duration::ZERO,
            curve: SINK,
        }
    }

    pub fn new(from: f32, to: f32, start: Instant, duration: Duration, curve: Curve) -> Self {
        Self {
            from,
            to,
            start: Some(start),
            duration,
            curve,
        }
    }

    /// A new slide to `to` starting where this one is at `now`: a slide
    /// interrupted half way turns around without a jump.
    pub fn retarget(&self, now: Instant, to: f32, duration: Duration, curve: Curve) -> Self {
        Self::new(self.at(now), to, now, duration, curve)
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
        let p = t.saturating_duration_since(start).as_secs_f32() / self.duration.as_secs_f32();
        if p >= 1.0 {
            return self.to;
        }
        self.from + (self.to - self.from) * self.curve.ease(p)
    }

    pub fn done(&self, t: Instant) -> bool {
        self.start.is_none_or(|s| t >= s + self.duration)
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
    fn still_is_done_and_stays() {
        let s = Slide::still(12.0);
        assert!(s.done(Instant::now()));
        assert_eq!(s.at(Instant::now()), 12.0);
    }
}
