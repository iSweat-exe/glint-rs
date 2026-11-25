// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Opening and closing menus, the edit mode.

use std::rc::Rc;

use super::*;

impl Dock {
    /// Opens `kind` (or closes it if it is open): over the item that opens
    /// it (the tray, the clock's panel), else above the dock's middle.
    pub fn open(&mut self, kind: MenuKind, window: &mut Window, cx: &mut Context<Self>) {
        let anchor = match kind {
            MenuKind::Tray => self.anchor(Item::Tray),
            MenuKind::Panel(PanelKind::Wallpaper) if self.layout.contains(&Slot::Wallpaper) => {
                self.anchor(Item::Wallpaper)
            }
            MenuKind::Panel(k) => match BarWidget::DEFAULT
                .iter()
                .find(|w| w.panel() == k && self.layout.contains(&Slot::Widget(**w)))
            {
                Some(w) => self.anchor(Item::Widget(*w)),
                None => Self::area(window).0 / 2.0,
            },
            _ => Self::area(window).0 / 2.0,
        };
        self.toggle_menu(kind, anchor, window, cx);
    }

    /// What a menu shows (none for the right-click menu).
    pub(super) fn view(&self, kind: MenuKind, cx: &mut Context<Self>) -> Option<gpui::AnyView> {
        let ctx = Ctx {
            host: Rc::new(Host(cx.entity().downgrade())),
            settings: self.settings.clone(),
            glass: self.glass.is_some(),
        };
        Some(match kind {
            MenuKind::Context => return None,
            MenuKind::Launcher => glint_host::view(&ctx, cx, glint_launcher::Launcher::new).into(),
            MenuKind::Tray => glint_host::view(&ctx, cx, glint_panels::Tray::new).into(),
            MenuKind::Settings => {
                glint_host::view(&ctx, cx, glint_settings_panel::SettingsPanel::new).into()
            }
            MenuKind::Gallery => glint_host::view(&ctx, cx, glint_gallery::Gallery::new).into(),
            MenuKind::Panel(k) => glint_panels::panel(k, &ctx, cx),
        })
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
        let again = kind != MenuKind::Context && self.open_menu() == Some(kind);
        for m in &mut self.menus {
            m.close(now);
        }
        if !again {
            self.show_windows(window);
            self.front = win::foreground();
            match self
                .menus
                .iter_mut()
                .find(|m| m.kind == kind && kind != MenuKind::Context)
            {
                Some(m) => m.reopen(now),
                None => {
                    let pill_top = self.pill(window).y;
                    let mut menu = Menu::open(
                        kind,
                        anchor,
                        Self::area(window),
                        pill_top,
                        self.editing,
                        now,
                    );
                    menu.view = self.view(kind, cx);
                    self.menus.push(menu);
                }
            }
        }
        self.update_region(window, now);
        cx.notify();
    }

    pub fn close_menus(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        if self.menus.iter().all(Menu::closing) {
            return;
        }
        for m in &mut self.menus {
            m.close(now);
        }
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
        let at = self
            .layout
            .iter()
            .position(|s| *s == Slot::Tray)
            .unwrap_or(self.layout.len());
        self.layout.insert(at, Slot::Separator);
        self.shifts.clear();
        self.close_menus(cx);
        cx.notify();
    }
}
