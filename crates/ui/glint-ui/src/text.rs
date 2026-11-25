// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Text, icons and badges.

use gpui::{Div, FontWeight, Hsla, ParentElement, SharedString, Styled, div, px, relative};

use crate::{Theme, zpx};

pub const ICON_FONT: &str = "Segoe MDL2 Assets";

/// Inter, bundled (assets/fonts, as the Tauri app bundles Inter Variable).
pub const FONT: &str = "Inter";

pub fn icon(glyph: &'static str, size: f32, color: Hsla) -> Div {
    div()
        .font_family(ICON_FONT)
        .text_size(zpx(size))
        .text_color(color)
        .child(glyph)
}

/// An icon of `assets/icons`, tinted `color` (monochrome icons).
pub fn glyph(name: &str, size: f32, color: Hsla) -> gpui::Svg {
    gpui::svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(zpx(size))
        .flex_none()
        .text_color(color)
}

/// An icon of `assets/icons` in its own colours (gradient tiles, logos).
pub fn picture(name: &str, size: f32) -> gpui::Img {
    gpui::img(SharedString::from(format!("icons/{name}.svg")))
        .size(zpx(size))
        .flex_none()
}

pub fn text(s: impl Into<SharedString>, size: f32, color: Hsla) -> Div {
    div().text_size(zpx(size)).text_color(color).child(s.into())
}

pub fn strong(s: impl Into<SharedString>, size: f32, color: Hsla) -> Div {
    text(s, size, color).font_weight(FontWeight::SEMIBOLD)
}

/// SettingsPanel.module.css `.hint`: 12 px, line height 1.4, secondary.
pub fn hint(s: impl Into<SharedString>, th: &Theme) -> Div {
    text(s, 12.0, th.dim).line_height(relative(1.4))
}

/// A panel's title.
pub fn panel_header(title: impl Into<SharedString>, th: &Theme) -> Div {
    div()
        .flex()
        .justify_center()
        .py(px(2.0))
        .child(strong(title, 13.0, th.fg))
}

/// What a panel shows when it has nothing to: what is missing, and why.
pub fn empty(title: impl Into<SharedString>, why: impl Into<SharedString>, th: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .px(px(16.0))
        .py(px(18.0))
        .child(strong(title, 14.0, th.fg).text_center())
        .child(hint(why, th).text_center())
}

pub fn badge(s: impl Into<SharedString>, th: &Theme) -> Div {
    div()
        .px(px(7.0))
        .py(px(2.0))
        .rounded(px(6.0))
        .bg(th.fill)
        .child(text(s, 10.5, th.dim))
}
