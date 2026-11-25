// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! osu! panel (OsuPanel.tsx): the profile's figures and top plays.

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::frame;
use glint_host::{Ctx, PanelKind};
use glint_i18n::t;
use glint_online::accounts as online;
use glint_ui as ui;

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
        let o = online::osu();
        frame(PanelKind::Osu, &th)
            .child(ui::text(o.user, 13.0, th.dim))
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(ui::stat(p.global_rank, format!("#{}", o.global_rank), &th))
                    .child(ui::stat(
                        p.country_rank,
                        format!("#{}", o.country_rank),
                        &th,
                    ))
                    .child(ui::stat("pp", format!("{:.0}", o.pp), &th)),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(ui::stat(
                        p.accuracy,
                        format!("{:.2} %", o.accuracy * 100.0),
                        &th,
                    ))
                    .child(ui::stat(p.play_count, o.play_count.to_string(), &th)),
            )
            .child(ui::text(p.top_plays, 12.0, th.dim))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .children(o.top.into_iter().map(|(map, mods, pp, acc)| {
                        div()
                            .p(px(8.0))
                            .rounded(px(10.0))
                            .bg(th.fill)
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(ui::text(map, 12.0, th.fg).flex_1().truncate())
                            .children((!mods.is_empty()).then(|| ui::badge(mods, &th)))
                            .child(ui::text(format!("{:.2} %", acc * 100.0), 11.0, th.dim))
                            .child(ui::strong(format!("{pp:.0}pp"), 12.0, th.fg))
                    })),
            )
    }
}
