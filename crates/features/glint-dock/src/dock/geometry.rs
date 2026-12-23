// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Where things are: the pill, the glass, the window regions.

use glint_geometry::spread;

use super::*;

impl Dock {
    pub(super) fn area(window: &Window) -> (f32, f32) {
        let s = window.viewport_size();
        (f32::from(s.width), f32::from(s.height))
    }

    /// The bar's width without magnification: its slots, gaps and padding.
    pub(super) fn base_width(&self) -> f32 {
        let slots: f32 = self.layout.iter().map(|s| self.slot_width(*s)).sum();
        let mut n = self.layout.len();
        let mut w = slots;
        if self.editing {
            w += ADD_SLOT * self.m.k;
            n += 1;
        }
        2.0 * self.m.pad + w + n.saturating_sub(1) as f32 * self.m.gap
    }

    pub(super) fn slot_width(&self, s: Slot) -> f32 {
        match s {
            // The grip of the edit mode adds 14 px.
            Slot::Apps => {
                // The room of an app that is arriving opens as it comes.
                (self.apps.len() as f32 * self.m.app_slot - self.deficit).max(0.0)
                    + if self.editing {
                        APPS_GRIP * self.m.k
                    } else {
                        0.0
                    }
            }
            Slot::Separator => bar::separator_width(self.m.k),
            Slot::Widget(w) => w.width() * self.m.k,
        }
    }

    /// The pill (as wide as it is now, not sliding), logical px of the window.
    pub(super) fn pill(&self, window: &Window) -> Shape {
        let (w, h) = Self::area(window);
        let bar_w = if self.m.full {
            w
        } else {
            (self.base_width() + self.magnifier.widening()).min(w - 16.0)
        };
        let y = if self.top {
            self.m.margin
        } else {
            h - self.m.margin - self.m.height
        };
        Shape {
            x: self.snapped((w - bar_w) / 2.0),
            y,
            w: bar_w,
            h: self.m.height,
            r: self.m.radius,
            opacity: 1.0,
        }
    }

    /// Where the bar's content starts, window px (the pill's, but at full width).
    pub(super) fn content_left(&self, window: &Window) -> f32 {
        if self.overflow(window) > 0.0 {
            return self.pill(window).x - self.scrolled(window);
        }
        self.spread(window, self.magnifier.widening()).left
    }

    /// Where the room the content leaves goes, the apps `grown` wider. A bar
    /// that fits its content has it on both sides.
    pub(super) fn spread(&self, window: &Window, grown: f32) -> Spread {
        let (w, _) = Self::area(window);
        let apps = self.layout.iter().position(|s| *s == Slot::Apps).map(|at| {
            let before: f32 = self.layout[..at]
                .iter()
                .map(|s| self.slot_width(*s) + self.m.gap)
                .sum();
            (self.m.pad + before, self.slot_width(Slot::Apps))
        });
        let (align, split) = self.arrange;
        let s = spread::spread(w, self.base_width(), grown, apps, align, split);
        Spread {
            left: self.snapped(s.left),
            before: self.snapped(s.before),
            after: self.snapped(s.after),
        }
    }

    /// The room put before slot `at` (the count of slots: the "+").
    pub(super) fn lead(&self, spread: &Spread, at: usize) -> f32 {
        let apps = self.layout.iter().position(|s| *s == Slot::Apps);
        match apps {
            Some(apps) if at == apps => spread.before,
            Some(apps) if at == apps + 1 => spread.after,
            _ => 0.0,
        }
    }

    /// Where the apps start, window px.
    pub(super) fn apps_x(&self, window: &Window) -> Option<f32> {
        let spread = self.spread(window, self.magnifier.widening());
        Some(self.content_left(window) + spread.before + self.apps_left()?)
    }

    /// On a whole px at rest, for sharpness; not while the icons are
    /// magnified, or they would step.
    fn snapped(&self, x: f32) -> f32 {
        if self.magnifier.zone() { x } else { x.round() }
    }

    /// Offset that takes the pill (and its shadow) out of the window.
    pub(super) fn away(&self) -> f32 {
        let by = self.m.height + self.m.margin + 12.0;
        if self.top { -by } else { by }
    }

    /// A shape in screen px (for the cursor), from the window's client origin.
    pub(super) fn on_screen(&self, s: Shape, window: &Window) -> Option<RECT> {
        let c = self.placed?;
        let k = window.scale_factor();
        Some(RECT {
            left: c.left + (s.x * k).round() as i32,
            top: c.top + (s.y * k).round() as i32,
            right: c.left + ((s.x + s.w) * k).round() as i32,
            bottom: c.top + ((s.y + s.h) * k).round() as i32,
        })
    }

    /// The cursor is on the pill, an icon risen above it, or an open menu.
    pub(super) fn cursor_on_shapes(&self, cursor: POINT, window: &Window) -> bool {
        let on_bar = self.slide.target() == 0.0
            && self.placed.is_some_and(|c| {
                let k = window.scale_factor();
                let at = (
                    (cursor.x - c.left) as f32 / k,
                    (cursor.y - c.top) as f32 / k,
                );
                self.on_bar(at, window)
            });
        if on_bar || (self.mascot.is_some() && glint_mascot::engaged()) {
            return true;
        }
        self.menus
            .iter()
            .filter(|m| !m.closing())
            .filter_map(|m| self.on_screen(m.shape, window))
            .any(|r| win::contains(r, cursor))
    }

    /// Keeps the dock on the whole work area: it grows when the taskbar is
    /// hidden, shrinks when it is back.
    pub(super) fn follow_work_area(&mut self, cx: &mut Context<Self>) {
        let (Some(now), Some(whole)) = (win::client_rect(self.ui), win::window_rect(self.ui))
        else {
            return;
        };
        let middle = ((now.left + now.right) / 2, (now.top + now.bottom) / 2);
        // The screen the dock moved to, or the one it is on.
        let monitor =
            win::monitor_by_handle(self.home).or_else(|| win::monitor_at(middle.0, middle.1));
        let Some(monitor) = monitor else {
            return;
        };
        let mut work = monitor.work;
        // The space reserved is the dock's own.
        if self.reserved {
            if self.top {
                work.top = monitor.rect.top;
            } else {
                work.bottom = monitor.rect.bottom;
            }
        }
        if now == work || work.right <= work.left || work.bottom <= work.top {
            return;
        }
        // Windows is asked once per work area: it may place the window otherwise.
        if self.work == Some(work) {
            return;
        }
        self.work = Some(work);
        // Their places were those of the previous area.
        self.close_menus_of_old_bar(cx);
        // The client area on the work area: the frame goes around it.
        let to = RECT {
            left: work.left - (now.left - whole.left),
            top: work.top - (now.top - whole.top),
            right: work.right + (whole.right - now.right),
            bottom: work.bottom + (whole.bottom - now.bottom),
        };
        // From another thread: moved from here, GPUI would hear of its new
        // size in the middle of this update, and drop it.
        let ui = self.ui.0 as isize;
        cx.background_executor()
            .spawn(async move { win::move_to(win::hwnd(ui), to) })
            .detach();
        cx.notify();
    }

    /// The glass window on the dock's client area, and the glass target.
    /// Checked on every tick: a no-op unless the dock window moved.
    pub(super) fn place_glass(&mut self, window: &Window) {
        let Some(client) = win::client_rect(self.ui) else {
            return;
        };
        if self.placed == Some(client) {
            return;
        }
        self.placed = Some(client);
        self.region.clear(); // re-applied with the new place
        if let Some(g) = &self.glass {
            g.place(client);
        }
        let monitor = win::monitor_at(
            (client.left + client.right) / 2,
            (client.top + client.bottom) / 2,
        );
        glass::set_target(monitor.map(|m| glass::Target {
            client,
            monitor: m.rect,
            scale: window.scale_factor() as f64,
        }));
    }

    /// Room over the bar for the icons that bounce.
    fn bounce_room(&self) -> f32 {
        let bouncing = !self.launching.is_empty()
            || (self.animations
                && self
                    .apps
                    .iter()
                    .any(|a| glint_apps::wants_attention(&a.app).is_some()));
        if bouncing {
            bar::JUMP_HEIGHT + 4.0
        } else {
            0.0
        }
    }

    /// Both windows take clicks (and show) only on the pill and the menus,
    /// with room for shadows. While the pill slides, its part reaches to the
    /// screen's edge, which it goes through; at rest, what is between them
    /// stays the windows' underneath.
    pub(super) fn update_region(&mut self, window: &Window, now: Instant) {
        let k = window.scale_factor();
        let px = |v: f32| (v * k).round() as i32;
        let mut parts: Vec<(RECT, i32)> = Vec::new();
        // Kept while changing screen: Windows does not paint a window clipped
        // to nothing, and the dock is drawn there before it rises.
        let away = self.slide.target() != 0.0 && self.slide.done(now) && self.moving.is_none();
        if !away {
            let p = self.pill(window);
            let (_, h) = Self::area(window);
            let m = PILL_SHADOW.reach().max(REGION_MARGIN);
            // While magnifying, all that the icons can reach: the region does
            // not follow each frame.
            let (left, right, lift, r) = match self.magnify_zone(window) {
                Some((left, right, lift)) => (left, right, lift, 0.0),
                // An arrival widens the pill: the region has its final width.
                None => (
                    p.x - self.deficit / 2.0,
                    p.x + p.w + self.deficit / 2.0,
                    self.bounce_room(),
                    p.r + m,
                ),
            };
            // Nothing of a panel may show through the bar's margin meanwhile.
            let m_menu = if self.menus.iter().any(|x| x.unfolds() && !x.grow.done(now)) {
                0.0
            } else {
                m
            };
            let resting = self.slide.target() == 0.0 && self.slide.done(now);
            let (top, bottom) = if self.top {
                let top = if resting { p.y - m } else { 0.0 };
                (top, p.y + p.h + lift + m_menu)
            } else {
                let bottom = if resting { p.y + p.h + m } else { h };
                (p.y - lift - m_menu, bottom)
            };
            parts.push((
                RECT {
                    left: px(left - m),
                    top: px(top),
                    right: px(right + m),
                    bottom: px(bottom),
                },
                px(r),
            ));
        }
        // The bubble of a chart or a title: drawn above the pointer and beside
        // it, so the window shows that too. In steps, or the region would be
        // made again for each pixel the pointer moves.
        if let Some(at) = glint_ui::bubble::at() {
            let step = |v: f32, by: f32| (v / by).floor() * by;
            let (x, y) = (step(f32::from(at.x), 40.0), step(f32::from(at.y), 20.0));
            parts.push((
                RECT {
                    left: px(x - 320.0),
                    top: px(y - 150.0),
                    right: px(x + 380.0),
                    bottom: px(y + 40.0),
                },
                px(16.0),
            ));
        }
        for menu in &self.menus {
            // While it unfolds, cut to its background as it is (no shadow yet):
            // the content, already whole, never shows beyond it.
            let unfolding = menu.unfolds() && !menu.grow.done(clock::next_vblank());
            let (s, m, below) = if unfolding {
                (menu.grow.apply(menu.shape, now), 0.0, 0.0)
            } else {
                let m = menus::SHADOW.reach().max(REGION_MARGIN);
                (menu.shape, m, menu.grow.nudge.max(0.0))
            };
            parts.push((
                RECT {
                    left: px(s.x - m),
                    top: px(s.y
                        - m
                        - if unfolding {
                            0.0
                        } else {
                            (-menu.grow.nudge).max(0.0)
                        }),
                    right: px(s.x + s.w + m),
                    bottom: px(s.y + s.h + m + below),
                },
                px(s.r + m),
            ));
        }
        if parts == self.region {
            return;
        }
        self.region = parts.clone();
        // The dock window's region is in window coordinates: its client area
        // may start inside it.
        let (dx, dy) = match (win::window_rect(self.ui), self.placed) {
            (Some(w), Some(c)) => (c.left - w.left, c.top - w.top),
            _ => (0, 0),
        };
        let shifted: Vec<(RECT, i32)> = parts
            .iter()
            .map(|(r, rad)| {
                (
                    RECT {
                        left: r.left + dx,
                        top: r.top + dy,
                        right: r.right + dx,
                        bottom: r.bottom + dy,
                    },
                    *rad,
                )
            })
            .collect();
        win::set_region(self.ui, win::region(&shifted));
        if let Some(g) = &self.glass {
            g.set_region(win::region(&parts));
        }
    }
}
