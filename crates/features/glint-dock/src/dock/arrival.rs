// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! A new app comes into the bar: its room opens between the others, and its
//! icon grows out of the bar and fades in. The bar stays as quick as ever:
//! nothing waits for it, and a press or a hover works on the room already
//! there.

use super::*;
use glint_geometry::motion::{Curve, RISE};

/// The room opens in this long; the icon follows a beat behind.
const ARRIVAL: Duration = Duration::from_millis(340);
/// A spring-like growth for the icon.
const GROW: Curve = Curve(0.3, 1.25, 0.5, 1.0);
/// The icon starts at this part of its size.
const FROM: f32 = 0.45;

/// How far an arriving app is: 1 for all of them when it is there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Arrival {
    /// Of its room, 0..1.
    pub room: f32,
    /// Of its icon's size.
    pub grow: f32,
    /// Of its icon's opacity.
    pub fade: f32,
}

impl Arrival {
    pub(super) const HERE: Self = Self {
        room: 1.0,
        grow: 1.0,
        fade: 1.0,
    };

    /// `t` after the app came, 0..1 of the arrival.
    fn at(t: f32) -> Self {
        let room = RISE.ease(t / 0.8).clamp(0.0, 1.0);
        // The icon starts once its room is a third open.
        let lag = ((t - 0.25) / 0.75).clamp(0.0, 1.0);
        Self {
            room,
            grow: FROM + (1.0 - FROM) * GROW.ease(lag),
            fade: (lag * 1.8).clamp(0.0, 1.0),
        }
    }
}

impl Dock {
    /// Takes the bar's apps: those that were not there arrive.
    pub(super) fn set_apps(&mut self, apps: Vec<BarApp>) {
        // Not while the bar is away, or Windows asks for no animation.
        if self.animations && !self.hidden && self.slide.target() == 0.0 {
            let now = Instant::now();
            for a in &apps {
                if !self.apps.iter().any(|o| o.app.path == a.app.path) {
                    self.arrivals.insert(a.app.path.clone(), now);
                }
            }
        }
        self.apps = apps;
    }

    /// Once per frame: who is still arriving, and the room that is not open yet.
    pub(super) fn step_arrivals(&mut self, at: Instant) {
        if self.arrivals.is_empty() {
            self.deficit = 0.0;
            return;
        }
        let apps = &self.apps;
        self.arrivals.retain(|path, since| {
            at.saturating_duration_since(*since) < ARRIVAL
                && apps.iter().any(|a| &a.app.path == path)
        });
        self.deficit = self
            .arrivals
            .keys()
            .map(|path| self.m.app_slot * (1.0 - self.arrival(path, at).room))
            .sum();
    }

    /// Where the arrival of the app at `path` is, at `at`.
    pub(super) fn arrival(&self, path: &str, at: Instant) -> Arrival {
        match self.arrivals.get(path) {
            Some(since) => Arrival::at(
                at.saturating_duration_since(*since).as_secs_f32() / ARRIVAL.as_secs_f32(),
            ),
            None => Arrival::HERE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_starts_closed_and_ends_here() {
        let start = Arrival::at(0.0);
        assert_eq!(start.room, 0.0);
        assert_eq!(start.fade, 0.0);
        assert_eq!(start.grow, FROM);
        let end = Arrival::at(1.0);
        assert!((end.room - 1.0).abs() < 1e-3);
        assert!((end.grow - 1.0).abs() < 1e-3);
        assert_eq!(end.fade, 1.0);
    }

    #[test]
    fn the_room_never_overshoots_so_the_others_do_not_bounce() {
        for i in 0..=100 {
            let a = Arrival::at(i as f32 / 100.0);
            assert!((0.0..=1.0).contains(&a.room), "{i}: {}", a.room);
            assert!((0.0..=1.0).contains(&a.fade));
        }
    }

    #[test]
    fn the_room_opens_before_the_icon_shows() {
        let a = Arrival::at(0.2);
        assert!(a.room > 0.3);
        assert_eq!(a.fade, 0.0);
    }
}
