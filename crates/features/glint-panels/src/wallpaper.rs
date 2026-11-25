// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Wallpaper panel (WallpaperPanel.tsx): what is on the desktop, and Bing's
//! pictures of the last eight days; a click sets one.

use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, ScrollHandle,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use crate::{frame, kit};
use glint_desktop::wallpaper::{self, Control};
use glint_host::{Ctx, PanelKind};
use glint_i18n::{fmt, t};
use glint_ui::{self as ui, Fit, Photo, Theme};

pub struct Panel {
    ctx: Ctx,
    scroll: ScrollHandle,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self {
            ctx,
            scroll: ScrollHandle::new(),
        }
    }
}

fn day(index: usize) -> String {
    let c = &t().common;
    match index {
        0 => c.today.into(),
        1 => c.yesterday.into(),
        n => fmt(t().x.ago_days, &[&n]),
    }
}

impl Panel {
    /// The desktop now: its picture (or Wallpaper Engine's), and its title.
    fn now(&self, th: &Theme) -> impl IntoElement + use<> {
        let desktop = wallpaper::desktop().unwrap_or_default();
        let pictures = wallpaper::gallery().unwrap_or_default();
        let current = pictures.iter().find(|p| p.current);
        let (title, sub) = match (&desktop.engine, current) {
            (Some(e), _) => (e.title.clone(), "Wallpaper Engine".to_string()),
            (None, Some(p)) => (p.title.clone(), p.copyright.clone()),
            _ => (t().p.current.to_string(), String::new()),
        };
        let engine = desktop.engine.clone();
        let round = |id: &'static str, icon: &'static str, c: Control| {
            div()
                .id(id)
                .size(px(30.0))
                .flex_none()
                .rounded_full()
                .bg(gpui::black().opacity(0.45))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .child(ui::glyph(icon, 14.0, gpui::white()))
                .on_click(move |_, _, _| wallpaper::control(c))
        };
        div()
            .relative()
            .flex_none()
            .h(px(150.0))
            .rounded(px(14.0))
            .overflow_hidden()
            .bg(th.fill)
            .when_some(desktop.picture.clone(), |d, (path, at)| {
                d.child(ui::photo(Photo::File(path, at), Fit::Cover, 14.0))
            })
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .px(px(12.0))
                    .pt(px(22.0))
                    .pb(px(10.0))
                    .bg(gpui::linear_gradient(
                        180.0,
                        gpui::linear_color_stop(gpui::black().opacity(0.0), 0.0),
                        gpui::linear_color_stop(gpui::black().opacity(0.6), 1.0),
                    ))
                    .flex()
                    .items_end()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(1.0))
                            .child(ui::strong(title, 13.0, gpui::white()).truncate())
                            .when(!sub.is_empty(), |d| {
                                d.child(ui::text(sub, 11.0, gpui::white().opacity(0.8)).truncate())
                            }),
                    )
                    .when_some(engine, |d, e| {
                        d.child(round(
                            "engine-pause",
                            if e.paused { "play" } else { "pause" },
                            Control::Pause(!e.paused),
                        ))
                        .child(round(
                            "engine-mute",
                            if e.muted { "speaker-muted" } else { "speaker" },
                            Control::Mute(!e.muted),
                        ))
                    }),
            )
    }
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = &self.ctx.theme(cx);
        let (p, x) = (&t().p, &t().x);
        let pictures = wallpaper::gallery();
        let applying = wallpaper::applying();
        let engine = wallpaper::desktop().is_some_and(|d| d.engine.is_some());
        let grid = match &pictures {
            None => {
                let why = match wallpaper::gallery_error() {
                    Some(_) => x.wall_offline,
                    None => x.loading,
                };
                ui::hint(why, th).into_any_element()
            }
            Some(list) => div()
                .grid()
                .grid_cols(4)
                .gap(px(8.0))
                .children(list.iter().map(|w| {
                    let index = w.index;
                    div()
                        .id(("wall", index))
                        .flex()
                        .flex_col()
                        .gap(px(3.0))
                        .cursor_pointer()
                        .when(applying.is_some() && applying != Some(index), |d| {
                            d.opacity(0.5)
                        })
                        .child(
                            div()
                                .relative()
                                .h(px(52.0))
                                .rounded(px(10.0))
                                .overflow_hidden()
                                .bg(th.strong)
                                .when_some(w.thumb.clone(), |d, jpeg| {
                                    d.child(ui::photo(Photo::Bytes(jpeg), Fit::Cover, 10.0))
                                })
                                .when(w.current || applying == Some(index), |d| {
                                    d.child(
                                        div()
                                            .absolute()
                                            .size_full()
                                            .rounded(px(10.0))
                                            .border_2()
                                            .border_color(th.accent),
                                    )
                                }),
                        )
                        .child(ui::text(day(index), 10.5, th.dim).truncate())
                        .on_click(move |_, _, _| wallpaper::apply(index))
                }))
                .into_any_element(),
        };
        frame(PanelKind::Wallpaper, th).child(
            div()
                .id("wall-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(self.now(th))
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(ui::text(x.wall_of_day, 12.0, th.dim))
                        .child(
                            div()
                                .flex()
                                .child(kit::link(
                                    "wall-next",
                                    p.next_wallpaper,
                                    th.accent,
                                    th,
                                    |_, _| wallpaper::next(),
                                ))
                                .child(kit::link(
                                    "wall-settings",
                                    x.wall_settings,
                                    th.accent,
                                    th,
                                    |_, _| wallpaper::open_settings(),
                                )),
                        ),
                )
                .child(grid)
                .when(engine, |d| d.child(ui::hint(x.wall_engine_note, th))),
        )
    }
}
