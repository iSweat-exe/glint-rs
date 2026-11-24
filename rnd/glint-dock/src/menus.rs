//! The dock's menus: the right-click menu, the popovers that open above a
//! dock item (the system tray, a widget's panel), the launcher, Settings and
//! the widget gallery. Their places, sizes, corners and motion follow the
//! Tauri dock (DockMenu.tsx, DockPopover.tsx, Launcher.tsx,
//! SettingsPanel.tsx, Gallery.tsx); what is inside each (but the right-click
//! menu) is a view of `panels`.
//!
//! Each open menu is a `Shape` (where it rests) and a `Grow` (how it opens
//! and closes): the dock draws it from them, and hands both to the glass,
//! which evaluates the same `Grow` for the same vblank.

use std::time::Instant;

use gpui::{
    AnyElement, AnyView, Context, InteractiveElement, IntoElement, ParentElement, Role,
    SharedString, StatefulInteractiveElement, Styled, div, px,
};

use gpui::prelude::FluentBuilder as _;

use crate::dock::{Dock, Hover};
use crate::glass::native;
use crate::paint;
use crate::panels::PanelKind;
use crate::slide::{
    CLOSE, CLOSE_TIME, Grow, LINEAR, MENU_IN, MENU_OUT, OPEN, OPEN_TIME, Shape, Slide,
};
use crate::strings::{fmt, t};
use crate::ui::Theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Right-click on the dock.
    Context,
    /// Alt+Space or the launcher button: search, centred near the top.
    Launcher,
    /// The system tray grid, above its button.
    Tray,
    /// A widget's large panel, above the widget (the clock's), or above the
    /// dock's middle (opened from the gallery).
    Panel(PanelKind),
    /// Settings, above the dock's middle.
    Settings,
    /// The widget gallery, above the dock's middle.
    Gallery,
}

impl Kind {
    /// `GLINT_DOCK_OPEN`'s value: `settings[/page]`, `gallery`, `launcher`,
    /// `tray`, `menu`, `panel:<kind>` (calendar, screen-time, media, clock,
    /// weather, system, osu, ai, wallpaper, audio, clipboard, home, posthog).
    pub fn parse(s: &str) -> Option<Kind> {
        use PanelKind as P;
        let s = s.trim().to_ascii_lowercase();
        Some(match s.split('/').next()? {
            "settings" => Kind::Settings,
            "gallery" => Kind::Gallery,
            "launcher" => Kind::Launcher,
            "tray" => Kind::Tray,
            "menu" => Kind::Context,
            p => Kind::Panel(match p.strip_prefix("panel:")? {
                "calendar" => P::Calendar,
                "screen-time" => P::ScreenTime,
                "media" => P::Media,
                "clock" => P::Clock,
                "weather" => P::Weather,
                "system" => P::System,
                "osu" => P::Osu,
                "ai" => P::Ai,
                "wallpaper" => P::Wallpaper,
                "audio" => P::Audio,
                "clipboard" => P::Clipboard,
                "home" => P::Home,
                "posthog" => P::PostHog,
                _ => return None,
            }),
        })
    }

    pub fn title(self) -> &'static str {
        let t = t();
        match self {
            Kind::Context => t.dock,
            Kind::Launcher => t.launcher,
            Kind::Tray => t.system_tray,
            Kind::Panel(k) => k.title(),
            Kind::Settings => t.s.title,
            Kind::Gallery => t.gallery.title,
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
const LAUNCHER_R: f32 = 34.0;
/// Settings and the gallery (their Tauri design sizes, made to fit).
const SETTINGS_SIZE: (f32, f32) = (720.0, 480.0);
const GALLERY_SIZE: (f32, f32) = (1340.0, 772.0);

pub struct Menu {
    pub kind: Kind,
    /// Where it rests, open.
    pub shape: Shape,
    pub grow: Grow,
    /// What it shows (all but the right-click menu).
    pub view: Option<AnyView>,
}

/// What a right-click menu entry does (DockMenu.tsx).
#[derive(Clone, Debug)]
enum Entry {
    /// Only when an update was found.
    Update(String),
    /// Only in the edit mode.
    InsertSeparator,
    AddWidgets,
    EditDock,
    Settings,
    Quit,
}

/// The menu's entries, `None` for a separator.
fn entries(editing: bool) -> Vec<Option<Entry>> {
    let mut v = Vec::new();
    if editing {
        v.push(Some(Entry::InsertSeparator));
        v.push(None);
    }
    if let Some(version) = crate::backend::updates::available() {
        v.push(Some(Entry::Update(version)));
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

impl Entry {
    fn label(&self) -> SharedString {
        let t = t();
        match self {
            Entry::Update(v) => fmt(t.update_to, &[v]).into(),
            Entry::InsertSeparator => t.insert_separator.into(),
            Entry::AddWidgets => t.add_widgets.into(),
            Entry::EditDock => t.edit_dock.into(),
            Entry::Settings => t.settings.into(),
            Entry::Quit => t.quit.into(),
        }
    }
}

impl Menu {
    /// `anchor`: the dock item's centre x (popovers), or the cursor's x (the
    /// right-click menu). `area`: the dock window's size. `pill_top`: where
    /// the pill starts (menus open above it).
    pub fn open(
        kind: Kind,
        anchor: f32,
        area: (f32, f32),
        pill_top: f32,
        editing: bool,
        now: Instant,
    ) -> Self {
        let (aw, ah) = area;
        match kind {
            Kind::Context => {
                let rows = entries(editing).iter().filter(|e| e.is_some()).count() as f32;
                let seps = entries(editing).iter().filter(|e| e.is_none()).count() as f32;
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
                Self {
                    kind,
                    shape,
                    grow,
                    view: None,
                }
            }
            Kind::Tray | Kind::Panel(_) | Kind::Settings | Kind::Gallery => {
                let (w, h, r) = match kind {
                    Kind::Tray => (232.0, 128.0, CARD_R),
                    Kind::Panel(k) => (k.size().0, k.size().1, PANEL_R),
                    Kind::Settings => (SETTINGS_SIZE.0, SETTINGS_SIZE.1, PANEL_R),
                    _ => (GALLERY_SIZE.0, GALLERY_SIZE.1, PANEL_R),
                };
                // Never larger than the room above the dock.
                let w = w.min(aw - 2.0 * POPOVER_EDGE);
                let h = h.min(pill_top - 10.0 - POPOVER_EDGE);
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
                Self {
                    kind,
                    shape,
                    grow,
                    view: None,
                }
            }
            Kind::Launcher => {
                let w = LAUNCHER_W.min(aw - 32.0);
                let h = crate::panels::launcher::Launcher::height().min(ah * 0.7);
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
        th: &Theme,
        hovered: Option<Hover>,
        editing: bool,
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
            .child(paint::continuous(s.r, th.tint, Some(th.stroke)))
            .font_family(crate::ui::FONT)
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
                        .children(context_items(hovered, editing, th, cx)),
                )
                .into_any_element(),
            _ => card
                .role(Role::Dialog)
                .aria_label(self.kind.title())
                .child(inner.children(self.view.clone()))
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

fn context_items(
    hovered: Option<Hover>,
    editing: bool,
    th: &Theme,
    cx: &mut Context<Dock>,
) -> Vec<AnyElement> {
    entries(editing)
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
                let accent = matches!(entry, Entry::Update(_));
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
                    .when(accent && !on, |d| d.text_color(th.accent))
                    .when(on, |d| {
                        d.text_color(gpui::white())
                            .child(paint::continuous(7.0, th.accent, None))
                    })
                    .on_hover(cx.listener(move |dock, on: &bool, _, cx| {
                        dock.set_hover(Hover::MenuRow(i), *on, cx)
                    }))
                    .child(label)
                    .on_click(cx.listener(move |dock, _, window, cx| match &entry {
                        Entry::Quit => cx.quit(),
                        Entry::Settings => dock.open(Kind::Settings, window, cx),
                        Entry::AddWidgets => dock.open(Kind::Gallery, window, cx),
                        Entry::Update(_) => {
                            crate::backend::updates::install();
                            dock.close_menus(cx);
                        }
                        Entry::EditDock => dock.set_editing(!dock.editing, cx),
                        Entry::InsertSeparator => dock.insert_separator(cx),
                    }))
                    .into_any_element()
            }
        })
        .collect()
}
