// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Scrolling: a position that glides to where it was asked to go, along a
//! critically damped spring (no bounce), whatever the frame rate.

use std::time::Duration;

/// How fast it follows (1/s): about 0.25 s to get there.
const SPEED: f32 = 17.0;
/// Closer than this, and as slow, it has arrived (px).
const REST: f32 = 0.2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Scroll {
    at: f32,
    to: f32,
    velocity: f32,
    /// As far as it goes.
    max: f32,
}

impl Scroll {
    pub fn at(&self) -> f32 {
        self.at
    }

    /// Where it is going.
    pub fn target(&self) -> f32 {
        self.to
    }

    pub fn max(&self) -> f32 {
        self.max
    }

    /// The content, or its place, changed.
    pub fn set_max(&mut self, max: f32) {
        self.max = max.max(0.0);
        self.to = self.to.clamp(0.0, self.max);
        if self.at > self.max {
            // What was past the end is no more.
            self.at = self.max;
            self.velocity = 0.0;
        }
    }

    /// Glides `by` px further than where it was going.
    pub fn glide(&mut self, by: f32) {
        self.to = (self.to + by).clamp(0.0, self.max);
    }

    pub fn glide_to(&mut self, to: f32) {
        self.to = to.clamp(0.0, self.max);
    }

    /// Moves at once, as a finger does. How far it went.
    pub fn push(&mut self, by: f32) -> f32 {
        let from = self.at;
        self.at = (self.at + by).clamp(0.0, self.max);
        self.to = self.at;
        self.velocity = 0.0;
        self.at - from
    }

    /// Let go at `velocity` (px per second): it goes on, and slows down.
    pub fn throw(&mut self, velocity: f32) {
        self.velocity = velocity;
        // Where a critically damped spring would come to rest by itself.
        self.glide_to(self.at + velocity * 2.0 / SPEED);
    }

    /// `dt` later. Exact: frames may come late, or not at all.
    pub fn step(&mut self, dt: Duration) {
        if self.settled() {
            return;
        }
        let dt = dt.as_secs_f32().min(0.1);
        let x = self.at - self.to;
        let decay = (-SPEED * dt).exp();
        let c = self.velocity + SPEED * x;
        self.at = self.to + (x + c * dt) * decay;
        self.velocity = (self.velocity - SPEED * c * dt) * decay;
        let near = (self.at - self.to).abs() < REST && self.velocity.abs() < REST * SPEED;
        if near || !(0.0..=self.max).contains(&self.at) {
            // Arrived, or against an end.
            self.at = if near {
                self.to
            } else {
                self.at.clamp(0.0, self.max)
            };
            if near {
                self.velocity = 0.0;
            }
        }
    }

    pub fn settled(&self) -> bool {
        self.at == self.to && self.velocity == 0.0
    }

    /// Glides so that `from..to` (px of the content) is seen in a view of
    /// `view` px, `margin` px from its edges.
    pub fn reveal(&mut self, from: f32, to: f32, view: f32, margin: f32) {
        if from - margin < self.to {
            self.glide_to(from - margin);
        } else if to + margin > self.to + view {
            // Its start first, when it is wider than the view.
            self.glide_to((to + margin - view).min(from - margin));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_millis(7);

    fn scroll(max: f32) -> Scroll {
        let mut s = Scroll::default();
        s.set_max(max);
        s
    }

    #[test]
    fn it_glides_there_without_going_past() {
        let mut s = scroll(1000.0);
        s.glide(300.0);
        let mut last = 0.0;
        for _ in 0..120 {
            s.step(FRAME);
            assert!(s.at() >= last && s.at() <= 300.01, "{}", s.at());
            last = s.at();
        }
        assert!(s.settled());
        assert_eq!(s.at(), 300.0);
    }

    #[test]
    fn notches_add_up_and_stop_at_the_ends() {
        let mut s = scroll(500.0);
        for _ in 0..3 {
            s.glide(120.0);
            s.step(FRAME);
        }
        assert_eq!(s.target(), 360.0);
        s.glide(900.0);
        assert_eq!(s.target(), 500.0);
        s.glide(-9000.0);
        assert_eq!(s.target(), 0.0);
    }

    #[test]
    fn late_frames_end_at_the_same_place() {
        let (mut a, mut b) = (scroll(1000.0), scroll(1000.0));
        a.glide(400.0);
        b.glide(400.0);
        for _ in 0..8 {
            a.step(Duration::from_millis(5));
        }
        b.step(Duration::from_millis(40));
        assert!((a.at() - b.at()).abs() < 0.5, "{} {}", a.at(), b.at());
    }

    #[test]
    fn a_throw_goes_on_then_rests() {
        let mut s = scroll(5000.0);
        s.push(100.0);
        s.throw(1500.0);
        for _ in 0..200 {
            s.step(FRAME);
        }
        assert!(s.settled() && s.at() > 150.0, "{}", s.at());
        // Against the end: it stays in.
        s.throw(90_000.0);
        for _ in 0..200 {
            s.step(FRAME);
            assert!(s.at() <= 5000.0);
        }
        assert_eq!(s.at(), 5000.0);
    }

    #[test]
    fn a_shorter_content_brings_it_back() {
        let mut s = scroll(800.0);
        s.push(800.0);
        s.set_max(200.0);
        assert_eq!((s.at(), s.target()), (200.0, 200.0));
        s.set_max(0.0);
        assert!(s.settled() && s.at() == 0.0);
    }

    #[test]
    fn what_is_hidden_is_revealed() {
        let mut s = scroll(1000.0);
        s.reveal(100.0, 200.0, 500.0, 20.0);
        assert_eq!(s.target(), 0.0, "seen already");
        s.reveal(700.0, 800.0, 500.0, 20.0);
        assert_eq!(s.target(), 320.0);
        s.reveal(310.0, 400.0, 500.0, 20.0);
        assert_eq!(s.target(), 290.0);
    }
}
