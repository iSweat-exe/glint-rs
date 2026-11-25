// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Buttons.

use gpui::{
    App, Div, ElementId, FontWeight, Hsla, InteractiveElement, ParentElement, SharedString,
    Stateful, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use crate::theme::WHITE;
use crate::{Theme, glyph, icon};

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

/// The round close button of Settings (28 px, `--c-fill`, 12 px cross) and
/// the gallery (38 px, `--c-surface`, 14 px cross).
pub fn close_button(
    id: impl Into<ElementId>,
    size: f32,
    th: &Theme,
    f: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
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
