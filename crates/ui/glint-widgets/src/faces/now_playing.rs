// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Now Playing (extra large).

use glint_i18n::t;
use glint_ui::{self as ui, Theme};
use gpui::{
    AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, div, linear_color_stop,
    linear_gradient, prelude::FluentBuilder as _, px, relative, rgb,
};

use glint_media::playback as media;

/// now-playing, extra large: art 48 (radius 11), title 12.5/650,
/// subtitle 10.5/500, progress 3 px, the soft play button (32 px).
pub(super) fn face(base: Div, th: &Theme) -> AnyElement {
    let np = media::now_playing();
    let (title, artist, art, frac, playing) = match &np {
        Some(n) => (
            n.title.to_string(),
            n.artist.to_string(),
            Some(n.artwork),
            n.position_s as f32 / n.duration_s.max(1) as f32,
            n.playing,
        ),
        None => (
            t().p.nothing_playing.to_string(),
            String::new(),
            None,
            0.0,
            false,
        ),
    };
    base.pl(px(8.0))
        .pr(px(10.0))
        .gap(px(10.0))
        .child(
            div()
                .size(px(48.0))
                .flex_none()
                .rounded(px(11.0))
                .map(|d| match art {
                    Some(c) => d.bg(linear_gradient(
                        135.0,
                        linear_color_stop(rgb(c), 0.0),
                        linear_color_stop(gpui::hsla(0.0, 0.0, 0.0, 0.6), 1.0),
                    )),
                    None => d.bg(th.strong),
                }),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    ui::text(title, 12.5, th.fg)
                        .font_weight(FontWeight(650.0))
                        .line_height(relative(1.15))
                        .truncate(),
                )
                .child(
                    ui::text(artist, 10.5, th.dim)
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(relative(1.15))
                        .truncate(),
                )
                .child(
                    div()
                        .mt(px(5.0))
                        .h(px(3.0))
                        .rounded(px(2.0))
                        .bg(th.strong)
                        .child(div().h_full().w(relative(frac)).rounded(px(2.0)).bg(th.fg)),
                ),
        )
        .child(
            div()
                .size(px(32.0))
                .flex_none()
                .rounded_full()
                .bg(th.hover)
                .flex()
                .items_center()
                .justify_center()
                .child(ui::glyph(
                    if playing { "pause" } else { "play" },
                    15.0,
                    th.fg,
                )),
        )
        .into_any_element()
}
