//! Clock panel (ClockPanel.tsx): the time large, and world clocks.

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use super::{Ctx, PanelKind, frame, local_now};
use crate::strings::t;
use crate::ui;

/// The Tauri panel's defaults (city, UTC offset in hours, mock).
/// TODO(port): real time zones (Windows' `GetTimeZoneInformationForYear`).
const WORLD: [(&str, i32); 3] = [("New York", -5), ("London", 0), ("Tokyo", 9)];
/// Local UTC offset of the mock (Paris, winter).
const LOCAL: i32 = 1;

pub struct Panel {
    ctx: Ctx,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self { ctx }
    }
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let (y, mo, d, wd, h, mi) = local_now();
        let c = &t().common;
        frame(PanelKind::Clock, &th)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .py(px(8.0))
                    .child(ui::strong(format!("{h:02}:{mi:02}"), 48.0, th.fg))
                    .child(ui::text(
                        format!("{} {d} {} {y}", c.weekdays[wd as usize], c.months[mo as usize - 1]),
                        13.0,
                        th.dim,
                    )),
            )
            .child(ui::text(t().p.world_clocks, 12.0, th.dim))
            .child(div().flex().flex_col().gap(px(6.0)).children(WORLD.iter().map(|(city, off)| {
                let diff = off - LOCAL;
                let mins = (h as i32 * 60 + mi as i32 + diff * 60).rem_euclid(24 * 60);
                div()
                    .p(px(10.0))
                    .rounded(px(12.0))
                    .bg(th.fill)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(ui::text(*city, 13.0, th.fg))
                            .child(ui::text(format!("{diff:+} h"), 11.0, th.dim)),
                    )
                    .child(ui::strong(format!("{:02}:{:02}", mins / 60, mins % 60), 18.0, th.fg))
            })))
    }
}
