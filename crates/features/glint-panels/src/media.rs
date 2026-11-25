// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Now Playing panel (MediaPanel.tsx): the cover, the title, a seek bar and
//! the controls; below, the apps playing media, and which ones to follow.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, BoxShadow, Context, Div, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Render, StatefulInteractiveElement, Styled, Window, canvas, div, hsla,
    linear_color_stop, linear_gradient, point, prelude::FluentBuilder as _, px, relative, rgb,
};

use crate::kit;
use glint_host::Ctx;
use glint_i18n::{fmt, t};
use glint_media::playback::{self as media, Control, NowPlaying};
use glint_ui::{self as ui, Theme, Type, line, tracked_lines};

pub struct Panel {
    ctx: Ctx,
    playing: Option<NowPlaying>,
    players: Vec<NowPlaying>,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self {
            ctx,
            playing: media::now_playing(),
            players: media::players(),
        }
    }
}

fn time(s: u32) -> String {
    match s / 3600 {
        0 => format!("{}:{:02}", s / 60, s % 60),
        h => format!("{h}:{:02}:{:02}", s / 60 % 60, s % 60),
    }
}

fn cover(np: &NowPlaying) -> Div {
    div()
        .size(px(184.0))
        .flex_none()
        .rounded(px(16.0))
        .bg(linear_gradient(
            135.0,
            linear_color_stop(rgb(np.artwork), 0.0),
            linear_color_stop(rgb(0x10131a), 1.0),
        ))
        .shadow(vec![BoxShadow {
            color: hsla(0.0, 0.0, 0.0, 0.28),
            offset: point(px(0.0), px(12.0)),
            blur_radius: px(30.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .flex()
        .items_center()
        .justify_center()
        .child(ui::line("♪", 44.0, 400.0, hsla(0.0, 0.0, 1.0, 0.25)))
}

/// A round control; off, it is faint and does nothing.
fn button(
    icon: &'static str,
    big: bool,
    on: bool,
    th: &Theme,
    f: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let hover = th.hover;
    div()
        .id(icon)
        .flex_none()
        .size(px(if big { 52.0 } else { 40.0 }))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .when(big, |d| d.bg(th.hover))
        .child(ui::glyph(icon, if big { 26.0 } else { 20.0 }, th.fg))
        .map(|d| {
            if on {
                d.cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .active(|s| s.opacity(0.7))
                    .on_click(move |_, window, cx| f(window, cx))
            } else {
                d.opacity(0.3)
            }
        })
}

impl Panel {
    fn player(&self, np: &NowPlaying, th: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let this = cx.entity().downgrade();
        let frac = np.position_s as f32 / np.duration_s.max(1) as f32;
        let bar = Rc::new(Cell::new(gpui::Bounds::default()));
        let place = bar.clone();
        let duration = np.duration_s;
        let skip = np.can_skip;
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(20.0))
            .child(cover(np))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .child(
                        div().flex().mb(px(6.0)).child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .px(px(9.0))
                                .py(px(3.0))
                                .rounded_full()
                                .bg(th.hover)
                                .when(np.playing, |d| d.child(kit::live_dot(th)))
                                .child(line(np.app, 11.0, 700.0, th.dim)),
                        ),
                    )
                    .child(tracked_lines(
                        np.title,
                        Type::new(22.0, 700.0, -0.02).leading(1.15),
                        312.0,
                        2,
                        th.fg,
                        window,
                    ))
                    .child(line(np.artist, 15.0, 600.0, th.dim).truncate())
                    .when(!np.album.is_empty(), |d| {
                        d.child(line(np.album, 13.0, 400.0, th.faint).truncate())
                    })
                    .child(
                        div()
                            .id("media-seek")
                            .relative()
                            .mt(px(14.0))
                            .h(px(6.0))
                            .rounded(px(3.0))
                            .bg(th.strong)
                            .cursor_pointer()
                            .child(
                                canvas(move |b, _, _| place.set(b), |_, _, _, _| {})
                                    .absolute()
                                    .size_full(),
                            )
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(frac.min(1.0)))
                                    .rounded(px(3.0))
                                    .bg(th.fg),
                            )
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |p, e: &MouseDownEvent, _, cx| {
                                    let b = bar.get();
                                    let at = f32::from(e.position.x - b.left())
                                        / f32::from(b.size.width).max(1.0);
                                    let s = (at.clamp(0.0, 1.0) * duration as f32) as u32;
                                    media::seek(s);
                                    if let Some(np) = &mut p.playing {
                                        np.position_s = s;
                                    }
                                    cx.notify();
                                }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .child(line(time(np.position_s), 11.0, 600.0, th.dim))
                            .child(line(
                                format!("-{}", time(np.duration_s.saturating_sub(np.position_s))),
                                11.0,
                                600.0,
                                th.dim,
                            )),
                    )
                    .child(
                        div()
                            .mt(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(18.0))
                            .child(button("media-previous", false, skip, th, |_, _| {
                                media::control(Control::Previous)
                            }))
                            .child(button(
                                if np.playing {
                                    "media-pause"
                                } else {
                                    "media-play"
                                },
                                true,
                                true,
                                th,
                                move |_, cx| {
                                    media::control(Control::PlayPause);
                                    this.update(cx, |p, cx| {
                                        if let Some(np) = &mut p.playing {
                                            np.playing = !np.playing;
                                        }
                                        cx.notify();
                                    })
                                    .ok();
                                },
                            ))
                            .child(button("media-next", false, skip, th, |_, _| {
                                media::control(Control::Next)
                            })),
                    ),
            )
    }

    /// An app playing media; a click follows it only, or no longer.
    fn source(&self, i: usize, np: &NowPlaying, on: bool, th: &Theme) -> impl IntoElement + use<> {
        let shown = self.playing.as_ref().is_some_and(|p| p.app == np.app);
        let hover = if on {
            th.blue.opacity(0.22)
        } else {
            th.card_hover
        };
        let settings = self.ctx.settings.clone();
        let key = np.app.to_lowercase();
        let playing = self
            .playing
            .as_ref()
            .filter(|_| shown)
            .map_or(np.playing, |p| p.playing);
        div()
            .id(("media-source", i))
            .w(px(255.0))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(10.0))
            .px(px(10.0))
            .py(px(9.0))
            .rounded(px(12.0))
            .bg(if on { th.blue.opacity(0.16) } else { th.card })
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .child(
                div()
                    .size(px(18.0))
                    .flex_none()
                    .rounded_full()
                    .border(px(1.5))
                    .border_color(if on { th.blue } else { th.faint })
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(on, |d| {
                        d.bg(th.blue)
                            .child(ui::glyph("check-bold", 12.0, gpui::white()))
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .flex()
                            .child(line(np.app, 13.0, 700.0, th.fg))
                            .when(shown, |d| {
                                d.child(line(t().media.shown, 13.0, 600.0, th.blue))
                            }),
                    )
                    .child(
                        line(
                            if np.artist.is_empty() {
                                np.title.to_string()
                            } else {
                                format!("{} – {}", np.title, np.artist)
                            },
                            12.0,
                            400.0,
                            th.dim,
                        )
                        .truncate(),
                    ),
            )
            .when(playing, |d| d.child(kit::live_dot(th)))
            .on_click(move |_, _, cx| {
                settings.update(cx, |s, cx| {
                    s.set(cx, |v| {
                        if v.media_sources.contains(&key) {
                            v.media_sources.retain(|k| *k != key);
                        } else {
                            v.media_sources.push(key.clone());
                        }
                    })
                })
            })
    }
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = &self.ctx.theme(cx);
        let m = &t().media;
        let sources = self.ctx.settings.read(cx).v.media_sources.clone();
        let followed = match sources.len() {
            0 => m.any_app.to_string(),
            1 => m.only_this.to_string(),
            n => fmt(m.only_these, &[&n]),
        };
        let player = match self.playing.clone() {
            Some(np) => self.player(&np, th, window, cx),
            None => div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(16.0))
                .py(px(6.0))
                .child(
                    div()
                        .size(px(72.0))
                        .flex_none()
                        .rounded(px(14.0))
                        .bg(th.hover)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(line("♪", 30.0, 400.0, th.faint)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(line(m.nothing, 17.0, 700.0, th.fg))
                        .child(line(m.play_something, 13.0, 400.0, th.dim)),
                ),
        };
        let settings = self.ctx.settings.clone();
        kit::panel(th)
            .id("media-panel")
            .overflow_y_scroll()
            .px(px(22.0))
            .py(px(20.0))
            .flex()
            .flex_col()
            .gap(px(18.0))
            .child(player)
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .pt(px(14.0))
                    .border_t_1()
                    .border_color(th.line)
                    .child(
                        div()
                            .min_h(px(24.0))
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(line(m.follow, 12.0, 700.0, th.dim))
                            .child(line(followed, 12.0, 500.0, th.dim).flex_1())
                            .when(!sources.is_empty(), |d| {
                                d.child(kit::link(
                                    "media-any",
                                    m.any_app_button,
                                    th.blue,
                                    th,
                                    move |_, cx| {
                                        settings.update(cx, |s, cx| {
                                            s.set(cx, |v| v.media_sources.clear())
                                        })
                                    },
                                ))
                            }),
                    )
                    .child(if self.players.is_empty() {
                        line(m.no_players, 12.0, 500.0, th.dim).into_any_element()
                    } else {
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(6.0))
                            .children(self.players.iter().enumerate().map(|(i, p)| {
                                let on = sources.contains(&p.app.to_lowercase());
                                self.source(i, p, on, th)
                            }))
                            .into_any_element()
                    }),
            )
    }
}
