//! The dock's menus, as shells: the right-click menu, the popovers that open
//! above a dock item (the system tray, a widget's panel) and the launcher.
//! Their places, sizes, corners and motion follow the Tauri dock
//! (DockMenu.tsx, DockPopover.tsx, Launcher.tsx); their content is not
//! ported yet (a title and a placeholder line).
//!
//! Each open menu is a `Shape` (where it rests) and a `Grow` (how it opens
//! and closes): the dock draws it from them, and hands both to the glass,
//! which evaluates the same `Grow` for the same vblank.

use std::time::Instant;

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    SharedString, StatefulInteractiveElement, Styled, div, hsla, px, rgb,
};

use gpui::prelude::FluentBuilder as _;

use crate::dock::{Dock, Hover};
use crate::glass::native;
use crate::paint;
use crate::slide::{
    CLOSE, CLOSE_TIME, Grow, LINEAR, MENU_IN, MENU_OUT, OPEN, OPEN_TIME, Shape, Slide,
};
use crate::strings::t;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Right-click on the dock.
    Context,
    /// Alt+Space or the launcher button: search, centred near the top.
    Launcher,
    /// The system tray grid, above its button.
    Tray,
    /// A widget's large panel (here the clock's), above the widget.
    Clock,
}

impl Kind {
    pub fn title(self) -> &'static str {
        let t = t();
        match self {
            Kind::Context => t.dock,
            Kind::Launcher => t.launcher,
            Kind::Tray => t.system_tray,
            Kind::Clock => t.clock,
        }
    }
}

// Metrics (logical px) from the Tauri dock's CSS and tokens.ts.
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
const LAUNCHER_R: f32 = 26.0;

pub struct Menu {
    pub kind: Kind,
    /// Where it rests, open.
    pub shape: Shape,
    pub grow: Grow,
}

/// The menu entries: (label, quits). Everything but Quit belongs to parts
/// of Glint not ported yet; they close the menu and say so in the log.
fn entries() -> [Option<(&'static str, bool)>; 5] {
    let t = t();
    [
        Some((t.add_widgets, false)),
        Some((t.edit_dock, false)),
        Some((t.settings, false)),
        None,
        Some((t.quit, true)),
    ]
}

impl Menu {
    /// `anchor`: the dock item's centre x (popovers), or the cursor's x (the
    /// right-click menu). `area`: the dock window's size. `pill_top`: where
    /// the pill starts (menus open above it).
    pub fn open(kind: Kind, anchor: f32, area: (f32, f32), pill_top: f32, now: Instant) -> Self {
        let (aw, ah) = area;
        match kind {
            Kind::Context => {
                let rows = entries().iter().filter(|e| e.is_some()).count() as f32;
                let seps = entries().iter().filter(|e| e.is_none()).count() as f32;
                let h = 2.0 * MENU_PAD + rows * ROW + seps * SEPARATOR;
                let x = (anchor - 22.0).clamp(MENU_EDGE, (aw - MENU_W - MENU_EDGE).max(MENU_EDGE));
                let shape = Shape {
                    x,
                    y: pill_top - 8.0 - h,
                    w: MENU_W,
                    h,
                    r: MENU_R,
                    opacity: 1.0,
                };
                // macOS menus appear at once (60 ms) and fade out.
                let grow = Grow::fade(Slide::new(0.0, 1.0, now, MENU_IN, LINEAR));
                Self { kind, shape, grow }
            }
            Kind::Tray | Kind::Clock => {
                let (w, h, r) = match kind {
                    Kind::Tray => (232.0, 132.0, CARD_R),
                    _ => (360.0, 320.0, PANEL_R),
                };
                let x = (anchor - w / 2.0)
                    .clamp(POPOVER_EDGE, (aw - w - POPOVER_EDGE).max(POPOVER_EDGE));
                let y = pill_top - 10.0 - h;
                let shape = Shape {
                    x,
                    y,
                    w,
                    h,
                    r,
                    opacity: 1.0,
                };
                // Grows out of the item that opened it: the point of its bottom
                // edge right over the item.
                let grow = Grow {
                    progress: Slide::new(0.0, 1.0, now, OPEN_TIME, OPEN),
                    origin: (anchor.clamp(x, x + w), y + h),
                    from_scale: ORIGIN_SCALE,
                    nudge: NUDGE,
                };
                Self { kind, shape, grow }
            }
            Kind::Launcher => {
                let w = LAUNCHER_W.min(aw - 32.0);
                let h = 176.0;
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
                    progress: Slide::new(0.0, 1.0, now, OPEN_TIME, OPEN),
                    origin: (x + w / 2.0, y),
                    from_scale: 0.92,
                    nudge: -8.0,
                };
                Self { kind, shape, grow }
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
            Kind::Context => (MENU_OUT, LINEAR),
            _ => (CLOSE_TIME, CLOSE),
        };
        self.grow.progress = self.grow.progress.retarget(now, 0.0, time, curve);
    }

    /// Opens again from wherever its closing got to (reverses, no jump).
    pub fn reopen(&mut self, now: Instant) {
        if self.closing() {
            self.grow.progress = self.grow.progress.retarget(now, 1.0, OPEN_TIME, OPEN);
        }
    }

    pub fn surface(&self) -> native::Surface {
        native::Surface {
            shape: self.shape,
            grow: Some(self.grow),
            slides: false,
            shadow: SHADOW,
        }
    }

    /// The menu drawn as it is at `at` (the next vblank).
    pub fn render(
        &self,
        index: usize,
        at: Instant,
        glass: bool,
        hovered: Option<Hover>,
        cx: &mut Context<Dock>,
    ) -> AnyElement {
        let s = self.grow.apply(self.shape, at);
        let p = self.grow.progress.at(at);
        // Content fades in once the card has most of its size (it does not scale).
        let content = ((p - 0.45) / 0.4).clamp(0.0, 1.0);
        let card = div()
            .id(("menu", index))
            .absolute()
            .left(px(s.x))
            .top(px(s.y))
            .w(px(s.w))
            .h(px(s.h))
            .overflow_hidden()
            .opacity(s.opacity)
            .child(paint::continuous(s.r, tint(glass), Some(STROKE)))
            .font_family("Segoe UI")
            .text_color(rgb(0xffffff))
            // Clicks inside a menu stay there (nothing under it reacts).
            .occlude()
            .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| cx.stop_propagation());
        // The content keeps its rest size inside the growing card (clipped by it).
        let inner = div()
            .absolute()
            .left(px(self.shape.x - s.x))
            .top(px(self.shape.y - s.y))
            .w(px(self.shape.w))
            .h(px(self.shape.h))
            .opacity(if self.kind == Kind::Context {
                1.0
            } else {
                content
            });
        match self.kind {
            Kind::Context => card
                .role(Role::Menu)
                .aria_label(self.kind.title())
                .child(
                    inner
                        .p(px(MENU_PAD))
                        .flex()
                        .flex_col()
                        .children(context_items(hovered, cx)),
                )
                .into_any_element(),
            Kind::Launcher => card
                .role(Role::Dialog)
                .aria_label(self.kind.title())
                .child(
                    inner
                        .p(px(8.0))
                        .flex()
                        .flex_col()
                        .child(search_field())
                        .child(placeholder()),
                )
                .into_any_element(),
            Kind::Tray | Kind::Clock => card
                .role(Role::Dialog)
                .aria_label(self.kind.title())
                .child(
                    inner
                        .p(px(14.0))
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(self.kind.title()),
                        )
                        .child(placeholder()),
                )
                .into_any_element(),
        }
    }
}

/// Menus' and panels' shadow (CSS `0 8px 20px rgba(0, 0, 0, 0.2)`), drawn
/// by the glass outside the shape.
pub const SHADOW: native::Shadow = native::Shadow {
    y: 8.0,
    blur: 20.0,
    alpha: 0.2,
};

/// The hairline around the dock and its menus (tokens.ts, dark Clear stroke).
pub const STROKE: gpui::Hsla = gpui::Hsla {
    h: 0.0,
    s: 0.0,
    l: 1.0,
    a: 0.18,
};

/// Over the glass: the Clear tint (tokens.ts, dark). Without glass: a pane.
pub fn tint(glass: bool) -> gpui::Hsla {
    if glass {
        hsla(0.0, 0.0, 0.0, 0.16)
    } else {
        hsla(240.0 / 360.0, 0.08, 0.13, 0.96)
    }
}

/// Selection colour of menu rows (the accent).
const ACCENT: u32 = 0x0a84ff;

fn context_items(hovered: Option<Hover>, cx: &mut Context<Dock>) -> Vec<AnyElement> {
    entries()
        .into_iter()
        .enumerate()
        .map(|(i, e)| match e {
            None => div()
                .h(px(SEPARATOR))
                .flex()
                .items_center()
                .px(px(10.0))
                .child(div().h(px(1.0)).w_full().bg(hsla(0.0, 0.0, 1.0, 0.16)))
                .into_any_element(),
            Some((label, quits)) => div()
                .id(("menu-item", i))
                .role(Role::MenuItem)
                .aria_label(SharedString::from(label))
                .h(px(ROW))
                .pl(px(22.0))
                .pr(px(10.0))
                .relative()
                .flex()
                .items_center()
                .text_size(px(13.0))
                .when(hovered == Some(Hover::MenuRow(i)), |d| {
                    d.child(paint::continuous(7.0, rgb(ACCENT).into(), None))
                })
                .on_hover(cx.listener(move |dock, on: &bool, _, cx| {
                    dock.set_hover(Hover::MenuRow(i), *on, cx)
                }))
                .child(label)
                .on_click(cx.listener(move |dock, _, window, cx| {
                    if quits {
                        cx.quit();
                    } else {
                        log::info!("menu: \"{label}\" is not in the R&D dock yet");
                        dock.close_menus(window, cx);
                    }
                }))
                .into_any_element(),
        })
        .collect()
}

/// The launcher's search field, as drawn (typing is not ported).
fn search_field() -> impl IntoElement {
    div()
        .h(px(48.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .child(
            div()
                .font_family("Segoe MDL2 Assets")
                .text_size(px(16.0))
                .text_color(hsla(0.0, 0.0, 1.0, 0.75))
                .child("\u{E721}"),
        )
        .child(
            div()
                .text_size(px(21.0))
                .text_color(hsla(0.0, 0.0, 1.0, 0.5))
                .child(t().search),
        )
}

fn placeholder() -> impl IntoElement {
    div()
        .px(px(6.0))
        .text_size(px(12.0))
        .text_color(hsla(0.0, 0.0, 1.0, 0.6))
        .child(t().coming)
}
