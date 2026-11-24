//! Audio panel (AudioPanel.tsx): output device, master volume, app volumes.

use gpui::{App, Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use super::{Ctx, PanelKind, frame};
use crate::backend::audio;
use crate::strings::t;
use crate::ui::{self, Range};

pub struct Panel {
    ctx: Ctx,
    devices: Vec<audio::Device>,
    master: f32,
    apps: Vec<audio::AppVolume>,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self {
            ctx,
            devices: audio::devices(),
            master: audio::master(),
            apps: audio::apps(),
        }
    }
}

const VOLUME: Range = Range {
    min: 0.0,
    max: 1.0,
    step: 0.01,
    default: 0.5,
};

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let p = &t().p;
        let this = cx.entity().downgrade();
        let device_names: Vec<gpui::SharedString> = self
            .devices
            .iter()
            .map(|d| d.name.split(" (").next().unwrap_or(d.name).to_string().into())
            .collect();
        let selected = self.devices.iter().position(|d| d.default);
        frame(PanelKind::Audio, &th)
            .child(ui::text(p.output, 12.0, th.dim))
            .child(ui::segmented("audio-device", device_names, selected, &th, {
                let this = this.clone();
                move |i, _, cx| {
                    this.update(cx, |p, cx| {
                        for (j, d) in p.devices.iter_mut().enumerate() {
                            d.default = i == j;
                        }
                        audio::set_default_device(p.devices[i].name);
                        cx.notify();
                    })
                    .ok();
                }
            }))
            .child(ui::text(p.volume, 12.0, th.dim))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(ui::icon("\u{E767}", 16.0, th.fg))
                    .child(div().flex_1().child(ui::slider("audio-master", self.master, VOLUME, true, &th, {
                        let this = this.clone();
                        move |v, _, cx| {
                            this.update(cx, |p, cx| {
                                p.master = v;
                                audio::set_master(v);
                                cx.notify();
                            })
                            .ok();
                        }
                    })))
                    .child(ui::text(format!("{:.0}", self.master * 100.0), 12.0, th.dim).w(px(26.0))),
            )
            .child(ui::text(p.apps, 12.0, th.dim))
            .child(div().flex().flex_col().gap(px(8.0)).children(self.apps.iter().enumerate().map(|(i, a)| {
                let set = {
                    let this = this.clone();
                    move |f: &dyn Fn(&mut audio::AppVolume), cx: &mut App| {
                        this.update(cx, |p, cx| {
                            let a = &mut p.apps[i];
                            f(a);
                            audio::set_app(a.id, a.volume, a.muted);
                            cx.notify();
                        })
                        .ok();
                    }
                };
                let set2 = set.clone();
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(ui::icon_button(
                        ("audio-mute", i),
                        if a.muted { "\u{E74F}" } else { "\u{E767}" },
                        26.0,
                        &th,
                        move |_, cx| set(&|a| a.muted = !a.muted, cx),
                    ))
                    .child(ui::text(a.name, 12.5, th.fg).w(px(96.0)).truncate())
                    .child(div().flex_1().child(ui::slider(
                        format!("audio-app-{i}"),
                        a.volume,
                        VOLUME,
                        !a.muted,
                        &th,
                        move |v, _, cx| set2(&|a| a.volume = v, cx),
                    )))
            })))
    }
}
