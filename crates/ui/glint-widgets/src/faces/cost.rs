// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Claude cost (small): today's cost.

use glint_i18n::t;
use glint_ui::{self as ui, Theme, zpx};
use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled};

use glint_online::ai_usage;

/// claude-cost, small: label, value 15/800, the month.
pub(super) fn face(base: Div, th: &Theme) -> AnyElement {
    let usage = ai_usage::usage();
    let cost = usage.as_ref().and_then(|u| Some(&u.claude.as_ref()?.cost));
    let money = |v: Option<f32>| match v {
        Some(v) if v >= 1000.0 => format!("${:.1}K", v / 1000.0),
        Some(v) if v >= 100.0 => format!("${v:.0}"),
        Some(v) => format!("${v:.2}"),
        None => "—".into(),
    };
    base.flex_col()
        .justify_center()
        .gap(zpx(3.0))
        .child(ui::text(t().common.today, 10.0, th.dim).font_weight(FontWeight::SEMIBOLD))
        .child(
            ui::text(money(cost.map(|c| c.today)), 15.0, th.fg).font_weight(FontWeight::EXTRA_BOLD),
        )
        .child(ui::text(
            cost.map_or(String::new(), |c| format!("{} mo", money(Some(c.month)))),
            10.0,
            th.dim,
        ))
        .into_any_element()
}
