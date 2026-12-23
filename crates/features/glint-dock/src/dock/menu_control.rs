// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Opening and closing menus, the edit mode.

use std::rc::Rc;

use crate::folder::{self, FolderView};
use crate::preview::{self, Previews};
use crate::widget_settings::{self, WidgetSettings};

use super::launch::Launch;
use super::sink::Sink;
use super::*;

impl Dock {
    /// Opens `kind` (or closes it if it is open): over the item that opens
    /// it (the tray, a widget), else over the dock's middle.
    pub fn open(&mut self, kind: MenuKind, window: &mut Window, cx: &mut Context<Self>) {
        let opens = |w: &Instance| match kind {
            MenuKind::Tray => w.widget.id == "tray",
            MenuKind::Panel(k) => w.widget.panel == Some(k),
            _ => false,
        };
        let from = self.layout.iter().find_map(|s| match s {
            Slot::Widget(w) if opens(w) => Some(*w),
            _ => None,
        });
        let anchor = match from {
            Some(w) => {
                self.reveal = Some(Item::Widget(w));
                self.anchor(Item::Widget(w))
            }
            None => self.area(window).0 / 2.0,
        };
        self.toggle_menu(kind, anchor, window, cx);
    }

    /// Opens the settings of a widget, over it (or closes them).
    pub(super) fn open_settings_of(
        &mut self,
        slot: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Those of a widget in a stack are the stack's.
        let slot = slot.split(':').next().unwrap_or(slot);
        let at = self.layout.iter().find_map(|s| match s {
            Slot::Widget(w) if w.key == slot => Some(*w),
            _ => None,
        });
        let Some(at) = at.filter(|w| !w.widget.fields.is_empty()) else {
            return;
        };
        if self.open_menu() == Some(MenuKind::Widget) && self.widget == slot {
            self.close_menus(cx);
            return;
        }
        self.widget = slot.to_string();
        let anchor = self.anchor(Item::Widget(at));
        self.toggle_menu(MenuKind::Widget, anchor, window, cx);
    }

    pub(super) fn ctx(&self, cx: &mut Context<Self>) -> Ctx {
        Ctx {
            host: Rc::new(Host(cx.entity().downgrade())),
            settings: self.settings.clone(),
            glass: self.glass.is_some(),
        }
    }

    /// What a menu shows (none for the right-click menu).
    fn view(&self, kind: MenuKind, cx: &mut Context<Self>) -> Option<gpui::AnyView> {
        let ctx = self.ctx(cx);
        Some(match kind {
            MenuKind::Context => return None,
            MenuKind::Launcher => glint_host::view(&ctx, cx, glint_launcher::Launcher::new).into(),
            MenuKind::Tray => glint_host::view(&ctx, cx, glint_panels::Tray::new).into(),
            MenuKind::Settings => {
                glint_host::view(&ctx, cx, glint_settings_panel::SettingsPanel::new).into()
            }
            MenuKind::Gallery => glint_host::view(&ctx, cx, glint_gallery::Gallery::new).into(),
            MenuKind::DropGallery => {
                glint_host::view(&ctx, cx, glint_gallery::Gallery::on_drop).into()
            }
            MenuKind::Welcome => glint_host::view(&ctx, cx, glint_panels::Welcome::new).into(),
            MenuKind::WhatsNew => glint_host::view(&ctx, cx, glint_panels::WhatsNew::new).into(),
            MenuKind::Panel(k) => glint_panels::panel(k, &ctx, cx),
            MenuKind::Folder => {
                let (id, editing, front) = (self.folder.clone(), self.editing, self.front);
                glint_host::view(&ctx, cx, move |ctx, cx| {
                    FolderView::new(ctx, id, editing, front, cx)
                })
                .into()
            }
            MenuKind::Widget => {
                let slot = self.widget.clone();
                glint_host::view(&ctx, cx, move |ctx, cx| WidgetSettings::new(ctx, &slot, cx))
                    .into()
            }
            MenuKind::Preview => {
                let (windows, height, ui, thumbs, app) = (
                    self.previewed.clone(),
                    self.previewed_height,
                    self.ui.0 as isize,
                    self.thumbs.clone(),
                    self.previewed_app.clone(),
                );
                glint_host::view(&ctx, cx, move |ctx, _| {
                    Previews::new(ctx, windows, height, ui, thumbs, app)
                })
                .into()
            }
        })
    }

    /// The size of what a menu shows, when it depends on it.
    fn content_size(&self, kind: MenuKind, cx: &App) -> (f32, f32) {
        match kind {
            MenuKind::Folder => self
                .settings
                .read(cx)
                .v
                .folder(&self.folder)
                .map_or((0.0, 0.0), folder::size),
            MenuKind::Preview => preview::size(&self.previewed, self.previewed_height),
            MenuKind::Widget => widget_settings::size(&self.widget, &self.settings.read(cx).v),
            MenuKind::Tray => {
                let icons = glint_desktop::tray::items().map_or(8, |i| i.len().max(1));
                let rows = icons.div_ceil(4).min(6) as f32;
                (232.0, 24.0 + rows * 48.0 + (rows - 1.0) * 8.0)
            }
            _ => (0.0, 0.0),
        }
    }

    /// What the right-click menu depends on.
    pub(crate) fn menu_state(&self) -> menus::State {
        menus::State {
            editing: self.editing,
            app: self.menu_app,
            pinned: self
                .menu_app
                .and_then(|i| self.apps.get(i))
                .is_some_and(|a| a.app.pinned),
            update: self.menu_update,
        }
    }

    pub(super) fn open_menu(&self) -> Option<MenuKind> {
        self.menus.iter().find(|m| !m.closing()).map(|m| m.kind)
    }

    /// Opens `kind` (closing the one open), or closes it if it is the one
    /// open. A popover still closing opens again from where it is; the
    /// right-click menu always opens anew, where the cursor is.
    pub(super) fn toggle_menu(
        &mut self,
        kind: MenuKind,
        anchor: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let now = Instant::now();
        // These always open anew, where they are asked.
        let anew = matches!(
            kind,
            MenuKind::Context | MenuKind::Preview | MenuKind::Folder | MenuKind::Widget
        );
        let again = !anew && self.open_menu() == Some(kind);
        if kind == MenuKind::Context {
            // What the menu offers is fixed while it is open.
            self.menu_update = glint_update::available().is_some();
        }
        for m in &mut self.menus {
            m.close(now);
        }
        self.thumbs.close();
        self.thumbs = Thumbs::default();
        if !again {
            self.show_windows(window);
            self.menu_opened = now;
            self.menu_fronted = false;
            if !self.has_keyboard {
                self.front = win::foreground();
            }
            match self.menus.iter_mut().find(|m| m.kind == kind && !anew) {
                Some(m) => m.reopen(now),
                None => {
                    let state = self.menu_state();
                    let size = menus::size(kind, &state, self.content_size(kind, cx));
                    let pill = self.pill(window);
                    let place = menus::Place {
                        // Of an item the bar may have scrolled out.
                        anchor: anchor.clamp(pill.x, pill.x + pill.w),
                        area: self.area(window),
                        pill,
                        top: self.top,
                    };
                    let mut menu = Menu::open(kind, size, place, now);
                    menu.view = self.view(kind, cx);
                    self.menus.push(menu);
                }
            }
            if kind.takes_keyboard() {
                self.take_keyboard(window, cx);
            }
        } else {
            self.give_keyboard_back(cx);
        }
        // A tall one needs the whole work area.
        self.follow_work_area(window, cx);
        self.update_region(window, now);
        cx.notify();
    }

    /// The launcher's panel follows what it lists; its top stays in place.
    pub(super) fn resize_launcher(&mut self, height: f32, window: &Window, cx: &mut Context<Self>) {
        let height = menus::launcher_height(height, self.area(window).1);
        let now = Instant::now();
        for m in &mut self.menus {
            if m.kind == MenuKind::Launcher && !m.closing() {
                m.resize(height, now);
            }
        }
        cx.notify();
    }

    /// The notes of the update just installed stay until "Continue": neither
    /// a click elsewhere nor another app in front takes them away.
    pub(super) fn holds_menu(&self) -> bool {
        self.open_menu() == Some(MenuKind::WhatsNew) && glint_update::pending_whats_new().is_some()
    }

    /// The settings stay over the bar (under it, at the top) as it changes:
    /// its size and place are set in them.
    pub(super) fn seat_settings(&mut self, window: &Window) {
        let pill = self.pill(window);
        let top = self.top;
        for m in &mut self.menus {
            if m.kind != MenuKind::Settings || m.closing() {
                continue;
            }
            let y = if top {
                pill.y + pill.h + menus::POPOVER_GAP
            } else {
                (pill.y - menus::POPOVER_GAP - m.shape.h).max(menus::POPOVER_EDGE)
            };
            m.shape.y = y;
            // It closes towards the bar, on whichever side that is now.
            (m.grow.origin.1, m.grow.nudge) = if top {
                (y, -menus::NUDGE)
            } else {
                (y + m.shape.h, menus::NUDGE)
            };
        }
    }

    /// Closes what was placed by the bar as it was; the settings, which change
    /// it, stay.
    pub(super) fn close_menus_of_old_bar(&mut self, cx: &mut Context<Self>) {
        if self.open_menu() != Some(MenuKind::Settings) {
            self.close_menus(cx);
        }
    }

    pub fn close_menus(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        if self.holds_menu() || self.menus.iter().all(Menu::closing) {
            return;
        }
        for m in &mut self.menus {
            m.close(now);
        }
        self.thumbs.close();
        self.give_keyboard_back(cx);
        cx.notify();
    }

    pub fn set_hover(&mut self, what: Hover, on: bool, cx: &mut Context<Self>) {
        let next = if on {
            Some(what)
        } else if self.hovered == Some(what) {
            None
        } else {
            self.hovered
        };
        if next != self.hovered {
            self.hovered = next;
            cx.notify();
        }
    }

    pub(super) fn anchor(&self, item: Item) -> f32 {
        self.anchors.borrow().get(&item).copied().unwrap_or(0.0)
    }

    /// Enters or leaves the edit mode.
    pub fn set_editing(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.editing != on {
            self.drop_item(cx);
            self.shifts.clear();
            self.editing = on;
            self.edit_start = Instant::now();
            self.animations = win::animations_enabled();
            self.close_menus(cx);
            cx.notify();
        }
    }

    /// The edit mode's "Insert Separator" (DockMenu.tsx): one more at the end.
    pub fn insert_separator(&mut self, cx: &mut Context<Self>) {
        self.shifts.clear();
        self.close_menus(cx);
        self.change(cx, |d| d.add_slot(glint_settings::SEPARATOR, None));
    }

    /// Keeps an app of the bar in the dock, or takes it (or a folder) out.
    pub fn keep(&mut self, index: usize, keep: bool, cx: &mut Context<Self>) {
        let Some(a) = self.apps.get(index) else {
            return;
        };
        let (app, id) = (bar::pinned(&a.app), a.app.path.clone());
        self.shifts.clear();
        self.change(cx, |d| {
            if keep {
                d.pin(app, None);
            } else {
                d.unpin(&id);
            }
        });
    }

    /// A click on an item of the bar (or Enter).
    pub(super) fn press_item(&mut self, item: Item, window: &mut Window, cx: &mut Context<Self>) {
        match item {
            Item::App(i) => {
                let Some(a) = self.apps.get(i).cloned() else {
                    return;
                };
                if a.folder.is_some() {
                    let same =
                        self.open_menu() == Some(MenuKind::Folder) && self.folder == a.app.path;
                    if same {
                        self.close_menus(cx);
                    } else {
                        self.folder = a.app.path.clone();
                        let anchor = self.anchor(item);
                        self.toggle_menu(MenuKind::Folder, anchor, window, cx);
                    }
                    return;
                }
                if self.editing {
                    return;
                }
                // It jumps while it starts.
                if !a.app.running && a.app.path != glint_apps::START && self.animations {
                    let launch = Launch::new(Instant::now());
                    self.launching.insert(a.app.path.clone(), launch);
                    cx.notify();
                }
                // The window in front before the dock had the keyboard.
                let front = if self.has_keyboard {
                    self.keyboard_from
                } else {
                    win::foreground()
                };
                glint_apps::activate(&a.app, Some(front));
                self.hover_since = None;
                // The app comes to the front: nothing to give the keyboard back to.
                self.has_keyboard = false;
                self.at_key = None;
                self.close_menus(cx);
            }
            Item::Widget(w) if self.editing => {
                // The next size, unless this press ended a drag.
                if self.dropped.elapsed() > Duration::from_millis(250) {
                    let (slot, size) = (w.key, w.next_size().id());
                    self.shifts.clear();
                    self.change(cx, |d| d.set_widget_size(slot, size));
                }
            }
            Item::Widget(w) => {
                if let Some(kind) = self.opened_by(w, cx) {
                    let anchor = self.anchor(item);
                    self.toggle_menu(kind, anchor, window, cx);
                }
            }
        }
    }

    /// Once per frame: the apps that are started jump no more.
    pub(super) fn step_launches(&mut self, at: Instant) {
        let apps = &self.apps;
        self.launching.retain(|path, launch| {
            let Some(a) = apps.iter().find(|a| &a.app.path == path) else {
                return false;
            };
            if a.app.running {
                launch.there(at);
            }
            !launch.over(at)
        });
    }

    /// The row of the right-click menu that blinks.
    pub(crate) fn blinking(&self) -> Option<(usize, Instant)> {
        self.chosen
    }

    pub(crate) fn set_blinking(&mut self, row: Option<usize>, cx: &mut Context<Self>) {
        self.chosen = row.map(|r| (r, Instant::now()));
        cx.notify();
    }

    /// What a click on a widget opens, if anything.
    fn opened_by(&self, w: Instance, cx: &App) -> Option<MenuKind> {
        let shown = match w.widget.id {
            // A stack opens the panel of the page it shows.
            "smart-stack" => {
                glint_widgets::stack_page(&w, &self.settings.read(cx).v).unwrap_or(w.widget)
            }
            _ => w.widget,
        };
        if shown.id == "tray" {
            Some(MenuKind::Tray)
        } else {
            shown.panel.map(MenuKind::Panel)
        }
    }

    /// The button went down on a widget: it sinks if the click opens
    /// something, and no button of the widget's own took the press.
    pub(super) fn press_widget(&mut self, w: Instance, cx: &mut Context<Self>) {
        let taken = glint_widgets::take_claimed_press();
        if !taken && self.animations && self.opened_by(w, cx).is_some() {
            self.sink = Some(Sink::press(w.key, Instant::now()));
            cx.notify();
        }
    }

    /// The press is over: the widget comes back up.
    pub(super) fn release_widget(&mut self, cx: &mut Context<Self>) {
        if let Some(sink) = self.sink.as_mut().filter(|s| s.held()) {
            sink.release();
            cx.notify();
        }
    }

    /// Dropped from the gallery on the bar, at `x`.
    pub(super) fn take_dragged(
        &mut self,
        what: &Dragged,
        x: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let spread = self.spread(window, 0.0);
        let mut at = self.content_left(window) + self.m.pad;
        let mut slot = 0;
        for (i, s) in self.layout.iter().enumerate() {
            at += self.lead(&spread, i);
            let w = self.slot_width(*s);
            if x < at + w / 2.0 {
                break;
            }
            at += w + self.m.gap;
            slot += 1;
        }
        let what = what.clone();
        match what {
            Dragged::Slot(id) => self.change(cx, |d| d.add_slot(&id, Some(slot))),
            Dragged::App(app) => {
                let place = self
                    .apps_x(window)
                    .map(|from| ((x - from) / self.m.app_slot).round())
                    .map(|i| i.max(0.0) as usize);
                self.change(cx, |d| d.pin(app, place));
            }
        }
    }
}
