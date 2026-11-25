// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Magnification: the apps' icons grow as the cursor passes over them;
//! widgets keep their size and move aside. The curve and the springs are
//! glint-geometry's; here is what they apply to.

use glint_geometry::magnify::{self, Spring};

use super::*;

#[derive(Default)]
pub(super) struct Magnifier {
    springs: Vec<Spring>,
    /// An app's slot at rest.
    slot: f32,
    /// Where the springs go.
    targets: Vec<f32>,
    /// When the springs were last moved.
    last: Option<Instant>,
    /// The largest scale, as far as the screen has room (kept while shrinking back).
    max: f32,
    /// The cursor while over the dock (window px), as last seen.
    pointer: Option<(f32, f32)>,
}

impl Magnifier {
    /// An app's scale now.
    pub(super) fn scale(&self, app: usize) -> f32 {
        self.springs.get(app).map_or(1.0, Spring::value)
    }

    pub(super) fn settled(&self) -> bool {
        self.springs
            .iter()
            .zip(&self.targets)
            .all(|(s, t)| s.settled(*t))
    }

    /// Icons are, or may become, larger: the windows keep room for them.
    pub(super) fn zone(&self) -> bool {
        self.pointer.is_some() || self.springs.iter().any(|s| !s.settled(1.0))
    }

    /// How much wider the bar is now. Even px, so that its centred edges stay
    /// on whole ones.
    pub(super) fn widening(&self) -> f32 {
        let slot = self.slot;
        let grown: f32 = self.springs.iter().map(|s| slot * (s.value() - 1.0)).sum();
        (grown / 2.0).round() * 2.0
    }
}

/// How far an icon rises above its place.
pub(super) fn lift(scale: f32, m: &Metrics) -> f32 {
    m.app_icon * (scale - 1.0)
}

impl Dock {
    /// The scale icons reach: the setting, as far as the screen has room.
    fn magnify_max(&self, window: &Window, cx: &App) -> f32 {
        let m = self.settings.read(cx).v.magnification;
        if !m.enabled
            || self.editing
            || self.hidden
            || self.slide.target() != 0.0
            || self.open_menu().is_some_and(|k| k != MenuKind::Preview)
        {
            return 1.0;
        }
        let room = Self::area(window).0 - 16.0 - self.base_width();
        let max = magnify::fit(
            m.size.clamp(magnify::MIN, magnify::MAX),
            room,
            self.m.app_slot,
        );
        if max < magnify::USEFUL { 1.0 } else { max }
    }

    /// The x where the apps start, from the bar's left edge (base layout).
    pub(super) fn apps_left(&self) -> Option<f32> {
        let at = self.layout.iter().position(|s| *s == Slot::Apps)?;
        let grip = if self.editing {
            APPS_GRIP * self.m.k
        } else {
            0.0
        };
        let before: f32 = self.layout[..at]
            .iter()
            .map(|s| self.slot_width(*s) + self.m.gap)
            .sum();
        Some(self.m.pad + before + grip)
    }

    /// The cursor, window px.
    pub(super) fn pointer(&self, window: &Window) -> Option<(f32, f32)> {
        // GLINT_DOCK_POINTER=<x>: a cursor there, over the bar (development,
        // screenshots).
        if let Some(x) = self.fake_pointer {
            return Some((x, self.pill(window).y + self.m.height / 2.0));
        }
        let (c, client) = (win::cursor()?, self.placed?);
        let k = window.scale_factor();
        Some((
            (c.x - client.left) as f32 / k,
            (c.y - client.top) as f32 / k,
        ))
    }

    /// A point is on the bar, or on an icon risen above it.
    pub(super) fn on_bar(&self, (x, y): (f32, f32), window: &Window) -> bool {
        let pill = self.pill(window);
        if x < pill.x || x >= pill.x + pill.w {
            return false;
        }
        if (pill.y..pill.y + pill.h).contains(&y) {
            return true;
        }
        // How far out of the bar, on the icons' side.
        let out = if self.top {
            y - (pill.y + pill.h)
        } else {
            pill.y - y
        };
        let Some(left) = self.apps_left().filter(|_| out > 0.0) else {
            return false;
        };
        let mut from = self.content_left(window) + left;
        (0..self.apps.len()).any(|i| {
            let scale = self.magnifier.scale(i);
            let to = from + self.m.app_slot * scale;
            let hit = x >= from && x < to && out <= lift(scale, &self.m) - self.m.pad;
            from = to;
            hit
        })
    }

    /// The cursor, if it is over the bar and the bar magnifies.
    fn magnify_pointer(&self, window: &Window, cx: &App) -> Option<(f32, f32)> {
        if self.magnify_max(window, cx) <= 1.0 {
            return None;
        }
        self.pointer(window).filter(|p| self.on_bar(*p, window))
    }

    /// The magnification must be looked at again (the cursor moved).
    pub(super) fn magnify_stale(&self, window: &Window, cx: &App) -> bool {
        self.magnify_pointer(window, cx) != self.magnifier.pointer
    }

    /// Moves the icons' scales to what they are at `at`.
    pub(super) fn magnify(&mut self, at: Instant, window: &Window, cx: &App) {
        let pointer = self.magnify_pointer(window, cx);
        let max = self.magnify_max(window, cx);
        if max > 1.0 {
            self.magnifier.max = max;
        }
        // The bar widens on both sides of its centre: the cursor, in base px.
        let x = pointer.map_or(f32::INFINITY, |(x, _)| {
            x - Self::area(window).0 / 2.0 + self.base_width() / 2.0
        });
        let left = self.apps_left();
        let targets: Vec<f32> = (0..self.apps.len())
            .map(|i| {
                left.map_or(1.0, |left| {
                    let center = left + self.m.app_slot * (i as f32 + 0.5);
                    magnify::scale(x - center, max, self.m.app_slot)
                })
            })
            .collect();
        let m = &mut self.magnifier;
        m.slot = self.m.app_slot;
        m.springs.resize(targets.len(), Spring::still(1.0));
        m.pointer = pointer;
        // At rest, the time since the last frame is not part of the motion.
        let dt = m
            .last
            .map_or(Duration::ZERO, |last| at.saturating_duration_since(last));
        for (spring, target) in m.springs.iter_mut().zip(&targets) {
            spring.step(*target, dt);
        }
        m.targets = targets;
        m.last = (!m.settled()).then_some(at);
    }

    /// The part of the window the bar and its icons can reach while it
    /// magnifies: (left, right, how far out of the bar), window px.
    pub(super) fn magnify_zone(&self, window: &Window) -> Option<(f32, f32, f32)> {
        if !self.magnifier.zone() {
            return None;
        }
        let max = self.magnifier.max;
        let half = (self.base_width() + magnify::extra(max, self.m.app_slot)) / 2.0 + 1.0;
        let pill = self.pill(window);
        let center = pill.x + pill.w / 2.0;
        // Whole px: the same zone on every frame.
        Some((
            (center - half).floor(),
            (center + half).ceil(),
            lift(max, &self.m).ceil(),
        ))
    }
}
