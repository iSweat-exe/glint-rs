// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! osu! panel (OsuPanel.tsx): the profile's figures and top plays; connecting
//! with the user's own OAuth application.

use gpui::{
    AppContext as _, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::{frame, kit};
use glint_host::{Ctx, PanelKind};
use glint_i18n::t;
use glint_online::accounts::{self, OSU_ID, OSU_SECRET};
use glint_platform::secrets;
use glint_ui::{self as ui, Btn, Field, Theme};

pub struct Panel {
    ctx: Ctx,
    user: Entity<Field>,
    id: Entity<Field>,
    secret: Entity<Field>,
    error: Option<String>,
}

impl Panel {
    pub fn new(ctx: Ctx, cx: &mut Context<Self>) -> Self {
        let x = &t().x;
        let name = ctx.settings.read(cx).v.osu_user.clone();
        Self {
            ctx,
            user: cx.new(|cx| {
                let mut f = Field::new(x.osu_user, cx);
                f.set_text(&name, cx);
                f
            }),
            id: cx.new(|cx| Field::new(x.osu_id, cx)),
            secret: cx.new(|cx| Field::new(x.osu_secret, cx).secret()),
            error: None,
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let text = |f: &Entity<Field>, cx: &Context<Self>| f.read(cx).text().trim().to_string();
        let (user, id, secret) = (
            text(&self.user, cx),
            text(&self.id, cx),
            text(&self.secret, cx),
        );
        if user.is_empty() || id.is_empty() || secret.is_empty() {
            return;
        }
        let stored = secrets::set(OSU_ID, &id).and_then(|()| secrets::set(OSU_SECRET, &secret));
        self.error = stored.err();
        self.secret.update(cx, |f, cx| f.set_text("", cx));
        self.ctx
            .settings
            .update(cx, |s, cx| s.set(cx, |v| v.osu_user = user));
        accounts::keys_changed();
        cx.notify();
    }

    fn form(&self, th: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let x = &t().x;
        let this = cx.entity().downgrade();
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(ui::empty("osu!", x.osu_why, th))
            .child(Field::boxed(&self.user, th, cx))
            .child(Field::boxed(&self.id, th, cx))
            .child(Field::boxed(&self.secret, th, cx))
            .child(div().flex().justify_end().child(ui::button(
                "osu-save",
                t().p.connect,
                Btn::Primary,
                th,
                move |_, cx| {
                    this.update(cx, |p, cx| p.save(cx)).ok();
                },
            )))
            .children(self.error.clone().map(|e| ui::text(e, 11.5, th.red)))
    }
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = &self.ctx.theme(cx);
        let (p, x) = (&t().p, &t().x);
        let f = frame(PanelKind::Osu, th).id("osu").overflow_y_scroll();
        if !accounts::osu_configured() {
            return f.child(self.form(th, cx));
        }
        let this = cx.entity().downgrade();
        let leave = div().flex().justify_center().child(kit::link(
            "osu-forget",
            x.disconnect,
            th.accent,
            th,
            move |_, cx| {
                secrets::delete(OSU_ID);
                secrets::delete(OSU_SECRET);
                accounts::keys_changed();
                this.update(cx, |_, cx| cx.notify()).ok();
            },
        ));
        let Some(o) = accounts::osu() else {
            let state = match accounts::osu_error() {
                Some(e) => format!("{} ({e})", x.failed),
                None => x.loading.into(),
            };
            return f.child(ui::hint(state, th)).child(leave);
        };
        let rank = |r: Option<u64>| r.map_or("—".into(), |r| format!("#{r}"));
        f.child(ui::text(o.user.clone(), 13.0, th.dim))
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(ui::stat(p.global_rank, rank(o.global_rank), th))
                    .child(ui::stat(p.country_rank, rank(o.country_rank), th))
                    .child(ui::stat("pp", format!("{:.0}", o.pp), th)),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(ui::stat(
                        p.accuracy,
                        format!("{:.2} %", o.accuracy * 100.0),
                        th,
                    ))
                    .child(ui::stat(p.play_count, o.play_count.to_string(), th)),
            )
            .child(ui::text(p.top_plays, 12.0, th.dim))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .children(o.top.iter().map(|s| {
                        div()
                            .p(px(8.0))
                            .rounded(px(10.0))
                            .bg(th.fill)
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                ui::text(s.map.clone(), 12.0, th.fg)
                                    .flex_1()
                                    .min_w_0()
                                    .truncate(),
                            )
                            .children((!s.mods.is_empty()).then(|| ui::badge(s.mods.clone(), th)))
                            .child(ui::text(
                                format!("{:.2} %", s.accuracy * 100.0),
                                11.0,
                                th.dim,
                            ))
                            .child(ui::strong(format!("{:.0}pp", s.pp), 12.0, th.fg))
                    })),
            )
            .child(leave)
    }
}
