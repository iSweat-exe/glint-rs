// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Claude cost (small): today's cost.

use glint_i18n::t;
use glint_ui::{self as ui, Theme};
use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, px};

use glint_online::ai_usage;

/// claude-cost, small: label, value 15/800, the month.
pub(super) fn face(base: Div, th: &Theme) -> AnyElement {
    let u = ai_usage::claude();
    base.flex_col()
        .justify_center()
        .gap(px(3.0))
        .child(ui::text(t().common.today, 10.0, th.dim).font_weight(FontWeight::SEMIBOLD))
        .child(
            ui::text(format!("${:.2}", u.cost_today_usd), 15.0, th.fg)
                .font_weight(FontWeight::EXTRA_BOLD),
        )
        .child(ui::text(
            format!("${:.0} mo", u.cost_today_usd * 31.0),
            10.0,
            th.dim,
        ))
        .into_any_element()
}
