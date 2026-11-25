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
        if !self.hidden {
            return;
        }
        // The last frames of both windows were drawn with nothing on screen.
        self.hidden = false;
        self.show_glass(true);
        win::set_visible(self.ui, true);
        self.placed = None; // the target was cleared on hide
        self.place_glass(window);
        window.refresh();
    }

    pub(super) fn hide_windows(&mut self) {
        self.hidden = true;
        glass::set_target(None);
        win::set_visible(self.ui, false);
        self.show_glass(false);
    }

    pub(super) fn slide_to(&mut self, to: f32, cx: &mut Context<Self>) {
        if self.slide.target() == to {
            return;
        }
        let (time, curve) = if to > 0.0 {
            (SINK_TIME, SINK)
        } else {
            (RISE_TIME, RISE)
        };
        self.slide = self.slide.retarget(Instant::now(), to, time, curve);
        glass::set_slide(self.slide);
        cx.notify();
    }

    pub(super) fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = Instant::now();
        // Running apps (dots, apps not pinned): every 2 s, kept while editing.
        if !self.editing && now - self.apps_checked > Duration::from_secs(2) {
            self.apps_checked = now;
            let apps = bar::bar_apps(&self.settings.read(cx).v.app_order);
            if apps != self.apps {
                self.apps = apps;
                cx.notify();
            }
        }
        // Icons came: the bar, and the menus that show some.
        let icons = glint_apps::icons_version();
        if icons != self.icons {
            self.icons = icons;
            window.refresh();
        }
        glint_ui::drop_unseen_icons(window);
        if self.glass_failed.load(Ordering::SeqCst) && self.glass.is_some() {
            self.glass = None; // gives the dock window back, destroys the glass window
            cx.notify();
        }
        if take_launcher_hotkey() {
            self.open(MenuKind::Launcher, window, cx);
        }
        self.follow_work_area(cx);
        if !self.hidden {
            self.place_glass(window);
        }
        let Some(cursor) = win::cursor() else {
            return;
        };
        if self.magnify_stale(window, cx) {
            cx.notify();
        }
        let on_shapes = self.cursor_on_shapes(cursor, window);

        // Menus: a click elsewhere, or another app in front, closes them.
        if self.open_menu().is_some() {
            let front = win::foreground();
            if (win::mouse_button_down() && !on_shapes) || front != self.front {
                self.close_menus(cx);
            }
            self.last_over = now;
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

        if !self.peek || self.editing {
            return;
        }
        let pill = self.on_screen(self.pill(window), window);
        if self.slide.target() == 0.0 {
            // Up, or coming up.
            if on_shapes {
                self.last_over = now;
            } else if self.menus.is_empty() && now - self.last_over > LINGER {
                self.slide_to(AWAY, cx);
            }
            return;
        }
        // Away, or going away. The edge: the bottom pixels of the work area
        // (and the taskbar under it, if any), across the pill's width.
        let Some(pill) = pill else {
            return;
        };
        let bottom = win::monitor_at(cursor.x, cursor.y).map_or(pill.bottom, |m| m.work.bottom);
        let at_edge = cursor.y >= bottom - 2 && cursor.x >= pill.left && cursor.x < pill.right;
        if at_edge {
            self.show_windows(window);
            self.last_over = now;
            self.slide_to(0.0, cx);
            self.update_region(window, now);
        } else if !self.hidden && self.slide.done(now) && self.menus.is_empty() {
            self.hide_windows();
        }
    }
}
