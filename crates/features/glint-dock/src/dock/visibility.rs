// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! When the dock shows: sliding away and back, checked on a timer.

use super::*;

impl Dock {
    pub(super) fn show_glass(&self, on: bool) {
        if let Some(g) = &self.glass {
            g.show(on);
        }
    }

    pub(super) fn show_windows(&mut self, window: &mut Window) {
        self.set_mapped(true);
        if !self.hidden {
            return;
        }
        // The last frames of both windows were drawn with nothing on screen.
        self.hidden = false;
        self.placed = None; // the target was cleared on hide
        self.place_glass(window);
        window.refresh();
    }

    /// The dock is away: its region is empty, so nothing of it shows or takes
    /// clicks, and the glass rests. The windows stay, ready to show a frame
    /// at once.
    pub(super) fn hide_windows(&mut self) {
        self.hidden = true;
        glass::set_target(None);
    }

    /// Takes both windows off the screen, or back: only under a full screen
    /// app, which a window over it, even an empty one, could slow down.
    fn set_mapped(&mut self, on: bool) {
        if self.mapped == on {
            return;
        }
        self.mapped = on;
        self.show_glass(on);
        win::set_visible(self.ui, on);
    }

    pub(super) fn slide_to(&mut self, to: f32, cx: &mut Context<Self>) {
        if self.slide.target() == to {
            return;
        }
        let timing = self.settings.read(cx).v.timing;
        let ms = if to != 0.0 {
            timing.sink_ms
        } else {
            timing.rise_ms
        };
        // Windows' animation effects off: the bar goes and comes at once.
        let time = if self.animations {
            Duration::from_millis(u64::from(ms))
        } else {
            Duration::ZERO
        };
        self.slide = self.slide.spring_to(Instant::now(), to, time);
        glass::set_slide(self.slide);
        cx.notify();
    }

    pub(super) fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = Instant::now();
        // Running apps (dots, apps not pinned): every 2 s, kept while editing.
        if !self.editing && now - self.apps_checked > Duration::from_secs(2) {
            self.apps_checked = now;
            let pins = self.settings.read(cx).v.pins.clone().unwrap_or_default();
            let apps = bar::bar_apps(&pins);
            if apps != self.apps {
                self.set_apps(apps);
                cx.notify();
            }
        }
        // What the user asked Windows for (a contrast theme, no transparency,
        // no animation) follows at once.
        if now - self.access_checked > Duration::from_secs(1) {
            self.access_checked = now;
            let access = win::access::read();
            if glint_ui::access::set(access) {
                self.animations = access.animations;
                self.region.clear();
                cx.notify();
            }
        }
        self.redraw_for_data(window, cx);
        // Something dragged to an edge scrolls the bar.
        if self.edge_waits(window, cx) {
            cx.notify();
        }
        if !win::mouse_button_down() {
            self.release_widget(cx);
        }
        // A press the bar never heard the end of.
        if self.pan.is_some() && !win::mouse_button_down() {
            self.pan = None;
        }
        // A clock's minute, something that moves.
        if !self.hidden && self.again.is_some_and(|at| at <= now) {
            self.again = None;
            cx.notify();
        }
        if self.glass_failed.load(Ordering::SeqCst) && self.glass.is_some() {
            self.glass = None; // gives the dock window back, destroys the glass window
            cx.notify();
        }
        if take_launcher_hotkey() {
            self.open(MenuKind::Launcher, window, cx);
        }
        if take_focus_hotkey() {
            self.focus_bar(window, cx);
        }
        self.change_screen(window, cx);
        self.follow_work_area(window, cx);
        if !self.hidden {
            self.place_glass(window);
        }
        self.reserve(window, cx);
        self.publish_genie_targets(window);
        self.take_landings(now, cx);
        let Some(cursor) = win::cursor() else {
            return;
        };
        if self.magnify_stale(window, cx) {
            cx.notify();
        }
        let on_shapes = self.cursor_on_shapes(cursor, window);
        // A bubble over a chart or a title goes with the pointer.
        if (!on_shapes || self.editing) && glint_ui::bubble::clear() {
            cx.notify();
        }
        self.preview_windows(now, on_shapes, window, cx);

        // Menus: a click elsewhere, or another app in front, closes them.
        if self.open_menu().is_some() {
            let front = win::foreground();
            let ours = front == self.ui.0 as isize;
            self.menu_fronted |= ours;
            // Once the keyboard came, when it leaves; before, when another
            // window comes to the front (those that were about to may).
            let away = if self.menu_fronted {
                !ours
            } else {
                front != self.front && now - self.menu_opened > SETTLING
            };
            // A drag from the gallery goes out of it.
            let outside = win::mouse_button_down() && !on_shapes && !cx.has_active_drag();
            if (outside || away) && !self.holds_menu() {
                log::debug!("dock: menu closed (outside {outside}, away {away})");
                self.close_menus(cx);
            }
            self.last_over = now;
        }
        // The keyboard went elsewhere.
        if self.at_key.is_some() && self.has_keyboard && win::foreground() != self.ui.0 as isize {
            self.keyboard_lost += 1;
            // It takes a moment to come.
            if self.keyboard_lost > 10 {
                self.has_keyboard = false;
                self.at_key = None;
                cx.notify();
            }
        } else {
            self.keyboard_lost = 0;
        }
        // A release that never reached the window.
        if self.drag.is_some() && !win::mouse_button_down() {
            self.drop_item(cx);
        }
        if self.editing
            && self.drag.is_none()
            && win::mouse_button_down()
            && !on_shapes
            && self.open_menu().is_none()
        {
            self.set_editing(false, cx);
        }
        self.update_region(window, now);
        // Nothing moving nor under the pointer for a while: the memory goes back.
        if on_shapes
            || !self.menus.is_empty()
            || !self.slide.done(now)
            || self.drag.is_some()
            || !self.launching.is_empty()
            || self.magnifier.moving(now)
        {
            win::memory::busy();
        }
        win::memory::trim_when_idle();

        if !self.peek || self.editing || self.moving.is_some() || cx.has_active_drag() {
            return;
        }
        self.dodge(now, cursor, on_shapes, window, cx);
    }

    /// Draws again when what the views show changed, and drops what left the
    /// screen.
    fn redraw_for_data(&mut self, window: &mut Window, cx: &mut App) {
        let icons = glint_apps::icons_version();
        let data = glint_core::feed::version();
        if (icons, data) != (self.icons, self.data) {
            (self.icons, self.data) = (icons, data);
            // Away, nothing is shown: the services rest.
            if !self.hidden {
                window.refresh();
            }
        }
        glint_ui::drop_unseen_icons(window, cx);
        glint_ui::drop_unseen_photos(window, cx);
    }

    /// Slides away while the window in front covers the dock, and comes back
    /// when it does not, or when the cursor pushes the screen's edge.
    fn dodge(
        &mut self,
        now: Instant,
        cursor: POINT,
        on_shapes: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(dock) = self.on_screen(self.pill(window), window) else {
            return;
        };
        let Some(monitor) =
            win::monitor_at((dock.left + dock.right) / 2, (dock.top + dock.bottom) / 2)
        else {
            return;
        };
        let full_screen = win::cover::full_screen(monitor.rect);
        // With its space reserved, only a full screen app covers the dock.
        let covered = full_screen || (!self.reserved && win::cover::covered(dock));
        if covered != self.covered {
            self.covered = covered;
            self.covered_since = now;
        }
        // A window dragged across the dock's edge must not make it flicker.
        if now - self.covered_since < SETTLE {
            return;
        }
        if self.slide.target() == 0.0 {
            if on_shapes || self.at_key.is_some() || !self.menus.is_empty() {
                self.last_over = now;
            } else if covered {
                let near = !full_screen && self.near(cursor, dock, monitor.rect);
                if near {
                    self.last_over = now;
                }
                let linger = if full_screen {
                    Duration::ZERO
                } else {
                    let delay = self.settings.read(cx).v.timing.hide_delay_ms;
                    Duration::from_millis(u64::from(delay))
                };
                if !near && now - self.last_over >= linger {
                    self.slide_to(self.away(), cx);
                }
            }
            return;
        }
        if self.hidden {
            self.set_mapped(!full_screen);
        }
        // Away, or going away.
        let pushed = !full_screen && self.at_edge(cursor, dock, &monitor);
        if !covered || pushed {
            self.show_windows(window);
            self.last_over = now;
            self.slide_to(0.0, cx);
            self.update_region(window, now);
        } else if !self.hidden && self.slide.done(now) && self.menus.is_empty() {
            self.hide_windows();
        }
    }

    /// On the dock, or close to it, up to the screen's edge it sits on.
    fn near(&self, p: POINT, dock: RECT, monitor: RECT) -> bool {
        let in_span = p.x >= dock.left - NEAR && p.x < dock.right + NEAR;
        let close = if self.top {
            p.y >= monitor.top && p.y < dock.bottom + NEAR
        } else {
            p.y >= dock.top - NEAR && p.y < monitor.bottom
        };
        in_span && close
    }

    /// The cursor pushes the screen's edge by the dock (or the taskbar's, when
    /// it shows).
    fn at_edge(&self, p: POINT, dock: RECT, monitor: &win::Monitor) -> bool {
        let pushing = if self.top {
            p.y <= monitor.work.top + 2
        } else {
            p.y >= monitor.work.bottom - 2
        };
        pushing
            && p.x >= dock.left.max(monitor.rect.left)
            && p.x < dock.right.min(monitor.rect.right)
            && p.y >= monitor.rect.top
            && p.y < monitor.rect.bottom
    }

    /// Reserves the dock's strip of the screen, or gives it back.
    fn reserve(&mut self, window: &Window, cx: &App) {
        let on = self.settings.read(cx).v.reserve_space;
        if on != self.reserved {
            self.reserved = on;
            self.work = None;
            if !on {
                shell::reserve(None);
            }
        }
        if !on || self.moving.is_some() || self.hidden {
            return;
        }
        let strip = self.on_screen(self.pill(window), window).and_then(|dock| {
            let m = win::monitor_at((dock.left + dock.right) / 2, (dock.top + dock.bottom) / 2)?;
            let edge = if self.top { Edge::Top } else { Edge::Bottom };
            // Under the top bar, whose strip is its own. Its height, not
            // the work area's, which this very strip changes.
            let mut screen = m.rect;
            if self.top && self.menu_bar.is_some() {
                screen.top += (glint_menubar::HEIGHT * window.scale_factor()).round() as i32;
            }
            Some(shell::strip(edge, screen, dock))
        });
        if let Some(strip) = strip {
            shell::reserve(Some(strip));
        }
    }

    /// "Follow the active screen": pushing the edge of another screen for a
    /// moment calls the dock there; it sinks here and rises there.
    fn change_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = Instant::now();
        if let Some(to) = self.moving {
            let Some(there) = win::monitor_by_handle(to) else {
                self.moving = None;
                self.slide_to(0.0, cx);
                return;
            };
            if self.home != to {
                if self.slide.done(now) {
                    self.home = to;
                    self.work = None;
                    self.placed = None;
                }
                return;
            }
            // There once the window is.
            let there = win::client_rect(self.ui).is_some_and(|c| {
                let x = (c.left + c.right) / 2;
                x >= there.rect.left && x < there.rect.right
            });
            if !there {
                return;
            }
            match self.landed {
                // The dock is drawn at this screen's scale, still out of
                // sight, before it rises: its first frame there is the slow one.
                None => {
                    self.landed = Some(now);
                    self.show_windows(window);
                    self.place_glass(window);
                    window.refresh();
                }
                Some(since) if self.drawn > since || now - since >= DRAWN_LIMIT => {
                    self.landed = None;
                    self.moving = None;
                    self.last_over = now;
                    self.slide_to(0.0, cx);
                    self.update_region(window, now);
                }
                Some(_) => {}
            }
            return;
        }
        let follows = self.settings.read(cx).v.follow_screen
            && !self.editing
            && self.menus.is_empty()
            && !cx.has_active_drag();
        let here = win::client_rect(self.ui)
            .and_then(|c| win::monitor_at((c.left + c.right) / 2, (c.top + c.bottom) / 2));
        let pushed = win::cursor().zip(here).and_then(|(p, here)| {
            let m = win::monitor_at(p.x, p.y)?;
            let edge = if self.top {
                p.y <= m.rect.top + 2
            } else {
                p.y >= m.rect.bottom - 3
            };
            (m.handle != here.handle && edge).then_some(m.handle)
        });
        match pushed.filter(|_| follows) {
            None => self.summon = None,
            Some(to) => {
                let since = match self.summon {
                    Some((m, since)) if m == to => since,
                    _ => now,
                };
                self.summon = Some((to, since));
                if now - since >= SUMMON {
                    self.summon = None;
                    self.moving = Some(to);
                    self.landed = None;
                    self.slide_to(self.away(), cx);
                }
            }
        }
    }

    /// When to look again: at the screen's pace while the dock changes
    /// screen, or with the cursor near the edge that calls it.
    pub(super) fn next_poll(&self) -> Duration {
        let near_edge = || {
            win::cursor().is_some_and(|p| {
                win::monitor_at(p.x, p.y).is_some_and(|m| {
                    if self.top {
                        p.y < m.rect.top + NEAR_EDGE
                    } else {
                        p.y >= m.rect.bottom - NEAR_EDGE
                    }
                })
            })
        };
        if self.moving.is_some() || ((self.hidden || self.summon.is_some()) && near_edge()) {
            POLL_NEAR
        } else {
            POLL
        }
    }

    /// Resting on a running app opens its windows' previews; they close once
    /// the cursor left both.
    fn preview_windows(
        &mut self,
        now: Instant,
        on_shapes: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let app = match self.hovered {
            Some(Hover::Item(Item::App(i))) => Some(i),
            _ => None,
        };
        if self.hover_app != app {
            self.hover_app = app;
            self.hover_since = app.map(|_| now);
        }
        let open = self.open_menu();
        if open == Some(MenuKind::Preview) {
            if on_shapes {
                self.preview_left = now;
            } else if now - self.preview_left > PREVIEW_GRACE {
                self.close_menus(cx);
                return;
            }
        } else if open.is_some() {
            return;
        }
        if self.editing || self.drag.is_some() || cx.has_active_drag() {
            return;
        }
        let dwell = if open.is_some() {
            Duration::from_millis(120)
        } else {
            PREVIEW_DWELL
        };
        let (Some(i), Some(since)) = (app, self.hover_since) else {
            return;
        };
        if now - since < dwell {
            return;
        }
        self.hover_since = None;
        let Some(a) = self.apps.get(i).filter(|a| a.folder.is_none()) else {
            return;
        };
        let windows = if a.app.running {
            glint_apps::windows_of(&a.app)
        } else {
            Vec::new()
        };
        if windows.is_empty() {
            if open == Some(MenuKind::Preview) {
                self.close_menus(cx);
            }
            return;
        }
        self.previewed_app = (a.app.path.clone(), a.app.name.clone());
        let room = self.area(window).0 - 2.0 * crate::menus::POPOVER_EDGE;
        self.previewed_height = crate::preview::thumb_height(&windows, room);
        self.previewed = windows;
        self.preview_left = now;
        let anchor = self.anchor(Item::App(i));
        self.toggle_menu(MenuKind::Preview, anchor, window, cx);
    }
}
