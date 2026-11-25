// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! App Usage (large): the time spent in apps today.

use glint_i18n::{duration, t};
use glint_ui::{self as ui, Theme, zpx};
use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, div, relative};

use glint_system::screen_time;

/// screen-time: watch 24x34, label 12/700, value 23/700, chart.
pub(super) fn face(base: Div, th: &Theme) -> AnyElement {
    let day = screen_time::days()
        .map(|h| h.today().clone())
        .unwrap_or_default();
    let hours = day.hour_seconds();
    let max = (*hours.iter().max().unwrap_or(&1)).max(1) as f32;
    let accent = th.accent;
    base.pl(zpx(13.0))
        .pr(zpx(12.0))
        .gap(zpx(11.0))
        .child(
            gpui::img(gpui::SharedString::from("icons/watch.svg"))
                .w(zpx(24.0))
                .h(zpx(34.0))
                .flex_none(),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .child(ui::text(t().app_usage, 12.0, th.dim).font_weight(FontWeight::BOLD))
                .child(
                    ui::text(duration(day.total_min()), 23.0, th.fg)
                        .font_weight(FontWeight::BOLD)
                        .line_height(relative(1.05)),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w(zpx(40.0))
                .h(zpx(30.0))
                .relative()
                .flex()
                .items_end()
                .gap(zpx(1.0))
                .child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .w_full()
                        .h(zpx(1.0))
                        .bg(th.strong),
                )
                .children(hours.into_iter().map(move |m| {
                    div()
                        .w(zpx(2.0))
                        .h(relative((m as f32 / max).max(0.08)))
                        .rounded(zpx(1.0))
                        .bg(if m > 0 {
                            accent
                        } else {
                            gpui::transparent_black()
                        })
                })),
        )
        .into_any_element()
}
