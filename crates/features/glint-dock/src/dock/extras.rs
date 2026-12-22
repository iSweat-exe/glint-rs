// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What goes with the dock: the bar at the top of the screen, and where the
//! genie sends minimized windows.

use glint_settings::Spacing;

use super::*;

/// The bar's metrics for the settings' size and spacing.
pub(super) fn metrics(s: &DockSettings) -> Metrics {
    let room = match s.spacing {
        Spacing::Compact => -1,
        Spacing::Normal => 0,
        Spacing::Large => 1,
    };
    Metrics::new(
        s.bar_size == BarSize::Small,
        s.bar_size == BarSize::Full,
        room,
    )
}

impl Dock {
    pub(super) fn apply_menu_bar(&mut self, on: bool, cx: &mut Context<Self>) {
        if !on {
            if let Some(bar) = self.menu_bar.take() {
                cx.defer(move |cx| bar.close(cx));
            }
            return;
        }
        if self.menu_bar.is_some() {
            return;
        }
        let settings = self.settings.clone();
        let dock = cx.entity().downgrade();
        // A window cannot open while the dock is being updated.
        cx.defer(move |cx| {
            let Some(me) = dock.upgrade() else {
                return;
            };
            if me.read(cx).menu_bar.is_some() || !settings.read(cx).v.menu_bar {
                return;
            }
            let ui = me.read(cx).ui.0 as isize;
            let menus = Box::new(move |kind: MenuKind, cx: &mut App| {
                open_in_dock(ui, kind, cx);
            });
            let bar = glint_menubar::open(settings, menus, cx);
            me.update(cx, |dock, _| dock.menu_bar = bar);
        });
    }

    pub(super) fn apply_mascot(&mut self, id: String, pixel: f32, cx: &mut Context<Self>) {
        let wanted = (id.clone(), pixel);
        if self.mascot.as_ref().is_some_and(|(out, _)| *out == wanted) {
            return;
        }
        if let Some((_, mascot)) = self.mascot.take() {
            cx.defer(move |cx| mascot.close(cx));
        }
        if id.is_empty() {
            return;
        }
        let dock = cx.entity().downgrade();
        // A window cannot open while the dock is being updated.
        cx.defer(move |cx| {
            let Some(me) = dock.upgrade() else {
                return;
            };
            let now = &me.read(cx).settings.read(cx).v;
            if me.read(cx).mascot.is_some()
                || (now.mascot.as_str(), now.mascot_size.pixel()) != (id.as_str(), pixel)
            {
                return;
            }
            let mascot = glint_mascot::open(&id, pixel, cx);
            me.update(cx, |dock, cx| {
                dock.mascot = mascot.map(|m| (wanted, m));
                cx.notify();
            });
        });
    }

    /// Where the mascot can walk: the bar's edge while the bar is at rest and
    /// nothing is open over it.
    pub(super) fn publish_perch(&self, window: &Window) {
        // As the frame being drawn: the slide's last one counts as at rest.
        let rest = self.slide.target() == 0.0 && self.slide.done(clock::next_vblank());
        let pill = self.pill(window);
        // Past the rounded corners.
        let inset = self.m.radius.min(pill.w / 4.0);
        let edge = (self.mascot.is_some() && rest && self.menus.is_empty())
            .then(|| {
                self.on_screen(
                    Shape {
                        x: pill.x + inset,
                        w: pill.w - 2.0 * inset,
                        ..pill
                    },
                    window,
                )
            })
            .flatten();
        // Only asked while the mascot is out: asking has them read.
        let out = edge.is_some();
        let limit = out
            && glint_online::ai_usage::usage().is_some_and(|u| {
                let claude = u.claude.as_ref().and_then(|c| c.limits.as_ref());
                claude.is_some_and(|l| l.five_hour.used >= 0.9)
                    || u.codex
                        .iter()
                        .flat_map(|c| &c.limits)
                        .any(|l| l.used >= 0.9)
            });
        let music = out
            && glint_media::playback::media()
                .is_some_and(|m| m.playing.as_ref().is_some_and(|p| p.playing));
        glint_mascot::set_perch(edge.map(|r| {
            glint_mascot::Perch {
                left: r.left,
                right: r.right,
                y: if self.top { r.bottom } else { r.top },
                under: self.top,
                limit,
                music,
                excited: self
                    .apps
                    .iter()
                    .any(|a| glint_apps::wants_attention(&a.app).is_some()),
            }
        }));
    }

    /// The icons' places on screen, for the genie.
    pub(super) fn publish_genie_targets(&self, window: &Window) {
        if self.settings_genie_off() || self.placed.is_none() {
            return;
        }
        let pill = self.pill(window);
        let anchors = self.anchors.borrow();
        let side = self.m.app_icon;
        let place = |center: f32| {
            self.on_screen(
                Shape {
                    x: center - side / 2.0,
                    y: pill.y + (pill.h - side) / 2.0,
                    w: side,
                    h: side,
                    r: 0.0,
                    opacity: 1.0,
                },
                window,
            )
        };
        let mut targets = glint_genie::Targets {
            top: self.top,
            under: if self.hidden { 0 } else { self.ui.0 as isize },
            fallback: place(pill.x + pill.w / 2.0).unwrap_or_default(),
            ..Default::default()
        };
        for (i, app) in self.apps.iter().enumerate() {
            let Some(rect) = anchors.get(&Item::App(i)).and_then(|x| place(*x)) else {
                continue;
            };
            for exe in &app.app.matches {
                targets.apps.insert(exe.clone(), rect);
            }
        }
        glint_genie::set_targets(targets);
    }

    /// Windows going into an icon or out of it: the icon moves with them.
    pub(super) fn take_landings(&mut self, now: Instant, cx: &mut Context<Self>) {
        let new = glint_genie::take_landings();
        self.landings.retain(|_, (at, _)| now < *at + bar::SWALLOW);
        if !new.is_empty() && self.animations {
            self.landings
                .extend(new.into_iter().map(|l| (l.app, (l.at, l.out))));
            cx.notify();
        }
    }

    /// How far down an app's icon is pushed by a window landing in it, or
    /// (negative) lifted by one leaving it.
    pub(super) fn swallow(&self, app: &BarApp, at: Instant) -> f32 {
        app.app
            .matches
            .iter()
            .filter_map(|exe| self.landings.get(exe))
            .map(|&(when, out)| {
                let dip = bar::swallow(when, at);
                if out { -dip } else { dip }
            })
            .find(|dip| *dip != 0.0)
            .unwrap_or(0.0)
    }

    fn settings_genie_off(&self) -> bool {
        self.applied
            .as_ref()
            .is_none_or(|s| s.genie.duration_ms().is_none())
    }
}

/// Opens one of the dock's menus from another window.
fn open_in_dock(ui: isize, kind: MenuKind, cx: &mut App) {
    let window = cx.windows().into_iter().find_map(|w| {
        let handle = w.downcast::<Dock>()?;
        let is_it = handle.read(cx).is_ok_and(|d| d.ui.0 as isize == ui);
        is_it.then_some(handle)
    });
    if let Some(window) = window {
        cx.defer(move |cx| {
            let _ = window.update(cx, |dock, window, cx| dock.open(kind, window, cx));
        });
    }
}
