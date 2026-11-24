//! The dock's controls, drawn the same way everywhere (settings, panels,
//! gallery): the colours of the theme in use, toggles, segmented controls,
//! sliders, buttons, rows and sections. Metrics follow the Tauri app's
//! widget kit (src/components/widget-kit, Settings.module.css).
//!
//! Every control takes its callback as `Fn(.., &mut Window, &mut App)`: the
//! caller updates what it owns (usually `Settings::set`), and observers
//! redraw.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    App, Bounds, DispatchPhase, Div, ElementId, FontWeight, HitboxBehavior, Hsla, InteractiveElement,
    IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Window, canvas, div, fill, hsla,
    point, prelude::FluentBuilder as _, px, relative, rgb, size,
};

use crate::backend::accent;
use crate::backend::settings::{DockSettings, DockStyle};
use crate::strings::t;

/// The colours of the theme in use: tokens.ts's light and dark sets, and
/// the dock's tint per style (dark, white, Clear).
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// `--c-text`.
    pub fg: Hsla,
    /// `--c-text-secondary`.
    pub dim: Hsla,
    /// `--c-text-tertiary`.
    pub faint: Hsla,
    /// `--c-card`: Settings' groups, gallery cards.
    pub fill: Hsla,
    /// `--c-fill-strong`: tracks, the toggle off.
    pub strong: Hsla,
    /// `--c-fill`: hover, secondary buttons, the close button.
    pub hover: Hsla,
    /// `--c-divider`.
    pub separator: Hsla,
    /// `--c-separator`: the bar's separator line.
    pub line: Hsla,
    /// `--c-field`: segmented controls, search fields.
    pub field: Hsla,
    /// `--c-surface`: a widget's tile, Settings' sidebar, the selected segment.
    pub surface: Hsla,
    /// `--c-surface-stroke`.
    pub surface_stroke: Hsla,
    /// Behind a menu or panel (over the glass, or an opaque pane).
    pub tint: Hsla,
    /// Behind the bar.
    pub pill: Hsla,
    /// The bar's and panels' hairline.
    pub stroke: Hsla,
    /// The apps cluster's tray in the edit mode (`--c-fill`).
    pub tile: Hsla,
    /// `--c-dot-on`: the running dot.
    pub dot: Hsla,
    pub accent: Hsla,
    /// System colours (tokens.ts `sys`).
    pub red: Hsla,
    pub green: Hsla,
    pub orange: Hsla,
    pub blue: Hsla,
    pub light: bool,
}

const WHITE: Hsla = Hsla {
    h: 0.0,
    s: 0.0,
    l: 1.0,
    a: 1.0,
};

fn rgba(hex: u32, a: f32) -> Hsla {
    let mut c: Hsla = rgb(hex).into();
    c.a = a;
    c
}

impl Theme {
    pub fn new(s: &DockSettings, glass: bool) -> Self {
        let accent_rgb = if s.accent_from_wallpaper {
            accent::wallpaper_accent().unwrap_or(s.accent.rgb())
        } else {
            s.accent.rgb()
        };
        let accent: Hsla = rgb(accent_rgb).into();
        let w = |a: f32| hsla(0.0, 0.0, 1.0, a);
        let k = |a: f32| hsla(0.0, 0.0, 0.0, a);
        let light = s.dock_style == DockStyle::White;
        if light {
            return Self {
                fg: k(0.85),
                dim: k(0.5),
                faint: k(0.26),
                fill: rgba(0xe8e8ec, 0.75),
                strong: k(0.16),
                hover: k(0.10),
                separator: k(0.10),
                line: rgba(0x3c3c43, 0.24),
                field: rgba(0x767680, 0.12),
                surface: w(0.78),
                surface_stroke: k(0.06),
                tint: rgba(0xf6f6f8, 0.86),
                pill: w(0.97),
                stroke: k(0.10),
                tile: k(0.10),
                dot: k(0.72),
                accent,
                red: rgb(0xff383c).into(),
                green: rgb(0x34c759).into(),
                orange: rgb(0xff8d28).into(),
                blue: rgb(0x0088ff).into(),
                light,
            };
        }
        // Dark set; the tint depends on the style.
        let tint = s.glass.tint;
        let (panel, pill) = match s.dock_style {
            // Clear: tokens.ts mixes rgba(0,0,0,.1) toward rgba(12,12,14,.78)
            // by the glass tint; panels carry text, so a darker start.
            DockStyle::Clear if glass => (
                rgba(0x222226, 0.62 + tint * 0.3),
                rgba(0x0c0c0e, 0.10 + tint * 0.68),
            ),
            // Dark ("black"), or Clear without the glass.
            _ => (rgba(0x141416, 0.985), rgba(0x0e0e10, 0.97)),
        };
        Self {
            fg: w(0.85),
            dim: w(0.55),
            faint: w(0.25),
            fill: w(0.07),
            strong: w(0.16),
            hover: w(0.10),
            separator: w(0.10),
            line: rgba(0xebebf5, 0.22),
            field: rgba(0x767680, 0.24),
            surface: w(0.075),
            surface_stroke: w(0.07),
            tint: panel,
            pill,
            stroke: w(0.12),
            tile: w(0.10),
            dot: w(0.78),
            accent,
            red: rgb(0xff4245).into(),
            green: rgb(0x30d158).into(),
            orange: rgb(0xff9230).into(),
            blue: rgb(0x0091ff).into(),
            light,
        }
    }
}

// ------------------------------------------------------------ text

pub const ICON_FONT: &str = "Segoe MDL2 Assets";
/// Inter, bundled (assets/fonts, as the Tauri app bundles Inter Variable).
pub const FONT: &str = "Inter";

pub fn icon(glyph: &'static str, size: f32, color: Hsla) -> Div {
    div()
        .font_family(ICON_FONT)
        .text_size(px(size))
        .text_color(color)
        .child(glyph)
}

/// An icon of `assets/icons`, tinted `color` (monochrome icons).
pub fn glyph(name: &str, size: f32, color: Hsla) -> gpui::Svg {
    gpui::svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(px(size))
        .flex_none()
        .text_color(color)
}

/// An icon of `assets/icons` in its own colours (gradient tiles, logos).
pub fn picture(name: &str, size: f32) -> gpui::Img {
    gpui::img(SharedString::from(format!("icons/{name}.svg")))
        .size(px(size))
        .flex_none()
}

pub fn text(s: impl Into<SharedString>, size: f32, color: Hsla) -> Div {
    div().text_size(px(size)).text_color(color).child(s.into())
}

pub fn strong(s: impl Into<SharedString>, size: f32, color: Hsla) -> Div {
    text(s, size, color).font_weight(FontWeight::SEMIBOLD)
}

/// SettingsPanel.module.css `.hint`: 12 px, line height 1.4, secondary.
pub fn hint(s: impl Into<SharedString>, th: &Theme) -> Div {
    text(s, 12.0, th.dim).line_height(relative(1.4))
}

/// A panel's title, with the "Sample data" badge every mock wears.
pub fn panel_header(title: impl Into<SharedString>, th: &Theme) -> Div {
    div()
        .relative()
        .flex()
        .justify_center()
        .py(px(2.0))
        .child(strong(title, 13.0, th.fg))
        .child(div().absolute().right_0().top_0().child(badge(t().sample, th)))
}

pub fn badge(s: impl Into<SharedString>, th: &Theme) -> Div {
    div()
        .px(px(7.0))
        .py(px(2.0))
        .rounded(px(6.0))
        .bg(th.fill)
        .child(text(s, 10.5, th.dim))
}

// ------------------------------------------------------------ layout

/// A titled group (`.section`, gap 8): its title (13/600, secondary), a card
/// (padding 0 14, radius 12, `--c-card`) whose rows are parted by 1 px
/// dividers, and an optional hint under it.
pub fn section(
    title: impl Into<SharedString>,
    hint_text: Option<SharedString>,
    th: &Theme,
    rows: Vec<gpui::AnyElement>,
) -> Div {
    let mut card = div()
        .flex()
        .flex_col()
        .px(px(14.0))
        .rounded(px(12.0))
        .bg(th.fill)
        .border(px(0.5))
        .border_color(th.surface_stroke);
    let n = rows.len();
    for (i, r) in rows.into_iter().enumerate() {
        card = card.child(r);
        if i + 1 < n {
            card = card.child(div().h(px(1.0)).bg(th.separator));
        }
    }
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(text(title, 13.0, th.dim).font_weight(FontWeight::SEMIBOLD))
        .child(card)
        .when_some(hint_text, |d, h| d.child(div().mx(px(2.0)).child(hint(h, th))))
}

/// A row (`.row`): min height 44, label 13/500 and its hint 12/400
/// (secondary, 2 px under), the control on the right, 16 px apart.
pub fn row(
    label: impl Into<SharedString>,
    hint_text: Option<SharedString>,
    th: &Theme,
    control: impl IntoElement,
) -> Div {
    div()
        .min_h(px(44.0))
        .py(px(6.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .child(
            div()
                .flex_1()
                // Long hints wrap instead of pushing the control out.
                .min_w_0()
                .flex()
                .flex_col()
                .child(text(label, 13.0, th.fg).font_weight(FontWeight::MEDIUM))
                .when_some(hint_text, |d, h| d.child(text(h, 12.0, th.dim).mt(px(2.0)))),
        )
        .child(control)
}

/// A slider row (`.slider`): a grid of 132 px | the track | 46 px, 12 px
/// apart, min height 44; label 13/500 with its hint 11/400, value 13
/// right-aligned (secondary).
pub fn slider_row(
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    hint_text: Option<SharedString>,
    th: &Theme,
    slider: impl IntoElement,
) -> Div {
    div()
        .min_h(px(44.0))
        .py(px(6.0))
        .flex()
        .items_center()
        .gap(px(12.0))
        .child(
            div()
                .w(px(132.0))
                .flex_none()
                .flex()
                .flex_col()
                .child(text(label, 13.0, th.fg).font_weight(FontWeight::MEDIUM))
                .when_some(hint_text, |d, h| d.child(text(h, 11.0, th.dim).line_height(relative(1.25)))),
        )
        .child(div().flex_1().min_w_0().child(slider))
        .child(
            div()
                .w(px(46.0))
                .flex_none()
                .flex()
                .justify_end()
                .child(text(value, 13.0, th.dim)),
        )
}

/// A sidebar entry (`.navItem`): `height` px, the glyph then the label,
/// `gap` apart; the one selected is an accent pill with white text (600).
pub fn nav_item(
    id: impl Into<ElementId>,
    icon_el: gpui::AnyElement,
    label: impl Into<SharedString>,
    selected: bool,
    (height, pad, gap, radius, size): (f32, f32, f32, f32, f32),
    th: &Theme,
) -> Stateful<Div> {
    let hover = th.hover;
    div()
        .id(id)
        .h(px(height))
        .px(px(pad))
        .rounded(px(radius))
        .flex()
        .items_center()
        .gap(px(gap))
        .cursor_pointer()
        .when(selected, |d| d.bg(th.accent))
        .when(!selected, |d| d.hover(move |s| s.bg(hover)))
        .child(icon_el)
        .child(
            text(label, size, if selected { WHITE } else { th.fg }).font_weight(if selected {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            }),
        )
}

/// The round close button of Settings (28 px, `--c-fill`, 12 px cross) and
/// the gallery (38 px, `--c-surface`, 14 px cross).
pub fn close_button(id: impl Into<ElementId>, size: f32, th: &Theme, f: impl Fn(&mut Window, &mut App) + 'static) -> Stateful<Div> {
    let (bg, cross, icon_name) = if size > 30.0 {
        (th.surface, 14.0, "close-thin")
    } else {
        (th.hover, 12.0, "close")
    };
    let hover = th.strong;
    div()
        .id(id)
        .size(px(size))
        .flex_none()
        .rounded_full()
        .bg(bg)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(glyph(icon_name, cross, th.dim))
        .on_click(move |_, window, cx| f(window, cx))
}

/// A clickable list row with a hover highlight.
pub fn list_row(id: impl Into<ElementId>, th: &Theme) -> Stateful<Div> {
    let hover = th.hover;
    div()
        .id(id)
        .min_h(px(40.0))
        .px(px(8.0))
        .rounded(px(10.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
}


/// An app's icon (AppIcon.tsx): the shell's icon once extracted, Windows'
/// logo for Start (34/46 of the lens), else the grey letter tile (40/46,
/// radius 22.5 %).
pub fn app_tile(path: &str, name: &str, size: f32) -> gpui::AnyElement {
    use gpui::IntoElement as _;
    if path == crate::backend::apps::START {
        return div()
            .size(px(size))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .child(picture("windows", size * 34.0 / 46.0))
            .into_any_element();
    }
    if let Some(image) = crate::backend::apps::icon(path) {
        return gpui::img(image).size(px(size)).flex_none().into_any_element();
    }
    let s = size * 40.0 / 46.0;
    let initial: String = name.trim().chars().next().map_or("?".into(), |c| c.to_uppercase().collect());
    div()
        .size(px(size))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .size(px(s))
                .rounded(px(s * 0.225))
                .bg(gpui::linear_gradient(
                    180.0,
                    gpui::linear_color_stop(rgb(0xa1a1a6), 0.0),
                    gpui::linear_color_stop(rgb(0x6e6e73), 1.0),
                ))
                .flex()
                .items_center()
                .justify_center()
                .child(strong(initial, size * 20.0 / 46.0, WHITE)),
        )
        .into_any_element()
}

/// A figure with its label under it.
pub fn stat(label: impl Into<SharedString>, value: impl Into<SharedString>, th: &Theme) -> Div {
    div()
        .flex_1()
        .p(px(10.0))
        .rounded(px(12.0))
        .bg(th.fill)
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(strong(value, 17.0, th.fg))
        .child(text(label, 11.0, th.dim))
}

pub fn progress(frac: f32, color: Hsla, th: &Theme) -> Div {
    div()
        .h(px(6.0))
        .w_full()
        .rounded_full()
        .bg(th.strong)
        .child(
            div()
                .h_full()
                .w(relative(frac.clamp(0.0, 1.0)))
                .rounded_full()
                .bg(color),
        )
}

// ------------------------------------------------------------ controls

type Callback<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

/// The switch (Gallery.module.css `.switch`): 38x22, 1 px padding, a white
/// 20 px knob; off `--c-fill-strong`, on the accent.
pub fn toggle(
    id: impl Into<ElementId>,
    on: bool,
    th: &Theme,
    f: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .w(px(38.0))
        .h(px(22.0))
        .p(px(1.0))
        .rounded_full()
        .bg(if on { th.accent } else { th.strong })
        .flex()
        .when(on, |d| d.justify_end())
        .cursor_pointer()
        .child(
            div()
                .size(px(20.0))
                .rounded_full()
                .bg(WHITE)
                .shadow(vec![gpui::BoxShadow {
                    color: hsla(0.0, 0.0, 0.0, 0.25),
                    offset: gpui::point(px(0.0), px(1.0)),
                    blur_radius: px(2.0),
                    spread_radius: px(0.0),
                    inset: false,
                }]),
        )
        .on_click(move |_, window, cx| f(!on, window, cx))
}

/// The segmented control (`.segmented`): 2 px padding, radius 9, `--c-field`;
/// segments 4/9 px of padding, radius 7, 12/500; the selected one 600 on a
/// raised pill.
pub fn segmented(
    id: &'static str,
    options: Vec<SharedString>,
    selected: Option<usize>,
    th: &Theme,
    f: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let f: Callback<usize> = Rc::new(f);
    let pill = if th.light { WHITE } else { hsla(0.0, 0.0, 1.0, 0.2) };
    div()
        .flex_none()
        .flex()
        .p(px(2.0))
        .rounded(px(9.0))
        .bg(th.field)
        .children(options.into_iter().enumerate().map(|(i, label)| {
            let f = f.clone();
            let on = selected == Some(i);
            div()
                .id((id, i))
                .px(px(9.0))
                .py(px(4.0))
                .rounded(px(7.0))
                .text_size(px(12.0))
                .text_color(th.fg)
                .font_weight(if on { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                .cursor_pointer()
                .when(on, |d| {
                    d.bg(pill).shadow(vec![gpui::BoxShadow {
                        color: hsla(0.0, 0.0, 0.0, 0.16),
                        offset: gpui::point(px(0.0), px(1.0)),
                        blur_radius: px(3.0),
                        spread_radius: px(0.0),
                    inset: false,
                    }])
                })
                .child(label)
                .on_click(move |_, window, cx| f(i, window, cx))
        }))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Btn {
    Primary,
    Secondary,
    Danger,
}

/// `.primary` / `.secondary`: 28 px high, 13 px of padding, a pill, 13/600.
pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    style: Btn,
    th: &Theme,
    f: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let (bg, fg) = match style {
        Btn::Primary => (th.accent, WHITE),
        Btn::Secondary => (th.hover, th.fg),
        Btn::Danger => (th.hover, th.red),
    };
    div()
        .id(id)
        .flex_none()
        .h(px(28.0))
        .px(px(13.0))
        .rounded_full()
        .bg(bg)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(fg)
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(|s| s.opacity(0.85))
        .child(label.into())
        .on_click(move |_, window, cx| f(window, cx))
}

/// A round icon button (media controls, close).
pub fn icon_button(
    id: impl Into<ElementId>,
    glyph: &'static str,
    size: f32,
    th: &Theme,
    f: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let hover = th.hover;
    div()
        .id(id)
        .flex_none()
        .size(px(size))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(icon(glyph, size * 0.42, th.fg))
        .on_click(move |_, window, cx| f(window, cx))
}

/// An accent swatch (`.swatch`): an 18 px circle; the selected one ringed.
pub fn swatch(
    id: impl Into<ElementId>,
    color: Hsla,
    selected: bool,
    th: &Theme,
    f: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .size(px(18.0))
        .rounded_full()
        .bg(color)
        .when(selected, |d| d.border_2().border_color(th.fg))
        .cursor_pointer()
        .hover(|s| s.opacity(0.85))
        .on_click(move |_, window, cx| f(window, cx))
}

#[derive(Clone, Copy, Debug)]
pub struct Range {
    pub min: f32,
    pub max: f32,
    pub step: f32,
    /// Double-click puts it back.
    pub default: f32,
}

thread_local! {
    /// The slider being dragged (one at a time).
    static DRAGGING: RefCell<Option<SharedString>> = const { RefCell::new(None) };
}

/// A slider: click or drag along it, double-click resets it. The drag keeps
/// going when the cursor leaves the track (window-level mouse events).
pub fn slider(
    id: impl Into<SharedString>,
    value: f32,
    range: Range,
    enabled: bool,
    th: &Theme,
    f: impl Fn(f32, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let id: SharedString = id.into();
    let f: Callback<f32> = Rc::new(f);
    let frac = ((value - range.min) / (range.max - range.min)).clamp(0.0, 1.0);
    let (on, track) = (if enabled { th.accent } else { th.faint }, th.strong);
    let ring = if th.light {
        hsla(0.0, 0.0, 0.0, 0.18)
    } else {
        hsla(0.0, 0.0, 0.0, 0.25)
    };
    canvas(
        |b, window, _| window.insert_hitbox(b, HitboxBehavior::Normal),
        move |b: Bounds<Pixels>, hitbox, window, _| {
            const KNOB: f32 = 9.0;
            let cy = b.center().y;
            let x0 = b.origin.x + px(KNOB);
            let w = (b.size.width - px(2.0 * KNOB)).max(px(1.0));
            let track_b = Bounds::new(point(x0, cy - px(2.0)), size(w, px(4.0)));
            window.paint_quad(fill(track_b, track).corner_radii(px(2.0)));
            window.paint_quad(
                fill(Bounds::new(track_b.origin, size(w * frac, px(4.0))), on)
                    .corner_radii(px(2.0)),
            );
            let kx = x0 + w * frac;
            let knob = |r: f32| Bounds::new(point(kx - px(r), cy - px(r)), size(px(2.0 * r), px(2.0 * r)));
            window.paint_quad(fill(knob(KNOB + 0.5), ring).corner_radii(px(KNOB + 0.5)));
            window.paint_quad(fill(knob(KNOB), WHITE).corner_radii(px(KNOB)));
            if !enabled {
                return;
            }
            let value_at = move |x: Pixels| {
                let t = (f32::from(x - x0) / f32::from(w)).clamp(0.0, 1.0);
                let v = range.min + t * (range.max - range.min);
                ((v / range.step).round() * range.step).clamp(range.min, range.max)
            };
            let dragging = {
                let id = id.clone();
                move || DRAGGING.with(|d| d.borrow().as_ref() == Some(&id))
            };
            {
                let (id, f) = (id.clone(), f.clone());
                window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble
                        || e.button != MouseButton::Left
                        || !hitbox.is_hovered(window)
                    {
                        return;
                    }
                    cx.stop_propagation();
                    if e.click_count >= 2 {
                        DRAGGING.with(|d| d.borrow_mut().take());
                        f(range.default, window, cx);
                    } else {
                        DRAGGING.with(|d| *d.borrow_mut() = Some(id.clone()));
                        f(value_at(e.position.x), window, cx);
                    }
                });
            }
            {
                let (dragging, f) = (dragging.clone(), f.clone());
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble
                        && e.pressed_button == Some(MouseButton::Left)
                        && dragging()
                    {
                        f(value_at(e.position.x), window, cx);
                    }
                });
            }
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, _| {
                if phase == DispatchPhase::Bubble && dragging() {
                    DRAGGING.with(|d| d.borrow_mut().take());
                }
            });
        },
    )
    .h(px(22.0))
    .w_full()
}
