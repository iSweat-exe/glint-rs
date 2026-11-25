// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Claude usage (large): the 5-hour session.

use glint_i18n::duration;
use glint_ui::{self as ui, Theme};
use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, div, px, relative};

use crate::CLAUDE_APP;
use crate::metrics::APP_ICON;
use glint_online::ai_usage;

/// usage.module.css, compact: logo 46, label 11/700, detail 9/500,
/// value 15.5/750, bar 6 px.
pub(super) fn face(base: Div, th: &Theme) -> AnyElement {
    let u = ai_usage::claude();
    let bar = if u.five_hour >= 0.9 {
        th.red
    } else if u.five_hour >= 0.75 {
        th.orange
    } else {
        th.green
    };
    base.pl(px(9.0))
        .pr(px(13.0))
        .gap(px(12.0))
        .child(
            div()
                .rounded(px(12.0))
                .overflow_hidden()
                .child(ui::app_tile(CLAUDE_APP, "Claude", APP_ICON)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .justify_between()
                        .child(ui::text("Session", 11.0, th.fg).font_weight(FontWeight::BOLD))
                        .child(
                            ui::text(duration(u.five_hour_resets_min), 9.0, th.dim)
                                .font_weight(FontWeight::MEDIUM),
                        ),
                )
                .child(
                    ui::text(format!("{:.0}%", u.five_hour * 100.0), 15.5, th.fg)
                        .font_weight(FontWeight(750.0)),
                )
                .child(
                    div().h(px(6.0)).rounded(px(3.0)).bg(th.strong).child(
                        div()
                            .h_full()
                            .w(relative(u.five_hour.clamp(0.0, 1.0)))
                            .rounded(px(3.0))
                            .bg(bar),
                    ),
                ),
        )
        .into_any_element()
}
