// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Smart home panel (HomePanel.tsx): Home Assistant's devices with their
//! switches, and its connection.

use gpui::{
    AppContext as _, Context, Div, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use crate::frame;
use glint_home::{self as home, Attempt, Device, Kind};
use glint_host::{Ctx, PanelKind};
use glint_i18n::{percent, t};
use glint_ui::{self as ui, Btn, Field, Range, Theme};

pub struct Panel {
    ctx: Ctx,
    address: Entity<Field>,
    token: Entity<Field>,
}

impl Panel {
    pub fn new(ctx: Ctx, cx: &mut Context<Self>) -> Self {
        let x = &t().x;
        Self {
            ctx,
            address: cx.new(|cx| Field::new(x.home_address, cx)),
            token: cx.new(|cx| Field::new(x.home_token, cx).secret()),
        }
    }

    fn form(&self, th: &Theme, cx: &mut Context<Self>) -> Div {
        let x = &t().x;
        let (address, token) = (self.address.clone(), self.token.clone());
        let state = match home::attempt() {
            Attempt::None => None,
            Attempt::Trying => Some(ui::hint(x.home_connecting, th)),
            Attempt::Failed(e) => Some(ui::text(e, 11.5, th.red)),
        };
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(ui::empty("Home Assistant", x.home_why, th))
            .child(Field::boxed(&self.address, th, cx))
            .child(Field::boxed(&self.token, th, cx))
            .children(state)
            .child(div().flex().justify_end().child(ui::button(
                "home-connect",
                t().p.connect,
                Btn::Primary,
                th,
                move |_, cx| {
                    let a = address.read(cx).text().trim().to_string();
                    // As placeholder: the address most have.
                    let a = if a.is_empty() {
                        t().x.home_address.to_string()
                    } else {
                        a
                    };
                    let k = token.read(cx).text().to_string();
                    home::connect(&a, &k);
                    token.update(cx, |f, cx| f.set_text("", cx));
                },
            )))
    }
}

const LEVEL: Range = Range {
    min: 0.0,
    max: 1.0,
    step: 0.01,
    default: 1.0,
};

fn glyph(kind: Kind) -> &'static str {
    match kind {
        Kind::Light => "\u{EA80}",
        Kind::Plug => "\u{E945}",
        Kind::Switch => "\u{E7E8}",
        Kind::Sensor => "\u{E9CA}",
        Kind::Binary => "\u{E7BA}",
    }
}

fn card(i: usize, d: &Device, th: &Theme) -> impl IntoElement {
    let on = d.on == Some(true);
    let (id, level_id) = (d.id.clone(), d.id.clone());
    let state = match (&d.value, d.level, d.on) {
        (Some(v), _, _) => v.clone(),
        (_, Some(l), _) => percent((l * 100.0).round()),
        _ => String::new(),
    };
    div()
        .p(px(10.0))
        .rounded(px(14.0))
        .bg(if on { th.strong } else { th.fill })
        .when(!d.reachable, |d| d.opacity(0.45))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(ui::icon(
                    glyph(d.kind),
                    18.0,
                    if on { th.accent } else { th.dim },
                ))
                .when(d.controllable && d.reachable, |x| {
                    x.child(ui::toggle(("home-dev", i), on, th, move |on, _, _| {
                        home::set(&id, on)
                    }))
                }),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .child(ui::text(d.name.clone(), 12.5, th.fg).truncate())
                .child(ui::text(state, 11.0, th.dim)),
        )
        .when_some(d.level, |x, level| {
            x.child(ui::thin_slider(
                format!("home-level-{i}"),
                level,
                LEVEL,
                false,
                th,
                move |v, _, _| home::set_level(&level_id, v),
            ))
        })
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = &self.ctx.theme(cx);
        let (p, x) = (&t().p, &t().x);
        let f = frame(PanelKind::Home, th).id("home").overflow_y_scroll();
        let Some(address) = home::connected() else {
            return f.child(self.form(th, cx));
        };
        let devices = home::devices();
        let note = match (&devices, home::error()) {
            (_, Some(e)) => Some(e),
            (Some(d), _) if d.is_empty() => Some(x.home_none.into()),
            (None, _) => Some(x.loading.into()),
            _ => None,
        };
        f.child(ui::text(p.devices, 12.0, th.dim))
            .children(note.map(|n| ui::hint(n, th)))
            .child(
                div().grid().grid_cols(2).gap(px(8.0)).children(
                    devices
                        .iter()
                        .flat_map(|d| d.iter())
                        .enumerate()
                        .map(|(i, d)| card(i, d, th)),
                ),
            )
            .child(ui::text(p.services, 12.0, th.dim))
            .child(
                div()
                    .flex_none()
                    .p(px(10.0))
                    .rounded(px(12.0))
                    .bg(th.fill)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(ui::text("Home Assistant", 12.5, th.fg))
                            .child(
                                ui::text(format!("{} · {address}", p.connected), 11.0, th.dim)
                                    .truncate(),
                            ),
                    )
                    .child(ui::button(
                        "home-forget",
                        p.forget,
                        Btn::Secondary,
                        th,
                        |_, _| home::forget(),
                    )),
            )
    }
}
