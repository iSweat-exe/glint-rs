// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What the panels share (panels.module.css): their frame, cards, bars,
//! links and the charts' tooltip.

use gpui::{
    Anchor, App, BoxShadow, Div, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, Pixels, Point, SharedString, Stateful, StatefulInteractiveElement, Styled,
    Window, anchored, deferred, div, hsla, point, prelude::FluentBuilder as _, px, relative,
};

use glint_ui::{self as ui, Theme, Type, line, motion, tracked};

/// A panel without a title bar: tabular digits everywhere.
pub fn panel(th: &Theme) -> Div {
    let mut d = div().size_full().text_color(th.fg);
    d.text_style().font_features = Some(ui::tabular());
    d
}

/// `.card`: a label, a value (17/700), and what goes under it.
pub fn card(label: &str, value: impl IntoElement, th: &Theme) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .px(px(12.0))
        .py(px(10.0))
        .rounded(px(12.0))
        .bg(th.card)
        .child(line(label.to_string(), 11.0, 600.0, th.dim).truncate())
        .child(value)
}

/// A card's value.
pub fn value(s: &str, color: Hsla, window: &Window) -> impl IntoElement + use<> {
    tracked(s, Type::new(17.0, 700.0, -0.01), color, window)
}

/// `.factGrid div`: a label and its value (15/700), with a smaller `note`.
pub fn fact(label: &str, value: String, note: Option<String>, th: &Theme) -> Div {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .px(px(11.0))
        .py(px(10.0))
        .rounded(px(12.0))
        .bg(th.card)
        .child(line(label.to_string(), 11.0, 600.0, th.dim))
        .child(
            div()
                .flex()
                .child(line(value, 15.0, 700.0, th.fg))
                .when_some(note, |d, n| {
                    d.child(
                        line(n, 11.0, 600.0, th.dim)
                            .mt(px(ui::baseline(15.0) - ui::baseline(11.0))),
                    )
                }),
        )
}

/// A bar filled to `frac`, `h` px high.
pub fn bar(id: impl Into<ElementId>, frac: f32, h: f32, color: Hsla, th: &Theme) -> Div {
    let r = px(h / 2.0);
    div().h(px(h)).rounded(r).bg(th.hover).child(
        motion::glide(id, frac.clamp(0.0, 1.0), motion::SOFT, move |v| {
            div().h_full().w(relative(v)).rounded(r).bg(color)
        })
        .gauge(),
    )
}

/// A borderless button: coloured text, a pill under the cursor.
pub fn link(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    color: Hsla,
    th: &Theme,
    f: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let hover = th.hover;
    div()
        .id(id)
        .flex_none()
        .px(px(9.0))
        .py(px(3.0))
        .rounded_full()
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(line(label, 12.0, 600.0, color))
        .on_click(move |_, window, cx| f(window, cx))
}

/// `.liveDot`: a green dot in its halo.
pub fn live_dot(th: &Theme) -> Div {
    let dot = |r: f32, c: Hsla| {
        div()
            .absolute()
            .left(px(3.5 - r))
            .top(px(3.5 - r))
            .size(px(2.0 * r))
            .rounded_full()
            .bg(c)
    };
    div()
        .relative()
        .flex_none()
        .size(px(7.0))
        .child(dot(6.5, th.green.opacity(0.25)))
        .child(dot(3.5, th.green))
}

/// ChartTip.tsx: a tooltip beside the pointer, over everything.
pub fn tip<E: IntoElement>(
    at: Point<Pixels>,
    content: E,
    th: &Theme,
    window: &Window,
) -> impl IntoElement + use<E> {
    let flip = at.x > window.viewport_size().width - px(170.0);
    let shadow = BoxShadow {
        color: hsla(0.0, 0.0, 0.0, 0.28),
        offset: point(px(0.0), px(8.0)),
        blur_radius: px(28.0),
        spread_radius: px(0.0),
        inset: false,
    };
    deferred(
        anchored()
            .anchor(if flip {
                Anchor::BottomRight
            } else {
                Anchor::BottomLeft
            })
            .position(at + point(px(if flip { -12.0 } else { 14.0 }), px(-12.0)))
            .snap_to_window()
            .child(
                div()
                    .px(px(12.0))
                    .py(px(9.0))
                    .rounded(px(14.0))
                    .bg(th.popover)
                    .border(px(0.5))
                    .border_color(th.fg.opacity(0.12))
                    .shadow(vec![shadow])
                    .font_weight(FontWeight::MEDIUM)
                    .child(content),
            ),
    )
}

/// TipText: a dim title over the value.
pub fn tip_text(title: String, value: &str, th: &Theme, window: &Window) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(line(title, 11.0, 500.0, th.dim))
        .child(tracked(
            value,
            Type::new(15.0, 700.0, -0.025),
            th.fg,
            window,
        ))
}

/// Where the pointer is over a chart: which sample, and the pointer's place
/// (none when it left).
pub type OverChart = std::rc::Rc<dyn Fn(Option<(usize, Point<Pixels>)>, &mut App)>;

/// A sparkline (Sparkline.tsx) that says which sample the pointer is over.
pub fn spark(
    id: &'static str,
    values: &[f32],
    w: f32,
    h: f32,
    max: f32,
    color: Hsla,
    over: OverChart,
) -> Stateful<Div> {
    let leave = over.clone();
    div()
        .id(id)
        .relative()
        .flex_none()
        .w(glint_ui::zpx(w))
        .h(glint_ui::zpx(h))
        .on_hover(move |hovered, _, cx| {
            if !*hovered {
                leave(None, cx);
            }
        })
        .child(glint_widgets::kit::sparkline(
            values, w, h, max, color, false,
        ))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .children((0..values.len()).map(|i| {
                    let over = over.clone();
                    div()
                        .id((id, i))
                        .h_full()
                        .flex_1()
                        .on_mouse_move(move |e, _, cx| over(Some((i, e.position)), cx))
                })),
        )
}
