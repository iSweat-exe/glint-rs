// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! PostHog panel (PostHogPanel.tsx): the last 7 days; connecting with a
//! personal API key.

use gpui::{
    AppContext as _, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, px, relative,
};

use crate::{frame, kit};
use glint_host::{Ctx, PanelKind};
use glint_i18n::t;
use glint_online::accounts::{self, POSTHOG_KEY};
use glint_platform::secrets;
use glint_ui::{self as ui, Btn, Field, Theme};

pub struct Panel {
    ctx: Ctx,
    project: Entity<Field>,
    key: Entity<Field>,
    error: Option<String>,
}

impl Panel {
    pub fn new(ctx: Ctx, cx: &mut Context<Self>) -> Self {
        let x = &t().x;
        let project = ctx.settings.read(cx).v.posthog_project.clone();
        Self {
            ctx,
            project: cx.new(|cx| {
                let mut f = Field::new(x.posthog_project, cx);
                f.set_text(&project, cx);
                f
            }),
            key: cx.new(|cx| Field::new(x.posthog_key, cx).secret()),
            error: None,
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let project = self.project.read(cx).text().trim().to_string();
        let key = self.key.read(cx).text().trim().to_string();
        if project.is_empty() || key.is_empty() {
            return;
        }
        self.error = secrets::set(POSTHOG_KEY, &key).err();
        self.key.update(cx, |f, cx| f.set_text("", cx));
        self.ctx
            .settings
            .update(cx, |s, cx| s.set(cx, |v| v.posthog_project = project));
        accounts::keys_changed();
        cx.notify();
    }

    fn form(&self, th: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let x = &t().x;
        let this = cx.entity().downgrade();
        let settings = self.ctx.settings.clone();
        let eu = settings.read(cx).v.posthog_eu;
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(ui::empty("PostHog", x.posthog_why, th))
            .child(Field::boxed(&self.project, th, cx))
            .child(Field::boxed(&self.key, th, cx))
            .child(ui::row(
                x.posthog_eu,
                None,
                th,
                ui::toggle("posthog-eu", eu, th, move |on, _, cx| {
                    settings.update(cx, |s, cx| s.set(cx, |v| v.posthog_eu = on));
                }),
            ))
            .child(div().flex().justify_end().child(ui::button(
                "posthog-save",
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
        let f = frame(PanelKind::PostHog, th)
            .id("posthog")
            .overflow_y_scroll();
        if !accounts::posthog_configured() {
            return f.child(self.form(th, cx));
        }
        let this = cx.entity().downgrade();
        let leave = div().flex().justify_center().child(kit::link(
            "posthog-forget",
            x.disconnect,
            th.accent,
            th,
            move |_, cx| {
                secrets::delete(POSTHOG_KEY);
                accounts::keys_changed();
                this.update(cx, |_, cx| cx.notify()).ok();
            },
        ));
        let Some(a) = accounts::posthog() else {
            let state = match accounts::posthog_error() {
                Some(e) => format!("{} ({e})", x.failed),
                None => x.loading.into(),
            };
            return f.child(ui::hint(state, th)).child(leave);
        };
        let max = *a.last_7d.iter().max().unwrap_or(&1).max(&1) as f32;
        f.child(ui::text(a.project.clone(), 13.0, th.dim))
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(ui::stat(p.visitors, a.visitors.to_string(), th))
                    .child(ui::stat(p.pageviews, a.pageviews.to_string(), th))
                    .child(ui::stat(p.events, a.events.to_string(), th)),
            )
            .child(ui::text(p.last_7d, 12.0, th.dim))
            .child(
                div()
                    .h(px(110.0))
                    .flex_none()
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
                            .min_h(px(2.0))
                            .rounded(px(4.0))
                            .bg(th.accent)
                    })),
            )
            .child(leave)
    }
}
