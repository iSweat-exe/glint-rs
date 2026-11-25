// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Smart home panel (HomePanel.tsx): devices with their switches, and the
//! services (Home Assistant, Hue).

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::frame;
use glint_home as home;
use glint_home::Service;
use glint_host::{Ctx, PanelKind};
use glint_i18n::t;
use glint_ui::{self as ui, Btn};

pub struct Panel {
    ctx: Ctx,
    devices: Vec<home::Device>,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self {
            ctx,
            devices: home::devices(),
        }
    }
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let p = &t().p;
        let this = cx.entity().downgrade();
        frame(PanelKind::Home, &th)
            .child(ui::text(p.devices, 12.0, th.dim))
            .child(div().grid().grid_cols(2).gap(px(8.0)).children(
                self.devices.iter().enumerate().map(|(i, d)| {
                    let this = this.clone();
                    let id = d.id;
                    div()
                        .p(px(10.0))
                        .rounded(px(14.0))
                        .bg(if d.on { th.strong } else { th.fill })
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex()
                                .justify_between()
                                .child(ui::icon(
                                    d.glyph,
                                    18.0,
                                    if d.on { th.accent } else { th.dim },
                                ))
                                .child(ui::toggle(("home-dev", i), d.on, &th, move |on, _, cx| {
                                    home::set(id, on);
                                    this.update(cx, |p, cx| {
                                        p.devices[i].on = on;
                                        cx.notify();
                                    })
                                    .ok();
                                })),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(ui::text(d.name, 12.5, th.fg))
                                .child(ui::text(d.room, 11.0, th.dim)),
                        )
                }),
            ))
            .child(ui::text(p.services, 12.0, th.dim))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .children(home::status().into_iter().map(|s| {
                        let name = match s.service {
                            Service::HomeAssistant => "Home Assistant",
                            Service::Hue => "Philips Hue",
                        };
                        let service = s.service;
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
                                    .child(ui::text(name, 12.5, th.fg))
                                    .child(ui::text(
                                        if s.connected {
                                            format!("{} · {}", p.connected, s.detail)
                                        } else {
                                            p.not_connected.to_string()
                                        },
                                        11.0,
                                        th.dim,
                                    )),
                            )
                            .child(if s.connected {
                                ui::button(
                                    ("home-forget", service as usize),
                                    p.forget,
                                    Btn::Secondary,
                                    &th,
                                    move |_, _| home::forget(service),
                                )
                            } else {
                                ui::button(
                                    ("home-connect", service as usize),
                                    p.connect,
                                    Btn::Primary,
                                    &th,
                                    move |_, _| home::connect(service),
                                )
                            })
                    })),
            )
    }
}
