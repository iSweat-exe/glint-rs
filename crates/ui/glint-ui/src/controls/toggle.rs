// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The switch.

use gpui::{
    App, Div, ElementId, InteractiveElement, ParentElement, Stateful, StatefulInteractiveElement,
    Styled, Window, div, hsla, px,
};

use crate::theme::WHITE;
use crate::{Theme, motion};

/// The switch (Gallery.module.css `.switch`): 38x22, 1 px padding, a white
/// 20 px knob; off `--c-fill-strong`, on the accent.
pub fn toggle(
    id: impl Into<ElementId>,
    on: bool,
    th: &Theme,
    f: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let (off, accent) = (th.strong, th.accent);
    div()
        .id(id)
        .flex_none()
        .w(px(38.0))
        .h(px(22.0))
        .cursor_pointer()
        .child(motion::glide(
            "knob",
            f32::from(u8::from(on)),
            motion::QUICK,
            move |v| {
                div()
                    .size_full()
                    .p(px(1.0))
                    .rounded_full()
                    .bg(motion::mix(off, accent, v))
                    .child(
                        div()
                            .ml(px(16.0 * v))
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
            },
        ))
        .on_click(move |_, window, cx| f(!on, window, cx))
}
