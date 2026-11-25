// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Now Playing (extra large).

use glint_i18n::t;
use glint_ui::{self as ui, Fit, Photo, Theme, zoomed, zpx};
use gpui::{
    AnyElement, Div, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, relative,
};

use glint_media::playback::{self as media, Control};

/// now-playing, extra large: art 48 (radius 11), title 12.5/650,
/// subtitle 10.5/500, progress 3 px, the soft play button (32 px).
/// `live`: its button works (not in the edit mode).
pub(super) fn face(base: Div, live: bool, th: &Theme) -> AnyElement {
    let now = media::media().and_then(|m| m.playing.clone());
    let (title, artist) = match &now {
        Some(n) => (n.title.clone(), n.artist.clone()),
        None => (t().p.nothing_playing.to_string(), String::new()),
    };
    let frac = now
        .as_ref()
        .map_or(0.0, |n| n.position_s() as f32 / n.duration_s.max(1) as f32);
    let playing = now.as_ref().is_some_and(|n| n.playing);
    let art = now.as_ref().and_then(|n| n.artwork.clone());
    let there = now.is_some();
    base.pl(zpx(8.0))
        .pr(zpx(10.0))
        .gap(zpx(10.0))
        .child(
            div()
                .size(zpx(48.0))
                .flex_none()
                .rounded(zpx(11.0))
                .relative()
                .bg(th.strong)
                .when_some(art, |d, file| {
                    d.child(ui::photo(Photo::Bytes(file), Fit::Cover, zoomed(11.0)))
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
                        .mt(zpx(5.0))
                        .h(zpx(3.0))
                        .rounded(zpx(2.0))
                        .bg(th.strong)
                        .child(
                            div()
                                .h_full()
                                .w(relative(frac.clamp(0.0, 1.0)))
                                .rounded(zpx(2.0))
                                .bg(th.fg),
                        ),
                ),
        )
        .child(
            div()
                .id("bar-play")
                .size(zpx(32.0))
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
                ))
                .when(there && live, |d| {
                    d.cursor_pointer().on_click(|_, _, cx| {
                        cx.stop_propagation();
                        media::control(Control::PlayPause);
                    })
                }),
        )
        .into_any_element()
}
