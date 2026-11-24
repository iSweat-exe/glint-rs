//! Now Playing panel (MediaPanel.tsx): artwork, title, progress, controls.

use gpui::{
    Context, IntoElement, ParentElement, Render, Styled, Window, div, hsla, linear_color_stop,
    linear_gradient, px, rgb,
};

use super::{Ctx, PanelKind, frame};
use crate::backend::media::{self, Control};
use crate::strings::t;
use crate::ui;

pub struct Panel {
    ctx: Ctx,
    playing: Option<media::NowPlaying>,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self {
            ctx,
            playing: media::now_playing(),
        }
    }
}

fn mmss(s: u32) -> String {
    format!("{}:{:02}", s / 60, s % 60)
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let f = frame(PanelKind::Media, &th);
        let Some(np) = self.playing.clone() else {
            return f.child(ui::hint(t().p.nothing_playing, &th));
        };
        let this = cx.entity().downgrade();
        let control = move |c: Control| {
            let this = this.clone();
            move |_: &mut Window, cx: &mut gpui::App| {
                media::control(c);
                if c == Control::PlayPause {
                    this.update(cx, |p, cx| {
                        if let Some(np) = &mut p.playing {
                            np.playing = !np.playing;
                        }
                        cx.notify();
                    })
                    .ok();
                }
            }
        };
        f.child(
            div()
                .flex()
                .gap(px(14.0))
                .child(
                    div()
                        .size(px(96.0))
                        .flex_none()
                        .rounded(px(14.0))
                        .bg(linear_gradient(
                            135.0,
                            linear_color_stop(rgb(np.artwork), 0.0),
                            linear_color_stop(hsla(0.0, 0.0, 0.0, 0.6), 1.0),
                        ))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(ui::icon("\u{E8D6}", 30.0, hsla(0.0, 0.0, 1.0, 0.85))),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .justify_center()
                        .gap(px(3.0))
                        .child(ui::strong(np.title, 16.0, th.fg))
                        .child(ui::text(np.artist, 13.0, th.dim))
                        .child(ui::text(np.album, 11.5, th.faint))
                        .child(ui::badge(np.app, &th)),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(ui::progress(np.position_s as f32 / np.duration_s as f32, th.fg, &th))
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .child(ui::text(mmss(np.position_s), 11.0, th.dim))
                        .child(ui::text(format!("-{}", mmss(np.duration_s - np.position_s)), 11.0, th.dim)),
                ),
        )
        .child(
            div()
                .flex()
                .justify_center()
                .items_center()
                .gap(px(18.0))
                .child(ui::icon_button("media-prev", "\u{E892}", 40.0, &th, control(Control::Previous)))
                .child(ui::icon_button(
                    "media-play",
                    if np.playing { "\u{E769}" } else { "\u{E768}" },
                    52.0,
                    &th,
                    control(Control::PlayPause),
                ))
                .child(ui::icon_button("media-next", "\u{E893}", 40.0, &th, control(Control::Next))),
        )
        .child(ui::text(
            format!("{} · {}", t().p.sources, media::sources().join(", ")),
            11.0,
            th.faint,
        ))
    }
}
