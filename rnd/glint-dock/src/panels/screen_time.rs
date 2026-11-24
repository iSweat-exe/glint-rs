//! Screen time panel (ScreenTimePanel.tsx): today's total, by hour, by app.

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px, relative, rgb};

use super::{Ctx, PanelKind, duration, frame};
use crate::backend::screen_time;
use crate::strings::{fmt, t};
use crate::ui;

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
        let p = &t().p;
        let day = screen_time::today();
        let diff = day.total_min as i32 - day.yesterday_min as i32;
        let max_hour = *day.hours.iter().max().unwrap_or(&1).max(&1) as f32;
        let max_app = day.apps.first().map_or(1, |a| a.1).max(1) as f32;
        frame(PanelKind::ScreenTime, &th)
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(ui::text(p.today_total, 12.0, th.dim))
                            .child(ui::strong(duration(day.total_min), 28.0, th.fg)),
                    )
                    .child(ui::text(
                        fmt(
                            p.vs_yesterday,
                            &[&format!("{}{}", if diff >= 0 { "+" } else { "−" }, duration(diff.unsigned_abs()))],
                        ),
                        11.5,
                        th.dim,
                    )),
            )
            .child(
                div().h(px(70.0)).flex().items_end().gap(px(3.0)).children(day.hours.iter().map(|m| {
                    div()
                        .flex_1()
                        .h(relative((*m as f32 / max_hour).max(0.03)))
                        .rounded(px(2.0))
                        .bg(if *m > 0 { th.accent } else { th.strong })
                })),
            )
            .child(ui::text(p.most_used, 12.0, th.dim))
            .child(div().flex().flex_col().gap(px(8.0)).children(day.apps.iter().map(|(name, min, color)| {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .child(ui::text(*name, 12.0, th.fg))
                            .child(ui::text(duration(*min), 11.5, th.dim)),
                    )
                    .child(ui::progress(*min as f32 / max_app, rgb(*color).into(), &th))
            })))
    }
}
