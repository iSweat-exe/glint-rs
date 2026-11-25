// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Claude usage (large): the 5-hour session.

use glint_i18n::duration;
use glint_ui::{self as ui, Theme, zpx};
use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, div, relative};

use crate::CLAUDE_APP;
use crate::metrics::APP_ICON;
use glint_online::ai_usage;
use glint_platform::time::unix_ms;

/// usage.module.css, compact: logo 46, label 11/700, detail 9/500,
/// value 15.5/750, bar 6 px.
pub(super) fn face(base: Div, th: &Theme) -> AnyElement {
    let usage = ai_usage::usage();
    let claude = usage.as_ref().and_then(|u| u.claude.as_ref());
    let window = claude.and_then(|c| Some(&c.limits.as_ref()?.five_hour));
    // Without the plan's limit: of the biggest session of the last two weeks.
    let used = match (window, claude) {
        (Some(w), _) => Some(w.used),
        (None, Some(c)) if c.session_peak > 0 => {
            Some((c.session as f64 / c.session_peak as f64) as f32)
        }
        _ => None,
    };
    let resets = match (window, claude) {
        (Some(w), _) => w.resets_min(),
        (None, Some(c)) => c
            .session_resets
            .map(|at| ((at - unix_ms()).max(0) / 60_000) as u32),
        _ => None,
    };
    let frac = used.unwrap_or(0.0);
    let bar = if frac >= 0.9 {
        th.red
    } else if frac >= 0.75 {
        th.orange
    } else {
        th.green
    };
    base.pl(zpx(9.0))
        .pr(zpx(13.0))
        .gap(zpx(12.0))
        .child(
            div()
                .rounded(zpx(12.0))
                .overflow_hidden()
                .child(ui::app_tile(CLAUDE_APP, "Claude", APP_ICON)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(zpx(3.0))
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .justify_between()
                        .child(ui::text("Session", 11.0, th.fg).font_weight(FontWeight::BOLD))
                        .child(
                            ui::text(resets.map_or(String::new(), duration), 9.0, th.dim)
                                .font_weight(FontWeight::MEDIUM),
                        ),
                )
                .child(
                    ui::text(
                        used.map_or("—".into(), |u| format!("{:.0}%", u * 100.0)),
                        15.5,
                        th.fg,
                    )
                    .font_weight(FontWeight(750.0)),
                )
                .child(
                    div().h(zpx(6.0)).rounded(zpx(3.0)).bg(th.strong).child(
                        div()
                            .h_full()
                            .w(relative(frac.clamp(0.0, 1.0)))
                            .rounded(zpx(3.0))
                            .bg(bar),
                    ),
                ),
        )
        .into_any_element()
}
