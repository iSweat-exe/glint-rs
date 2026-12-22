// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The keyboard: who has it, and what it does in the bar and its right-click
//! menu. The dock takes it for the menus, and on its hotkey; it goes back to
//! the window that had it.

use super::*;

impl Dock {
    /// Takes the keyboard from the window in front.
    pub(super) fn take_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.has_keyboard {
            self.has_keyboard = true;
            self.keyboard_from = win::foreground();
        }
        window.focus(&self.focus, cx);
        let ui = self.ui.0 as isize;
        // From another thread: activated from here, GPUI would hear of it in
        // the middle of this update.
        cx.background_executor()
            .spawn(async move { win::activate(ui) })
            .detach();
    }

    /// Gives it back, if no other window took it meanwhile.
    pub(super) fn give_keyboard_back(&mut self, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.has_keyboard) {
            return;
        }
        self.at_key = None;
        let (ui, to) = (self.ui.0 as isize, std::mem::take(&mut self.keyboard_from));
        cx.background_executor()
            .spawn(async move {
                if win::foreground() == ui {
                    win::activate(to);
                }
            })
            .detach();
    }

    /// The dock's hotkey: the keyboard goes to the bar.
    pub(super) fn focus_bar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.at_key.is_some() {
            self.give_keyboard_back(cx);
            return;
        }
        self.close_menus(cx);
        self.show_windows(window);
        self.slide_to(0.0, cx);
        self.take_keyboard(window, cx);
        self.at_key = self.bar_items().first().copied();
        self.reveal = self.at_key;
        cx.notify();
    }

    /// What can be chosen in the bar, left to right.
    fn bar_items(&self) -> Vec<Item> {
        self.layout
            .iter()
            .flat_map(|s| match s {
                Slot::Apps => (0..self.apps.len()).map(Item::App).collect(),
                Slot::Separator => vec![],
                Slot::Widget(w) => vec![Item::Widget(*w)],
            })
            .collect()
    }

    /// A key no field of a menu took.
    pub(super) fn key(
        &mut self,
        e: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = e.keystroke.key.as_str();
        if self.open_menu() == Some(MenuKind::Context) && self.context_key(key, window, cx) {
            cx.stop_propagation();
            return;
        }
        // The right-click menu, from the keyboard: Shift+F10 or the menu key.
        let menu_key = key == "menu" || (key == "f10" && e.keystroke.modifiers.shift);
        if menu_key && let Some(item) = self.at_key {
            self.menu_app = match item {
                Item::App(i) => Some(i),
                Item::Widget(_) => None,
            };
            let anchor = self.anchor(item);
            self.toggle_menu(MenuKind::Context, anchor, window, cx);
            cx.stop_propagation();
            return;
        }
        // In the edit mode: Delete takes the item out, Ctrl+arrows move it.
        if self.editing
            && let Some(item) = self.at_key
            && self.edit_key(item, e, cx)
        {
            cx.stop_propagation();
            cx.notify();
            return;
        }
        match key {
            "escape" => {
                if self.open_menu().is_some() {
                    self.close_menus(cx);
                } else if self.editing {
                    self.set_editing(false, cx);
                    self.give_keyboard_back(cx);
                } else {
                    self.give_keyboard_back(cx);
                }
            }
            "left" | "right" | "home" | "end" if self.at_key.is_some() => {
                let items = self.bar_items();
                let at = self
                    .at_key
                    .and_then(|k| items.iter().position(|i| *i == k))
                    .unwrap_or(0);
                let last = items.len().saturating_sub(1);
                let to = match key {
                    "left" => at.checked_sub(1).unwrap_or(last),
                    "right" => (at + 1) % items.len().max(1),
                    "home" => 0,
                    _ => last,
                };
                self.at_key = items.get(to).copied();
                self.reveal = self.at_key;
            }
            "enter" | "space" if self.at_key.is_some() => {
                if let Some(item) = self.at_key {
                    self.press_item(item, window, cx);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// The edit mode's keys on the item the keyboard is on: true when taken.
    fn edit_key(&mut self, item: Item, e: &gpui::KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let key = e.keystroke.key.as_str();
        let ctrl = e.keystroke.modifiers.control;
        match (item, key) {
            (Item::Widget(w), "delete" | "backspace") => {
                let Some(at) = self.layout.iter().position(|s| s.id() == w.key) else {
                    return false;
                };
                let items = self.bar_items();
                let here = items.iter().position(|i| *i == item).unwrap_or(0);
                self.shifts.clear();
                self.change(cx, |d| d.remove_slot(at));
                // The keyboard stays where the item was.
                let items = self.bar_items();
                self.at_key = items.get(here.min(items.len().saturating_sub(1))).copied();
                self.reveal = self.at_key;
                true
            }
            (Item::App(i), "delete" | "backspace")
                if self.apps.get(i).is_some_and(|a| a.app.pinned) =>
            {
                self.keep(i, false, cx);
                let items = self.bar_items();
                self.at_key = items.get(i.min(items.len().saturating_sub(1))).copied();
                true
            }
            (Item::Widget(w), "left" | "right") if ctrl => {
                let Some(at) = self.layout.iter().position(|s| s.id() == w.key) else {
                    return false;
                };
                let to = if key == "left" {
                    at.checked_sub(1)
                } else {
                    (at + 1 < self.layout.len()).then_some(at + 1)
                };
                let Some(to) = to else { return true };
                self.shifts.clear();
                self.layout.swap(at, to);
                let slots = self.layout.iter().map(|s| s.id().to_string()).collect();
                self.change(cx, |d| d.slots = Some(slots));
                true
            }
            _ => false,
        }
    }

    /// The right-click menu's keys.
    fn context_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let rows = menus::rows(&self.menu_state());
        let at = match self.hovered {
            Some(Hover::MenuRow(i)) => rows.iter().position(|r| *r == i),
            _ => None,
        };
        let to = match (key, at) {
            ("down", None) | ("home", _) => 0,
            ("down", Some(i)) => (i + 1) % rows.len().max(1),
            ("up", None) | ("end", _) => rows.len().saturating_sub(1),
            ("up", Some(i)) => i.checked_sub(1).unwrap_or(rows.len().saturating_sub(1)),
            ("enter" | "space", Some(i)) => {
                menus::choose(self, rows[i], window, cx);
                return true;
            }
            _ => return false,
        };
        self.hovered = rows.get(to).map(|r| Hover::MenuRow(*r));
        cx.notify();
        true
    }
}
