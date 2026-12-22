// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The dock's menus: the right-click menu, the popovers that open above a
//! dock item (the system tray, a widget's panel), the launcher, Settings and
//! the widget gallery. What is inside each (but the right-click
//! menu) is a view of `panels`.
//!
//! Each open menu is a `Shape` (where it rests) and a `Grow` (how it opens
//! and closes): the dock draws it from them, and hands both to the glass,
//! which evaluates the same `Grow` for the same vblank.

use std::time::{Duration, Instant};

use gpui::{
    AnyElement, AnyView, Context, Hsla, InteractiveElement, IntoElement, ParentElement, Role,
    SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::dock::{Dock, Hover};
use glint_geometry::motion::{
    CLOSE, CLOSE_TIME, Grow, LINEAR, MENU_IN, MENU_OUT, OPEN, OPEN_TIME, Shape, Slide,
};
use glint_glass as glass;
use glint_host::MenuKind;
use glint_i18n::{fmt, t};
use glint_ui::Theme;
use glint_ui::paint;

// Metrics (logical px) of the menus.
/// Menu.module.css: 200 px wide, 5 px inset, 24 px rows, 12 px corners.
const MENU_W: f32 = 200.0;
const MENU_PAD: f32 = 5.0;
const ROW: f32 = 24.0;
const SEPARATOR: f32 = 11.0;
const MENU_R: f32 = 12.0;
const MENU_EDGE: f32 = 8.0;
/// Popover.module.css / radii: cards 20, panels 34; 12 px from the screen edges.
const CARD_R: f32 = 20.0;
const PANEL_R: f32 = 34.0;
const POPOVER_EDGE: f32 = 12.0;
/// DockPopover.tsx: grows from 35 % of its size, 10 px lower.
const ORIGIN_SCALE: f32 = 0.35;
const NUDGE: f32 = 10.0;
/// Launcher.module.css: 600 px wide, 22 % down the screen.
const LAUNCHER_W: f32 = 600.0;
const LAUNCHER_R: f32 = 34.0;
/// Settings and the gallery (their design sizes, made to fit).
const SETTINGS_SIZE: (f32, f32) = (720.0, 480.0);
const GALLERY_SIZE: (f32, f32) = (1340.0, 772.0);

/// How long a motion lasts: none when Windows' animation effects are off
/// (Settings › Accessibility › Visual effects).
fn calm(d: Duration) -> Duration {
    if glint_ui::access::motion() {
        d
    } else {
        Duration::ZERO
    }
}

pub struct Menu {
    pub kind: MenuKind,
    /// Where it rests, open.
    pub shape: Shape,
    pub grow: Grow,
    /// What it shows (all but the right-click menu).
    pub view: Option<AnyView>,
}

/// What a right-click menu entry does (DockMenu.tsx).
#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    /// Keeps a running app in the dock.
    Keep,
    /// Takes an app, or a folder, out of the dock.
    Unpin,
    /// Only in the edit mode.
    InsertSeparator,
    /// "Update to v…": a newer version was found.
    Update,
    AddWidgets,
    EditDock,
    Settings,
    Quit,
}

/// What the right-click menu depends on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    pub editing: bool,
    /// The app or folder it was opened on, by its place.
    pub app: Option<usize>,
    /// That app is kept in the dock.
    pub pinned: bool,
    /// A newer version was found when the menu opened.
    pub update: bool,
}

/// The menu's entries, `None` for a separator.
fn entries(s: &State) -> Vec<Option<Entry>> {
    let mut v = Vec::new();
    if s.app.is_some() {
        v.push(Some(if s.pinned { Entry::Unpin } else { Entry::Keep }));
        v.push(None);
    }
    if s.editing {
        v.push(Some(Entry::InsertSeparator));
        v.push(None);
    }
    if s.update {
        v.push(Some(Entry::Update));
        v.push(None);
    }
    v.extend([
        Some(Entry::AddWidgets),
        Some(Entry::EditDock),
        Some(Entry::Settings),
        None,
        Some(Entry::Quit),
    ]);
    v
}

/// The rows that can be chosen (their places among the entries).
pub fn rows(s: &State) -> Vec<usize> {
    entries(s)
        .iter()
        .enumerate()
        .filter_map(|(i, e)| e.is_some().then_some(i))
        .collect()
}

/// Does what a row says.
pub fn run(dock: &mut Dock, row: usize, window: &mut Window, cx: &mut Context<Dock>) {
    let state = dock.menu_state();
    let Some(Some(entry)) = entries(&state).into_iter().nth(row) else {
        return;
    };
    match entry {
        Entry::Quit => cx.quit(),
        Entry::Settings => dock.open(MenuKind::Settings, window, cx),
        Entry::Update => {
            glint_settings_panel::open_on_general();
            dock.open(MenuKind::Settings, window, cx)
        }
        Entry::AddWidgets => dock.open(MenuKind::Gallery, window, cx),
        Entry::EditDock => dock.set_editing(!state.editing, cx),
        Entry::InsertSeparator => dock.insert_separator(cx),
        Entry::Keep | Entry::Unpin => {
            if let Some(i) = state.app {
                dock.keep(i, entry == Entry::Keep, cx);
            }
            dock.close_menus(cx);
        }
    }
}

impl Entry {
    fn label(&self) -> SharedString {
        let t = t();
        match self {
            Entry::Keep => t.x.keep.into(),
            Entry::Unpin => t.x.unpin.into(),
            Entry::InsertSeparator => t.insert_separator.into(),
            Entry::Update => fmt(
                t.update_to,
                &[&glint_update::available().map_or(String::new(), |i| i.version)],
            )
            .into(),
            Entry::AddWidgets => t.add_widgets.into(),
            Entry::EditDock => t.edit_dock.into(),
            Entry::Settings => t.settings.into(),
            Entry::Quit => t.quit.into(),
        }
    }
}

/// Where menus go.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// The dock item's centre x (popovers), or the cursor's x (the right-click menu).
    pub anchor: f32,
    /// The dock window's size.
    pub area: (f32, f32),
    /// The bar: menus open over it, or under it when it is at the top.
    pub pill: Shape,
    pub top: bool,
}

/// The size of a menu (logical px): `content` for those that depend on it.
pub fn size(kind: MenuKind, state: &State, content: (f32, f32)) -> (f32, f32) {
    match kind {
        MenuKind::Context => {
            let all = entries(state);
            let rows = all.iter().filter(|e| e.is_some()).count() as f32;
            let seps = all.len() as f32 - rows;
            (MENU_W, 2.0 * MENU_PAD + rows * ROW + seps * SEPARATOR)
        }
        MenuKind::Tray => (232.0, content.1),
        MenuKind::Panel(k) => k.size(),
        MenuKind::Settings => SETTINGS_SIZE,
        MenuKind::Gallery => GALLERY_SIZE,
        MenuKind::Launcher => (LAUNCHER_W, glint_launcher::Launcher::height()),
        MenuKind::Welcome => glint_panels::WELCOME_SIZE,
        MenuKind::WhatsNew => glint_panels::whats_new_size(),
        MenuKind::Folder | MenuKind::Preview | MenuKind::Widget => content,
    }
}

impl Menu {
    pub fn open(kind: MenuKind, size: (f32, f32), place: Place, now: Instant) -> Self {
        let (aw, ah) = place.area;
        let pill = place.pill;
        // The room over the bar (under it, at the top), and where a menu
        // `gap` px from the bar starts.
        let room = |gap: f32, edge: f32| {
            if place.top {
                ah - (pill.y + pill.h) - gap - edge
            } else {
                pill.y - gap - edge
            }
        };
        let y_of = |gap: f32, h: f32| {
            if place.top {
                pill.y + pill.h + gap
            } else {
                pill.y - gap - h
            }
        };
        match kind {
            MenuKind::Context => {
                let (w, h) = size;
                let x = (place.anchor - 22.0).clamp(MENU_EDGE, (aw - w - MENU_EDGE).max(MENU_EDGE));
                let shape = Shape {
                    x,
                    y: y_of(8.0, h),
                    w,
                    h,
                    r: MENU_R,
                    opacity: 1.0,
                };
                // macOS menus appear at once (60 ms) and fade out.
                let grow = Grow::fade(Slide::new(0.0, 1.0, now, calm(MENU_IN), LINEAR));
                Self {
                    kind,
                    shape,
                    grow,
                    view: None,
                }
            }
            MenuKind::Launcher => {
                let w = size.0.min(aw - 32.0);
                let h = size.1.min(ah * 0.7);
                let (x, y) = ((aw - w) / 2.0, (ah * 0.22).round());
                let shape = Shape {
                    x,
                    y,
                    w,
                    h,
                    r: LAUNCHER_R,
                    opacity: 1.0,
                };
                let grow = Grow {
                    progress: Slide::new(0.0, 1.0, now, calm(OPEN_TIME), OPEN),
                    origin: (x + w / 2.0, y),
                    from_scale: 0.92,
                    nudge: -8.0,
                };
                Self {
                    kind,
                    shape,
                    grow,
                    view: None,
                }
            }
            _ => {
                let r = match kind {
                    MenuKind::Tray | MenuKind::Folder | MenuKind::Preview | MenuKind::Widget => {
                        CARD_R
                    }
                    _ => PANEL_R,
                };
                // Never larger than the room.
                let w = size.0.min(aw - 2.0 * POPOVER_EDGE);
                let h = size.1.min(room(10.0, POPOVER_EDGE));
                let x = (place.anchor - w / 2.0)
                    .clamp(POPOVER_EDGE, (aw - w - POPOVER_EDGE).max(POPOVER_EDGE));
                let y = y_of(10.0, h);
                let shape = Shape {
                    x,
                    y,
                    w,
                    h,
                    r,
                    opacity: 1.0,
                };
                // Grows out of the item that opened it: the point of the edge
                // on the bar's side, right over the item.
                let (edge, nudge) = if place.top {
                    (y, -NUDGE)
                } else {
                    (y + h, NUDGE)
                };
                let grow = if kind == MenuKind::Preview {
                    // DWM's windows cannot follow a growth.
                    Grow::fade(Slide::new(0.0, 1.0, now, calm(MENU_OUT), LINEAR))
                } else {
                    Grow {
                        progress: Slide::new(0.0, 1.0, now, calm(OPEN_TIME), OPEN),
                        origin: (place.anchor.clamp(x, x + w), edge),
                        from_scale: ORIGIN_SCALE,
                        nudge,
                    }
                };
                Self {
                    kind,
                    shape,
                    grow,
                    view: None,
                }
            }
        }
    }

    pub fn closing(&self) -> bool {
        self.grow.progress.target() == 0.0
    }

    /// Closes from wherever it is (a menu closed while opening turns back).
    pub fn close(&mut self, now: Instant) {
        if self.closing() {
            return;
        }
        let (time, curve) = match self.kind {
            MenuKind::Context | MenuKind::Preview => (MENU_OUT, LINEAR),
            _ => (CLOSE_TIME, CLOSE),
        };
        self.grow.progress = self.grow.progress.retarget(now, 0.0, calm(time), curve);
    }

    /// Opens again from wherever its closing got to (reverses, no jump).
    pub fn reopen(&mut self, now: Instant) {
        if self.closing() {
            self.grow.progress = self.grow.progress.retarget(now, 1.0, calm(OPEN_TIME), OPEN);
        }
    }

    /// Panels are the same pane as the bar in the opaque styles (GlassLayer.tsx).
    fn tint(&self, th: &Theme) -> gpui::Hsla {
        match self.kind {
            MenuKind::Panel(_)
            | MenuKind::Tray
            | MenuKind::Folder
            | MenuKind::Preview
            | MenuKind::Widget
                if th.pill.a > 0.9 =>
            {
                th.pill
            }
            _ => th.tint,
        }
    }

    pub fn surface(&self) -> glass::Surface {
        glass::Surface {
            shape: self.shape,
            grow: Some(self.grow),
            slides: false,
            live: false,
            reach: None,
            shadow: SHADOW,
            shoulder: 0.0,
        }
    }

    /// The menu drawn as it is at `at` (the next vblank).
    pub fn render(
        &self,
        index: usize,
        at: Instant,
        th: &Theme,
        hovered: Option<Hover>,
        state: &State,
        cx: &mut Context<Dock>,
    ) -> AnyElement {
        let s = self.grow.apply(self.shape, at);
        let p = self.grow.progress.at(at);
        // Content comes once the card has most of its size (it does not scale).
        // While the card moves it is drawn from the last frame (laid out again
        // at each one, a panel cannot keep up with the screen), so its fade is
        // a veil over it, not an opacity of its own.
        let growing = !self.grow.done(at);
        let content = ((p - 0.35) / 0.4).clamp(0.0, 1.0);
        let card = div()
            .id(("menu", index))
            .absolute()
            .left(px(s.x))
            .top(px(s.y))
            .w(px(s.w))
            .h(px(s.h))
            // A clip that changes would have the content drawn anew.
            .when(!growing, |d| d.overflow_hidden())
            .opacity(s.opacity)
            .child(paint::continuous(s.r, self.tint(th), Some(th.stroke)))
            .font_family(glint_ui::FONT)
            .text_color(th.fg)
            // Clicks inside a menu stay there (nothing under it reacts).
            .occlude()
            .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| cx.stop_propagation());
        // The content keeps its rest size inside the growing card (clipped by it).
        let inner = div()
            .absolute()
            .left(px(self.shape.x - s.x))
            .top(px(self.shape.y - s.y))
            .w(px(self.shape.w))
            .h(px(self.shape.h));
        match self.kind {
            MenuKind::Context => card
                .role(Role::Menu)
                .aria_label(self.kind.title())
                .child(
                    inner
                        .p(px(MENU_PAD))
                        .flex()
                        .flex_col()
                        .children(context_items(hovered, state, th, cx)),
                )
                .into_any_element(),
            _ => {
                let fades = self.kind != MenuKind::Preview;
                let shown = !fades || !growing || content > 0.0;
                let view = self.view.clone().filter(|_| shown).map(|view| {
                    if growing {
                        view.cached(StyleRefinement::default().size_full())
                            .into_any_element()
                    } else {
                        view.into_any_element()
                    }
                });
                let veil = (fades && growing && content < 1.0).then(|| {
                    let tint = self.tint(th);
                    let color = Hsla {
                        a: tint.a.max(0.85) * (1.0 - content),
                        ..tint
                    };
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .child(paint::continuous(s.r, color, None))
                });
                card.role(Role::Dialog)
                    .aria_label(self.kind.title())
                    .child(inner.children(view))
                    .children(veil)
                    .into_any_element()
            }
        }
    }
}

/// Menus' and panels' shadow (CSS `0 8px 20px rgba(0, 0, 0, 0.2)`), drawn
/// by the glass outside the shape.
pub const SHADOW: glass::Shadow = glass::Shadow {
    y: 8.0,
    blur: 20.0,
    alpha: 0.2,
};

fn context_items(
    hovered: Option<Hover>,
    state: &State,
    th: &Theme,
    cx: &mut Context<Dock>,
) -> Vec<AnyElement> {
    entries(state)
        .into_iter()
        .enumerate()
        .map(|(i, e)| match e {
            None => div()
                .h(px(SEPARATOR))
                .flex()
                .items_center()
                .px(px(10.0))
                .child(div().h(px(1.0)).w_full().bg(th.separator))
                .into_any_element(),
            Some(entry) => {
                let label = entry.label();
                let on = hovered == Some(Hover::MenuRow(i));
                div()
                    .id(("menu-item", i))
                    .role(Role::MenuItem)
                    .aria_label(label.clone())
                    .h(px(ROW))
                    .pl(px(22.0))
                    .pr(px(10.0))
                    .relative()
                    .flex()
                    .items_center()
                    .text_size(px(13.0))
                    .when(on, |d| {
                        d.text_color(gpui::white())
                            .child(paint::continuous(7.0, th.accent, None))
                    })
                    .on_hover(cx.listener(move |dock, on: &bool, _, cx| {
                        dock.set_hover(Hover::MenuRow(i), *on, cx)
                    }))
                    .child(label)
                    .on_click(cx.listener(move |dock, _, window, cx| run(dock, i, window, cx)))
                    .into_any_element()
            }
        })
        .collect()
}
