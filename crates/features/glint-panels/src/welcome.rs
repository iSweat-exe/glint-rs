// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The first launch (Welcome.tsx): three short steps, each optional: a look,
//! a city for the weather, then widgets. Shown once; Settings holds
//! everything later.

use gpui::{
    Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px, rgb,
};

use crate::weather;
use glint_host::{Ctx, MenuKind};
use glint_i18n::t;
use glint_settings::DockStyle;
use glint_ui::{self as ui, Btn, Theme};

/// Its size: the three steps and the weather's search results.
pub const SIZE: (f32, f32) = (480.0, 548.0);

pub struct Welcome {
    ctx: Ctx,
    weather: Entity<weather::Panel>,
}

impl Welcome {
    pub fn new(ctx: Ctx, cx: &mut Context<Self>) -> Self {
        // Shown once, whatever the way it is left.
        ctx.settings
            .update(cx, |s, cx| s.set(cx, |v| v.onboarded = true));
        let weather = glint_host::view(&ctx, cx, weather::Panel::embedded);
        Self { ctx, weather }
    }

    fn style(
        &self,
        id: &'static str,
        style: DockStyle,
        label: &'static str,
        th: &Theme,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let on = self.ctx.settings.read(cx).v.dock_style == style;
        let settings = self.ctx.settings.clone();
        let swatch = match style {
            DockStyle::White => rgb(0xf5f5f7),
            DockStyle::Black => rgb(0x2c2c2e),
            DockStyle::Clear => rgb(0x9ec5ff),
        };
        div()
            .id(id)
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.0))
            .py(px(8.0))
            .rounded(px(12.0))
            .cursor_pointer()
            .bg(if on { th.strong } else { th.fill })
            .when(on, |d| d.border_1().border_color(th.accent))
            .child(div().w(px(56.0)).h(px(26.0)).rounded(px(13.0)).bg(swatch))
            .child(ui::text(label, 12.5, th.fg))
            .on_click(move |_, _, cx| {
                settings.update(cx, |s, cx| s.set(cx, |v| v.dock_style = style))
            })
    }

    fn step(n: u32, th: &Theme, body: impl IntoElement) -> impl IntoElement {
        div()
            .flex()
            .gap(px(12.0))
            .child(
                div()
                    .flex_none()
                    .size(px(22.0))
                    .rounded_full()
                    .bg(th.accent)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(ui::strong(n.to_string(), 12.0, gpui::white())),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(body),
            )
    }
}

impl Render for Welcome {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = &self.ctx.theme(cx);
        let w = &t().welcome;
        let (host, host2) = (self.ctx.host.clone(), self.ctx.host.clone());
        div()
            .id("welcome")
            .size_full()
            .p(px(20.0))
            .flex()
            .flex_col()
            .gap(px(14.0))
            .text_color(th.fg)
            .child(ui::strong(w.title, 20.0, th.fg))
            .child(ui::hint(w.lead, th))
            .child(
                div()
                    .id("welcome-steps")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .child(Self::step(
                        1,
                        th,
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(ui::strong(w.look, 14.0, th.fg))
                            .child(
                                div()
                                    .flex()
                                    .gap(px(8.0))
                                    .child(self.style(
                                        "welcome-white",
                                        DockStyle::White,
                                        t().s.white,
                                        th,
                                        cx,
                                    ))
                                    .child(self.style(
                                        "welcome-black",
                                        DockStyle::Black,
                                        t().s.dark,
                                        th,
                                        cx,
                                    ))
                                    .child(self.style(
                                        "welcome-clear",
                                        DockStyle::Clear,
                                        t().s.clear,
                                        th,
                                        cx,
                                    )),
                            ),
                    ))
                    .child(Self::step(
                        2,
                        th,
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(ui::strong(w.weather, 14.0, th.fg))
                            .child(ui::hint(w.weather_hint, th))
                            .child(self.weather.clone()),
                    ))
                    .child(Self::step(
                        3,
                        th,
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(ui::strong(w.widgets, 14.0, th.fg))
                            .child(ui::hint(w.widgets_hint, th)),
                    )),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(ui::button(
                        "welcome-widgets",
                        w.add_widgets,
                        Btn::Secondary,
                        th,
                        move |window, cx| {
                            host.close_menus(cx);
                            host.open(MenuKind::Gallery, window, cx);
                        },
                    ))
                    .child(ui::button(
                        "welcome-start",
                        w.start,
                        Btn::Primary,
                        th,
                        move |_, cx| host2.close_menus(cx),
                    )),
            )
    }
}
