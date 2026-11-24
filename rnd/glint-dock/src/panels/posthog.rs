//! PostHog panel (PostHogPanel.tsx): today's figures and the last 7 days.

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px, relative};

use super::{Ctx, PanelKind, frame};
use crate::backend::online;
use crate::strings::t;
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
        let a = online::posthog();
        let max = *a.last_7d.iter().max().unwrap_or(&1).max(&1) as f32;
        frame(PanelKind::PostHog, &th)
            .child(ui::text(a.project, 13.0, th.dim))
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(ui::stat(p.visitors, a.visitors.to_string(), &th))
                    .child(ui::stat(p.pageviews, a.pageviews.to_string(), &th))
                    .child(ui::stat(p.events, a.events.to_string(), &th)),
            )
            .child(ui::text(p.last_7d, 12.0, th.dim))
            .child(
                div()
                    .h(px(110.0))
                    .p(px(10.0))
                    .rounded(px(12.0))
                    .bg(th.fill)
                    .flex()
                    .items_end()
                    .gap(px(8.0))
                    .children(a.last_7d.iter().map(|v| {
                        div()
                            .flex_1()
                            .h(relative(*v as f32 / max))
                            .rounded(px(4.0))
                            .bg(th.accent)
                    })),
            )
    }
}
