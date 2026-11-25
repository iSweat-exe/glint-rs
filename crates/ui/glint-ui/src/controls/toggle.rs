// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The switch.

use gpui::{
    App, Div, ElementId, InteractiveElement, ParentElement, Stateful, StatefulInteractiveElement,
    Styled, Window, div, hsla, prelude::FluentBuilder as _, px,
};

use crate::Theme;
use crate::theme::WHITE;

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
