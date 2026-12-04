// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Smart home panel (HomePanel.tsx): the devices of Home Assistant and Hue
//! with their switches, and "Manage": the two connections (an address and a
//! token; a bridge found, then paired with its button).

use gpui::{
    AppContext as _, Context, Div, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use crate::frame;
use glint_home::{self as home, Attempt, Device, Kind, Pairing};
use glint_host::{Ctx, PanelKind};
use glint_i18n::{fmt, percent, t};
use glint_ui::{self as ui, Btn, Field, Range, Theme};

pub struct Panel {
    ctx: Ctx,
    address: Entity<Field>,
    token: Entity<Field>,
    bridge_ip: Entity<Field>,
    /// "Manage…" is open; first, when nothing is connected.
    manage: Option<bool>,
}

impl Panel {
    pub fn new(ctx: Ctx, cx: &mut Context<Self>) -> Self {
        let x = &t().x;
        Self {
            ctx,
            address: cx.new(|cx| Field::new(x.home_address, cx)),
            token: cx.new(|cx| Field::new(x.home_token, cx).secret()),
            bridge_ip: cx.new(|cx| Field::new(x.hue_ip, cx)),
            manage: None,
        }
    }

    /// Home Assistant: its connection, or the form to make it.
    fn ha_section(&self, th: &Theme, cx: &mut Context<Self>) -> Div {
        let (p, x) = (&t().p, &t().x);
        let (address, token) = (self.address.clone(), self.token.clone());
        let connected = home::connected();
        let state = match home::attempt() {
            Attempt::None => None,
            Attempt::Trying => Some(ui::hint(x.home_connecting, th)),
            Attempt::Failed(e) => Some(ui::text(e, 11.5, th.red)),
        };
        let mut section = section_head(
            "Home Assistant",
            connected.is_some().then(|| {
                ui::button("home-forget", x.disconnect, Btn::Secondary, th, |_, _| {
                    home::forget()
                })
                .into_any_element()
            }),
            th,
        );
        if let Some(a) = &connected {
            section = section.child(ui::text(format!("{} · {a}", p.connected), 11.5, th.dim));
        }
        section
            .child(Field::boxed(&self.address, th, cx))
            .child(Field::boxed(&self.token, th, cx))
            .children(state)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        ui::hint(
                            if connected.is_some() {
                                x.ha_token_saved
                            } else {
                                x.home_why
                            },
                            th,
                        )
                        .flex_1(),
                    )
                    .child(ui::button(
                        "home-connect",
                        if connected.is_some() {
                            x.save
                        } else {
                            p.connect
                        },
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
                    )),
            )
            .child(ui::hint(x.ha_hint, th))
    }

    /// Philips Hue: the bridge paired, or finding one and pairing.
    fn hue_section(&self, th: &Theme, cx: &mut Context<Self>) -> Div {
        let x = &t().x;
        let bridge = home::bridge();
        let pairing = home::pairing();
        let mut section = section_head(
            "Philips Hue",
            bridge.is_some().then(|| {
                ui::button("hue-forget", x.disconnect, Btn::Secondary, th, |_, _| {
                    home::forget_bridge()
                })
                .into_any_element()
            }),
            th,
        );
        if let Some(b) = &bridge {
            section = section.child(ui::text(fmt(x.hue_paired, &[&b.name, &b.ip]), 11.5, th.dim));
        }
        if let Pairing::Waiting { ip, left } = &pairing {
            let secs = left.as_secs_f32().ceil() as u32;
            return section.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(ui::text(fmt(x.hue_press, &[ip, &secs]), 12.0, th.fg).flex_1())
                    .child(ui::button(
                        "hue-cancel",
                        t().common.cancel,
                        Btn::Secondary,
                        th,
                        |_, _| home::cancel_pairing(),
                    )),
            );
        }
        let ip = self.bridge_ip.clone();
        let ip_pair = self.bridge_ip.clone();
        let searching = pairing == Pairing::Searching;
        let found = match &pairing {
            Pairing::Found(b) if b.is_empty() => {
                Some(ui::hint(x.hue_none_found, th).into_any_element())
            }
            Pairing::Found(b) => Some(
                div()
                    .flex()
                    .flex_col()
                    .rounded(px(8.0))
                    .bg(th.field)
                    .children(b.iter().enumerate().map(|(i, b)| {
                        let (ip, addr, hover) = (self.bridge_ip.clone(), b.ip.clone(), th.hover);
                        div()
                            .id(("bridge", i))
                            .h(px(30.0))
                            .px(px(10.0))
                            .rounded(px(8.0))
                            .flex()
                            .items_center()
                            .justify_between()
                            .hover(move |s| s.bg(hover))
                            .child(ui::text(b.name.clone(), 12.5, th.fg).truncate())
                            .child(ui::text(b.ip.clone(), 12.0, th.dim))
                            .on_click(move |_, _, cx| ip.update(cx, |f, cx| f.set_text(&addr, cx)))
                    }))
                    .into_any_element(),
            ),
            Pairing::Failed(e) => Some(ui::text(e.clone(), 11.5, th.red).into_any_element()),
            _ => None,
        };
        section
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(ui::button(
                        "hue-find",
                        if searching {
                            x.hue_searching
                        } else {
                            x.hue_find
                        },
                        Btn::Secondary,
                        th,
                        move |_, _| {
                            if !searching {
                                home::search_bridges()
                            }
                        },
                    ))
                    .child(div().flex_1().child(Field::boxed(&ip, th, cx))),
            )
            .children(found)
            .child(div().flex().justify_end().child(ui::button(
                "hue-pair",
                if bridge.is_some() {
                    x.hue_pair_again
                } else {
                    x.hue_pair
                },
                Btn::Primary,
                th,
                move |_, cx| {
                    let a = ip_pair.read(cx).text().trim().to_string();
                    if !a.is_empty() {
                        home::pair(&a);
                    }
                },
            )))
            .child(ui::hint(x.hue_hint, th))
    }
}

/// A titled block of the setup page, with one action at the right.
fn section_head(title: &'static str, action: Option<gpui::AnyElement>, th: &Theme) -> Div {
    div()
        .flex_none()
        .p(px(12.0))
        .rounded(px(12.0))
        .bg(th.fill)
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(ui::text(title, 13.0, th.fg))
                .children(action),
        )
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
        // First open with nothing connected: the setup page.
        let managing = self.manage.unwrap_or(!home::any_connected());
        let this = cx.entity().downgrade();
        let toggle = ui::button(
            "home-manage",
            if managing { x.home_done } else { x.home_manage },
            Btn::Secondary,
            th,
            move |_, cx| {
                this.update(cx, |v, cx| {
                    v.manage = Some(!v.manage.unwrap_or(!home::any_connected()));
                    cx.notify();
                })
                .ok();
            },
        );
        let head = div()
            .flex()
            .items_center()
            .justify_between()
            .child(ui::text(p.devices, 12.0, th.dim))
            .child(toggle);
        if managing {
            return f
                .child(head)
                .child(self.ha_section(th, cx))
                .child(self.hue_section(th, cx));
        }
        let devices = home::devices();
        let note = match (&devices, home::error()) {
            (_, Some(e)) => Some(e),
            (Some(d), _) if d.is_empty() => Some(x.home_none.into()),
            (None, _) => Some(x.loading.into()),
            _ => None,
        };
        // One service failing says so; the other's devices still show.
        let errors = home::errors();
        f.child(head)
            .children(note.map(|n| ui::hint(n, th)))
            .children(
                errors
                    .into_iter()
                    .map(|(s, e)| ui::text(format!("{}: {e}", s.name()), 11.5, th.red)),
            )
            .child(
                div().grid().grid_cols(2).gap(px(8.0)).children(
                    devices
                        .iter()
                        .flat_map(|d| d.iter())
                        .enumerate()
                        .map(|(i, d)| card(i, d, th)),
                ),
            )
    }
}
