// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Wallpaper panel (WallpaperPanel.tsx): the pictures, the one in use, the
//! next one.

use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Window, div, linear_color_stop, linear_gradient, prelude::FluentBuilder as _, px, rgb,
};

use crate::frame;
use glint_desktop::controls;
use glint_desktop::controls::Action;
use glint_desktop::wallpaper;
use glint_host::{Ctx, PanelKind};
use glint_i18n::t;
use glint_ui::{self as ui, Btn};

pub struct Panel {
    ctx: Ctx,
    current: usize,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self {
            ctx,
            current: wallpaper::current(),
        }
    }
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let p = &t().p;
        let pictures = wallpaper::gallery();
        let current = pictures.iter().find(|w| w.index == self.current).cloned();
        frame(PanelKind::Wallpaper, &th)
            .children(current.map(|w| {
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(ui::text(format!("{} · {}", p.current, w.name), 12.5, th.fg))
                    .child(ui::button(
                        "wall-next",
                        p.next_wallpaper,
                        Btn::Secondary,
                        &th,
                        |_, _| controls::run(Action::WallpaperNext),
                    ))
            }))
            .child(
                div()
                    .grid()
                    .grid_cols(3)
                    .gap(px(8.0))
                    .children(pictures.into_iter().map(|w| {
                        let on = w.index == self.current;
                        let index = w.index;
                        div()
                            .id(("wall", w.index))
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .cursor_pointer()
                            .child(
                                div()
                                    .h(px(72.0))
                                    .rounded(px(10.0))
                                    .border_2()
                                    .border_color(if on {
                                        th.accent
                                    } else {
                                        gpui::transparent_black()
                                    })
                                    .bg(linear_gradient(
                                        150.0,
                                        linear_color_stop(rgb(w.colors.0), 0.0),
                                        linear_color_stop(rgb(w.colors.1), 1.0),
                                    ))
                                    .when(on, |d| {
                                        d.flex()
                                            .items_end()
                                            .justify_end()
                                            .p(px(5.0))
                                            .child(ui::icon("\u{E73E}", 12.0, gpui::white()))
                                    }),
                            )
                            .child(ui::text(w.name, 11.0, th.dim).truncate())
                            .on_click(cx.listener(move |p, _, _, cx| {
                                wallpaper::apply(index);
                                p.current = index;
                                cx.notify();
                            }))
                    })),
            )
    }
}
