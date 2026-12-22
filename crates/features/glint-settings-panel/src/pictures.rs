// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The drawings on the choice cards: a small screen with what the choice
//! gives.

use gpui::{
    Div, Hsla, ParentElement, Styled, div, hsla, linear_color_stop, linear_gradient,
    prelude::FluentBuilder as _, px, rgb,
};

use glint_settings::BarTheme;

const W: f32 = 92.0;
const H: f32 = 56.0;

/// A screen with its wallpaper.
fn screen() -> Div {
    div()
        .relative()
        .w(px(W))
        .h(px(H))
        // `INNER_R` less the card's border and padding.
        .rounded(px(4.0))
        .overflow_hidden()
        .bg(linear_gradient(
            160.0,
            linear_color_stop(rgb(0x4f8fbf), 0.0),
            linear_color_stop(rgb(0x233f66), 1.0),
        ))
}

fn glass() -> Hsla {
    hsla(0.0, 0.0, 1.0, 0.32)
}

fn dot(size: f32) -> Div {
    div()
        .size(px(size))
        .flex_none()
        .rounded(px(size * 0.28))
        .bg(hsla(0.0, 0.0, 1.0, 0.95))
}

/// A dock of `n` icons: `size` px each, `gap` apart, `pad` around.
fn dock(n: usize, size: f32, gap: f32, pad: f32) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(gap))
        .p(px(pad))
        .rounded(px(pad + size * 0.28))
        .bg(glass())
        .children((0..n).map(|_| dot(size)))
}

/// `what` against the bottom (or the top) of a screen, `off` from it.
fn at_edge(what: Div, top: bool, off: f32) -> Div {
    let holder = div()
        .absolute()
        .left_0()
        .w(px(W))
        .flex()
        .justify_center()
        .child(what);
    screen().child(if top {
        holder.top(px(off))
    } else {
        holder.bottom(px(off))
    })
}

pub(crate) fn bar_size(which: usize) -> Div {
    match which {
        0 => at_edge(dock(4, 6.0, 3.0, 2.0), false, 4.0),
        1 => at_edge(dock(4, 10.0, 4.0, 3.0), false, 4.0),
        _ => at_edge(
            dock(5, 10.0, 4.0, 3.0).w(px(W)).rounded(px(0.0)),
            false,
            0.0,
        ),
    }
}

/// A full-width bar: `align` 0 left, 1 middle, 2 right; the dots are apps,
/// the longer marks widgets.
pub(crate) fn full(align: usize, split: bool) -> Div {
    let apps = || div().flex().gap(px(2.0)).children((0..3).map(|_| dot(7.0)));
    let widgets = || {
        div().flex().gap(px(2.0)).children((0..2).map(|_| {
            div()
                .w(px(11.0))
                .h(px(7.0))
                .rounded(px(2.0))
                .bg(hsla(0.0, 0.0, 1.0, 0.45))
        }))
    };
    let bar = div()
        .flex()
        .items_center()
        .w(px(W))
        .h(px(15.0))
        .px(px(3.0))
        .gap(px(3.0))
        .bg(hsla(0.0, 0.0, 0.0, 0.45));
    let bar = match (split, align) {
        (true, 0) => bar.justify_between().child(apps()).child(widgets()),
        (true, 2) => bar.justify_between().child(widgets()).child(apps()),
        // The widgets to the right of apps in the middle of the screen.
        (true, _) => bar
            .justify_between()
            .child(div().w(px(25.0)))
            .child(apps())
            .child(widgets()),
        (false, 0) => bar.justify_start().child(apps()).child(widgets()),
        (false, 2) => bar.justify_end().child(apps()).child(widgets()),
        (false, _) => bar.justify_center().child(apps()).child(widgets()),
    };
    at_edge(bar, false, 0.0)
}

/// The dock's widgets, on tiles or not.
pub(crate) fn widgets(tiles: bool) -> Div {
    let tile = || {
        div()
            .w(px(30.0))
            .h(px(18.0))
            .rounded(px(5.0))
            .flex()
            .flex_col()
            .justify_center()
            .px(px(4.0))
            .gap(px(3.0))
            .when(tiles, |d| d.bg(hsla(0.0, 0.0, 1.0, 0.28)))
            .child(mark(rgb(0xffffff).into(), 16.0))
            .child(mark(hsla(0.0, 0.0, 1.0, 0.55), 22.0))
    };
    at_edge(
        div()
            .flex()
            .gap(px(3.0))
            .p(px(3.0))
            .rounded(px(9.0))
            .bg(hsla(0.0, 0.0, 0.0, 0.35))
            .child(tile())
            .child(tile()),
        false,
        16.0,
    )
}

pub(crate) fn spacing(which: usize) -> Div {
    let gap = [1.0, 4.0, 8.0][which.min(2)];
    at_edge(dock(4, 9.0, gap, 4.0), false, 18.0)
}

pub(crate) fn padding(which: usize) -> Div {
    let pad = [1.5, 4.0, 9.0][which.min(2)];
    at_edge(dock(4, 9.0, 3.0, pad), false, 14.0)
}

pub(crate) fn position(top: bool) -> Div {
    at_edge(dock(4, 8.0, 3.0, 3.0), top, 4.0)
}

/// The colours of a top bar's theme: its ground and what is drawn on it.
fn bar_colors(theme: BarTheme) -> (Hsla, Hsla) {
    match theme {
        BarTheme::Dark => (rgb(0x0b0d12).into(), rgb(0xf2f4f8).into()),
        BarTheme::White => (rgb(0xf7f7f9).into(), rgb(0x14161c).into()),
        BarTheme::Glass => (glass(), rgb(0xffffff).into()),
        BarTheme::Transparent => (hsla(0.0, 0.0, 0.0, 0.0), rgb(0xffffff).into()),
    }
}

fn mark(color: Hsla, width: f32) -> Div {
    div().w(px(width)).h(px(3.0)).rounded(px(1.5)).bg(color)
}

pub(crate) fn bar_background(theme: BarTheme) -> Div {
    let (ground, ink) = bar_colors(theme);
    screen().child(
        div()
            .absolute()
            .top_0()
            .left_0()
            .w(px(W))
            .h(px(12.0))
            .bg(ground)
            .px(px(5.0))
            .flex()
            .items_center()
            .justify_between()
            .child(mark(ink, 18.0))
            .child(mark(ink, 24.0)),
    )
}

pub(crate) fn drop_theme(theme: BarTheme) -> Div {
    let (ground, ink) = bar_colors(theme);
    screen().child(
        div()
            .absolute()
            .top_0()
            .left(px((W - 48.0) / 2.0))
            .w(px(48.0))
            .h(px(20.0))
            .rounded_b(px(9.0))
            .bg(ground)
            .flex()
            .items_center()
            .justify_center()
            .gap(px(4.0))
            .child(div().size(px(7.0)).rounded_full().bg(rgb(0xd97757)))
            .child(mark(ink, 18.0)),
    )
}

/// A mascot's card: the little one, `size` px, on the dock; none at 0.
pub(crate) fn mascot(size: f32) -> Div {
    let base = at_edge(dock(4, 8.0, 3.0, 3.0), false, 4.0);
    if size <= 0.0 {
        return base;
    }
    base.child(
        div()
            .absolute()
            .left(px((W - size) / 2.0))
            .bottom(px(18.0))
            .size(px(size))
            .rounded(px(size * 0.3))
            .bg(rgb(0xd97757)),
    )
}
