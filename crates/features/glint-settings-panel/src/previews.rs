// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The small pictures on the cards, and slider ranges.

use gpui::{
    IntoElement, ParentElement, Styled, div, hsla, linear_color_stop, linear_gradient, px, rgb,
};

use glint_settings::{DockStyle, Preset};
use glint_ui::{Range, Theme};

pub(super) fn range(min: f32, max: f32, step: f32, default: f32) -> Range {
    Range {
        min,
        max,
        step,
        default,
    }
}

/// The small picture on a theme card (`.thumb`): 86 px wide (a 5-column
/// grid of the page), aspect 1.45, radius 12, three 15 px dots.
pub(super) fn style_preview(style: DockStyle) -> impl IntoElement {
    let (bg, dot) = match style {
        DockStyle::White => (
            linear_gradient(
                180.0,
                linear_color_stop(rgb(0xffffff), 0.0),
                linear_color_stop(rgb(0xf0f0f3), 1.0),
            ),
            hsla(0.0, 0.0, 0.0, 0.08),
        ),
        DockStyle::Black => (
            linear_gradient(
                180.0,
                linear_color_stop(rgb(0x2b2b2e), 0.0),
                linear_color_stop(rgb(0x141416), 1.0),
            ),
            hsla(0.0, 0.0, 1.0, 0.16),
        ),
        DockStyle::Clear => (
            linear_gradient(
                160.0,
                linear_color_stop(rgb(0x4f8fbf), 0.0),
                linear_color_stop(rgb(0x2c5a8a), 1.0),
            ),
            hsla(0.0, 0.0, 1.0, 0.30),
        ),
    };
    div()
        .w(px(86.0))
        .h(px(86.0 / 1.45))
        .rounded(px(12.0))
        .bg(bg)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(5.0))
        .children((0..3).map(move |_| div().size(px(15.0)).rounded(px(4.5)).bg(dot)))
}

/// A layout's picture (`.presetArt`): a small dock on a card. `W` a
/// widget, `a` an app, `|` a separator.
pub(super) fn preset_preview(p: Preset, th: &Theme) -> impl IntoElement {
    let blocks = match p {
        Preset::Classic => "aaaa",
        Preset::Essentials => "Waaa|WW",
        Preset::Focus => "WWaaa|W",
        Preset::Developer => "Waa|WWW",
        Preset::Music => "Waaa|WW",
        Preset::Monitor => "aa|WWWWW",
    };
    let (accent, grey, line) = (th.accent.opacity(0.7), th.strong, th.line);
    div()
        .w_full()
        .h(px(58.0))
        .px(px(10.0))
        .rounded(px(12.0))
        .bg(th.fill)
        .border(px(0.5))
        .border_color(th.surface_stroke)
        .flex()
        .items_center()
        .child(
            div()
                .w_full()
                .h(px(22.0))
                .py(px(3.0))
                .px(px(4.0))
                .rounded(px(7.0))
                .bg(th.surface)
                .flex()
                .items_center()
                .justify_center()
                .gap(px(2.0))
                .children(blocks.chars().map(move |c| {
                    match c {
                        'W' => div()
                            .flex_1()
                            .max_w(px(34.0))
                            .h_full()
                            .rounded(px(3.5))
                            .bg(accent),
                        'a' => div().size(px(11.0)).flex_none().rounded(px(3.0)).bg(grey),
                        _ => div().w(px(1.0)).h(gpui::relative(0.7)).bg(line),
                    }
                })),
        )
}
