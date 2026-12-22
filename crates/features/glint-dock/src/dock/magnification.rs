// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Magnification: the apps' icons grow as the cursor passes over them;
//! widgets keep their size and move aside. The sizes follow the cursor at
//! once; only the effect's coming and going are on a spring. The curve and
//! the spring are glint-geometry's; here is what they apply to.

use glint_geometry::magnify::{self, Spring};

use super::*;

pub(super) struct Magnifier {
    /// How much of the effect is on, and where it goes.
    amount: Spring,
    target: f32,
    /// Where the bell is centred (base px): where the cursor was last, kept
    /// while the icons shrink back.
    x: f32,
    /// Each app's scale, at the last frame.
    scales: Vec<f32>,
    /// An app's slot at rest.
    slot: f32,
    /// When the effect was last moved.
    last: Option<Instant>,
    /// The largest scale, as far as the screen has room (kept while shrinking back).
    max: f32,
    /// The cursor while over the dock (window px), as last seen.
    pointer: Option<(f32, f32)>,
    /// When the bell last moved along the bar.
    moved: Option<Instant>,
}

impl Default for Magnifier {
    fn default() -> Self {
        Self {
            amount: Spring::still(0.0),
            target: 0.0,
            x: f32::INFINITY,
            scales: Vec::new(),
            slot: 0.0,
            last: None,
            max: 1.0,
            pointer: None,
            moved: None,
        }
    }
}

impl Magnifier {
    /// An app's scale now.
    pub(super) fn scale(&self, app: usize) -> f32 {
        self.scales.get(app).copied().unwrap_or(1.0)
    }

    pub(super) fn settled(&self) -> bool {
        self.amount.settled(self.target)
    }

    /// The icons are changing size: coming, going, or following the cursor.
    pub(super) fn moving(&self, at: Instant) -> bool {
        !self.settled()
            || self
                .moved
                .is_some_and(|t| at.saturating_duration_since(t) < STILL)
    }

    /// Icons are, or may become, larger: the windows keep room for them.
    pub(super) fn zone(&self) -> bool {
        self.pointer.is_some() || !self.amount.settled(0.0)
    }

    /// How much wider the bar is now. Not rounded: whole px would make its
    /// edges, and every icon, step as the cursor moves.
    pub(super) fn widening(&self) -> f32 {
        self.scales.iter().map(|s| self.slot * (s - 1.0)).sum()
    }
}

/// The cursor still for this long: the icons are at rest.
const STILL: Duration = Duration::from_millis(100);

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
        let Some(mut from) = self.apps_x(window).filter(|_| out > 0.0) else {
            return false;
        };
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

    /// The mouse moved.
    pub(super) fn follow_pointer(&mut self, window: &Window, cx: &mut Context<Self>) {
        // The effect is on the cursor itself: any move over it is a new frame.
        if self.magnify_stale(window, cx) {
            glint_ui::frames::next_frame_of(window, cx.entity_id());
        }
    }

    /// The cursor's x in the row at rest, from the bar's content's start.
    fn in_row(&self, x: f32, window: &Window) -> f32 {
        let rest = self.spread(window, 0.0);
        let origin = rest.left + rest.before;
        let (align, _) = self.arrange;
        let Some(apps) = self.apps_left().filter(|_| align != Align::Middle) else {
            // Grown about their middle: both ends move as much.
            return x - origin;
        };
        // Grown to one side: from the end that stays.
        let (n, slot, max) = (self.apps.len(), self.m.app_slot, self.magnifier.max);
        let (start, width) = (origin + apps, n as f32 * slot);
        if align == Align::Start {
            apps + magnify::unstretch(x - start, n, max, slot)
        } else {
            apps + width - magnify::unstretch(start + width - x, n, max, slot)
        }
    }

    /// Gives the icons their scales at `at`.
    pub(super) fn magnify(&mut self, at: Instant, window: &Window, cx: &App) {
        let pointer = self.magnify_pointer(window, cx);
        let max = self.magnify_max(window, cx);
        if max > 1.0 {
            self.magnifier.max = max;
        }
        let x = pointer.map(|(x, _)| self.in_row(x, window));
        let left = self.apps_left();
        let apps = self.apps.len();
        let slot = self.m.app_slot;
        let m = &mut self.magnifier;
        m.pointer = pointer;
        m.target = if x.is_some() { 1.0 } else { 0.0 };
        if x.is_some_and(|x| x != m.x) {
            m.moved = Some(at);
        }
        m.x = x.unwrap_or(m.x);
        m.slot = slot;
        // At rest, the time since the last frame is not part of the motion.
        let dt = m
            .last
            .map_or(Duration::ZERO, |last| at.saturating_duration_since(last));
        m.amount.step(m.target, dt);
        m.last = (!m.settled()).then_some(at);
        let peak = 1.0 + (m.max - 1.0) * m.amount.value();
        m.scales = (0..apps)
            .map(|i| {
                left.map_or(1.0, |left| {
                    let center = left + slot * (i as f32 + 0.5);
                    magnify::scale(m.x - center, peak, slot)
                })
            })
            .collect();
    }

    /// The part of the window the bar and its icons can reach while it
    /// magnifies: (left, right, how far out of the bar), window px.
    pub(super) fn magnify_zone(&self, window: &Window) -> Option<(f32, f32, f32)> {
        if !self.magnifier.zone() {
            return None;
        }
        let max = self.magnifier.max;
        let pill = self.pill(window);
        // A bar of the full width is whole whatever its content does: cut to
        // its content, its ends would be missing.
        let half = if self.m.full {
            pill.w / 2.0
        } else {
            (self.base_width() + magnify::extra(max, self.m.app_slot)) / 2.0 + 1.0
        };
        let center = pill.x + pill.w / 2.0;
        // Whole px: the same zone on every frame.
        Some((
            (center - half).floor(),
            (center + half).ceil(),
            lift(max, &self.m).ceil(),
        ))
    }
}
