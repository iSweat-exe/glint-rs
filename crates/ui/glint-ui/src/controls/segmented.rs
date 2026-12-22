// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The segmented control.

use std::rc::Rc;

use gpui::{
    App, Div, FontWeight, InteractiveElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, hsla, px,
};

use super::Callback;
use crate::theme::WHITE;
use crate::{Theme, motion};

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
    let pill = if th.light {
        WHITE
    } else {
        hsla(0.0, 0.0, 1.0, 0.2)
    };
    let places = motion::Places::default();
    let highlight = motion::Highlight {
        radius: 7.0,
        fill: pill,
        border: None,
        shadow: Some(gpui::BoxShadow {
            color: hsla(0.0, 0.0, 0.0, 0.16),
            offset: gpui::point(px(0.0), px(1.0)),
            blur_radius: px(3.0),
            spread_radius: px(0.0),
            inset: false,
        }),
    };
    div()
        .relative()
        .flex_none()
        .flex()
        .p(px(2.0))
        .rounded(px(9.0))
        .bg(th.field)
        .child(motion::chosen(
            (id, usize::MAX),
            &places,
            selected,
            highlight,
        ))
        .children(options.into_iter().enumerate().map(move |(i, label)| {
            let f = f.clone();
            let on = selected == Some(i);
            div()
                .id((id, i))
                .relative()
                .child(motion::place(&places, i))
                .px(px(9.0))
                .py(px(4.0))
                .rounded(px(7.0))
                .text_size(px(12.0))
                .text_color(th.fg)
                .font_weight(if on {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .cursor_pointer()
                .child(label)
                .on_click(move |_, window, cx| f(i, window, cx))
        }))
}
