// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Sections, rows and other arrangements of controls.

use gpui::{
    Div, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement, SharedString,
    Stateful, Styled, div, prelude::FluentBuilder as _, px, relative,
};

use crate::theme::WHITE;
use crate::{Theme, hint, strong, text};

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
        .when_some(hint_text, |d, h| {
            d.child(div().mx(px(2.0)).child(hint(h, th)))
        })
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
                .when_some(hint_text, |d, h| {
                    d.child(text(h, 11.0, th.dim).line_height(relative(1.25)))
                }),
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
