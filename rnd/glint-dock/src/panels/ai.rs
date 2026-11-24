//! AI usage panel (AiPanel.tsx): Claude's and Codex's limits, today's
//! tokens and cost.

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use super::{Ctx, PanelKind, duration, frame};
use crate::backend::ai_usage::{self, Usage};
use crate::strings::{fmt, t};
use crate::ui::{self, Theme};

pub struct Panel {
    ctx: Ctx,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self { ctx }
    }
}

fn block(name: &str, plan: Option<&str>, u: &Usage, th: &Theme) -> impl IntoElement {
    let p = &t().p;
    let limit = |label: &str, frac: f32, resets: String| {
        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(ui::text(label.to_string(), 12.0, th.fg))
                    .child(ui::text(format!("{:.0} %", frac * 100.0), 12.0, th.fg)),
            )
            .child(ui::progress(frac, th.accent, th))
            .child(ui::text(fmt(p.resets_in, &[&resets]), 10.5, th.dim))
    };
    div()
        .p(px(12.0))
        .rounded(px(14.0))
        .bg(th.fill)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .justify_between()
                .child(ui::strong(name.to_string(), 13.0, th.fg))
                .child(ui::text(plan.unwrap_or("").to_string(), 11.5, th.dim)),
        )
        .child(limit(p.five_hour, u.five_hour, duration(u.five_hour_resets_min)))
        .child(limit(p.weekly, u.weekly, format!("{} h", u.weekly_resets_h)))
        .child(
            div()
                .flex()
                .justify_between()
                .child(ui::text(
                    format!("{} {:.1} M", p.tokens_today, u.tokens_today as f32 / 1e6),
                    11.5,
                    th.dim,
                ))
                .child(ui::text(format!("{} ${:.2}", p.cost_today, u.cost_today_usd), 11.5, th.dim)),
        )
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let plan = match ai_usage::account() {
            ai_usage::Account::SignedIn { plan } => Some(plan),
            _ => None,
        };
        frame(PanelKind::Ai, &th)
            .child(block("Claude", plan, &ai_usage::claude(), &th))
            .child(block("Codex", Some("ChatGPT Plus"), &ai_usage::codex(), &th))
    }
}
