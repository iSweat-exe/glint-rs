// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Sound panel (AudioPanel.tsx): the output, then every app playing sound,
//! each with its volume and mute.

use gpui::{
    AnyElement, App, Context, Div, ElementId, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
    relative,
};

use crate::kit;
use glint_host::Ctx;
use glint_i18n::{percent, t};
use glint_media::audio;
use glint_ui::{self as ui, Range, Theme, Type, line, tracked};

pub struct Panel {
    ctx: Ctx,
    devices: Vec<audio::Device>,
    master: f32,
    muted: bool,
    apps: Vec<audio::AppVolume>,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self {
            ctx,
            devices: audio::devices(),
            master: audio::master(),
            muted: false,
            apps: audio::apps(),
        }
    }
}

const VOLUME: Range = Range {
    min: 0.0,
    max: 1.0,
    step: 0.01,
    default: 1.0,
};

struct Row {
    name: String,
    volume: f32,
    muted: bool,
    /// What is heard now; none for the output.
    peak: Option<f32>,
    /// Playing nothing: dimmed.
    quiet: bool,
    strong: bool,
    icon: Icon,
}

enum Icon {
    Speaker(f32),
    App(AnyElement),
}

/// The icon is the mute button, as in the Windows mixer.
fn mute_button(
    id: ElementId,
    icon: Icon,
    muted: bool,
    th: &Theme,
    f: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let strong = th.strong;
    let d = div()
        .id(id)
        .relative()
        .flex_none()
        .size(px(32.0))
        .rounded(px(9.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(strong))
        .on_click(move |_, window, cx| f(window, cx));
    match icon {
        Icon::Speaker(size) => {
            let (name, color) = if muted {
                ("speaker-muted", th.red)
            } else {
                ("speaker", th.fg)
            };
            d.bg(th.hover).child(ui::glyph(name, size, color))
        }
        Icon::App(tile) => d
            .child(
                div()
                    .when(muted, |d| d.opacity(0.55))
                    .rounded(px(7.0))
                    .child(tile),
            )
            .when(muted, |d| {
                d.child(
                    div()
                        .absolute()
                        .right(px(-2.0))
                        .bottom(px(-2.0))
                        .size(px(14.0))
                        .rounded_full()
                        .bg(th.red)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .w(px(8.0))
                                .h(px(2.0))
                                .rounded(px(1.0))
                                .bg(gpui::white()),
                        ),
                )
            }),
    }
}

fn row(
    id: &str,
    r: Row,
    th: &Theme,
    set: impl Fn(f32, &mut Window, &mut App) + 'static,
    mute: impl Fn(&mut Window, &mut App) + 'static,
) -> Div {
    let weight = if r.strong { 600.0 } else { 500.0 };
    let value = if r.muted {
        t().sound.muted.to_string()
    } else {
        percent((r.volume * 100.0).round())
    };
    let shown = if r.muted { 0.0 } else { r.volume };
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(12.0))
        .py(px(8.0))
        .when(r.quiet, |d| d.opacity(0.6))
        .child(mute_button(
            ElementId::Name(format!("{id}-mute").into()),
            r.icon,
            r.muted,
            th,
            mute,
        ))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .gap(px(8.0))
                        .child(line(r.name, 13.0, weight, th.fg).min_w_0().truncate())
                        .child(
                            line(value, 12.0, weight, th.dim)
                                .flex_none()
                                .mt(px(ui::baseline(13.0) - ui::baseline(12.0))),
                        ),
                )
                // The slider is taller than its track, to be easy to grab.
                .child(
                    div().relative().h(px(4.0)).child(
                        div()
                            .absolute()
                            .left_0()
                            .top(px(-9.0))
                            .w_full()
                            .child(ui::thin_slider(
                                id.to_string(),
                                shown,
                                VOLUME,
                                r.quiet,
                                th,
                                set,
                            )),
                    ),
                )
                .when_some(r.peak, |d, peak| {
                    d.child(
                        div().h(px(2.0)).rounded(px(1.0)).bg(th.hover).child(
                            div()
                                .h_full()
                                .w(relative(peak.clamp(0.0, 1.0)))
                                .bg(th.green),
                        ),
                    )
                }),
        )
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = &self.ctx.theme(cx);
        let s = &t().sound;
        let this = cx.entity().downgrade();
        let device = self
            .devices
            .iter()
            .find(|d| d.default)
            .map_or(s.speakers, |d| d.name);
        let master = Row {
            name: s.output.into(),
            volume: self.master,
            muted: self.muted,
            peak: None,
            quiet: false,
            strong: true,
            icon: Icon::Speaker(15.0),
        };
        let heard = if self.muted { 0.0 } else { self.master };
        let apps = self.apps.iter().enumerate().map(|(i, a)| {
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
            let system = a.id == audio::SYSTEM_SOUNDS;
            let r = Row {
                name: if system { s.system_sounds } else { a.name }.into(),
                volume: a.volume,
                muted: a.muted,
                peak: Some(if a.muted {
                    0.0
                } else {
                    a.peak * a.volume * heard
                }),
                quiet: !a.active,
                strong: false,
                icon: if system {
                    Icon::Speaker(14.0)
                } else {
                    let path = glint_apps::path_of(a.id).unwrap_or_default();
                    Icon::App(ui::app_tile(&path, a.name, 28.0))
                },
            };
            row(
                &format!("audio-{}", a.id),
                r,
                th,
                move |v, _, cx| {
                    set(
                        &|a| {
                            a.volume = v;
                            a.muted = false;
                        },
                        cx,
                    )
                },
                move |_, cx| set2(&|a| a.muted = !a.muted, cx),
            )
        });
        kit::panel(th)
            .px(px(18.0))
            .pt(px(18.0))
            .pb(px(14.0))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap(px(12.0))
                    .mb(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(tracked(
                                s.title,
                                Type::new(17.0, 700.0, -0.01),
                                th.fg,
                                window,
                            ))
                            .child(line(device, 12.0, 400.0, th.dim)),
                    )
                    .child(kit::link(
                        "audio-settings",
                        s.settings,
                        th.accent,
                        th,
                        |_, _| audio::open_settings(),
                    )),
            )
            .child(row(
                "audio-master",
                master,
                th,
                {
                    let this = this.clone();
                    move |v, _, cx| {
                        this.update(cx, |p, cx| {
                            p.master = v;
                            audio::set_master(v);
                            cx.notify();
                        })
                        .ok();
                    }
                },
                {
                    let this = this.clone();
                    move |_, cx| {
                        this.update(cx, |p, cx| {
                            p.muted = !p.muted;
                            audio::mute_master(p.muted);
                            cx.notify();
                        })
                        .ok();
                    }
                },
            ))
            .child(
                div()
                    .flex_none()
                    .h(px(1.0))
                    .mt(px(10.0))
                    .mb(px(6.0))
                    .bg(th.surface_stroke),
            )
            .child(if self.apps.is_empty() {
                line(s.silent, 12.0, 400.0, th.dim)
                    .mt(px(14.0))
                    .text_center()
                    .into_any_element()
            } else {
                // Room for the knobs at the edges of the scroll area.
                div()
                    .id("audio-apps")
                    .flex_1()
                    .min_h_0()
                    .mx(px(-4.0))
                    .px(px(4.0))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .children(apps)
                    .into_any_element()
            })
    }
}
