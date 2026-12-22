// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Now Playing in its four layouts, Audio Output, Microphone.

use std::sync::Arc;
use std::time::Duration;

use glint_controls as controls;
use glint_i18n::{percent, t};
use glint_media::audio;
use glint_media::playback::{self, Control};
use glint_ui::{self as ui, Fit, Photo, motion, zoomed, zpx};
use gpui::{
    AnyElement, App, Div, InteractiveElement, IntoElement, ParentElement, SharedString, Stateful,
    Styled, Window, div, prelude::FluentBuilder as _, relative,
};

use crate::face::{Face, again, tr};
use crate::kit;
use crate::model::Size;

/// What plays, as the widgets show it.
struct Playing {
    there: bool,
    title: String,
    subtitle: String,
    art: Option<Arc<Vec<u8>>>,
    /// The example's cover.
    sample_art: bool,
    playing: bool,
    /// 0..1; none: the app does not say how long it is.
    frac: Option<f32>,
    can_next: bool,
    can_previous: bool,
}

impl Playing {
    fn of(f: &Face, cover: bool) -> Playing {
        if f.sample {
            let (title, artist, at) = if cover {
                ("Golden Hour Drive", "Nova Lane", 71.0)
            } else {
                ("Afterglow", "Lumen", 64.0)
            };
            return Playing {
                there: true,
                title: title.into(),
                subtitle: artist.into(),
                art: None,
                sample_art: cover,
                playing: cover,
                frac: Some(at / 214.0),
                can_next: true,
                can_previous: true,
            };
        }
        let Some(n) = playback::media().and_then(|m| m.playing.clone()) else {
            return Playing {
                there: false,
                title: t().p.nothing_playing.into(),
                subtitle: tr(
                    "Play something to see it here",
                    "Lancez quelque chose pour le voir ici",
                )
                .into(),
                art: None,
                sample_art: false,
                playing: false,
                frac: None,
                can_next: false,
                can_previous: false,
            };
        };
        if n.playing {
            again(Duration::from_millis(500));
        }
        let frac = (n.duration_s > 0).then(|| n.position_s() as f32 / n.duration_s as f32);
        Playing {
            there: true,
            subtitle: if n.artist.is_empty() {
                n.app.clone()
            } else {
                n.artist.clone()
            },
            title: n.title.clone(),
            art: n.artwork.clone(),
            sample_art: false,
            playing: n.playing,
            frac,
            can_next: n.can_skip_next,
            can_previous: n.can_skip_previous,
        }
    }

    fn icon(&self) -> &'static str {
        if self.playing { "pause" } else { "play" }
    }
}

fn cover(f: &Face, p: &Playing, side: f32, r: f32) -> Div {
    let base = div()
        .relative()
        .size(zpx(side))
        .flex_none()
        .rounded(zpx(r))
        .bg(f.th.hover);
    match &p.art {
        Some(file) => base.child(ui::photo(Photo::Bytes(file.clone()), Fit::Cover, zoomed(r))),
        None if p.sample_art => base.child(ui::picture("sample-cover", side)),
        None => base.child(ui::picture("vinyl", side)),
    }
}

/// A control: a click on it is its own, even when the app cannot do it now.
fn control(
    f: &Face,
    id: &'static str,
    icon: &str,
    side: f32,
    (fill, hover): (bool, bool),
    can: bool,
    what: Control,
) -> Stateful<Div> {
    let th = f.th;
    let (bg, strong) = (th.hover, th.strong);
    let shade = if fill { strong } else { bg };
    let el = div()
        .size(zpx(side))
        .flex_none()
        .rounded_full()
        .when(fill, |d| d.bg(bg))
        .flex()
        .items_center()
        .justify_center()
        .child(match icon {
            "play" | "pause" => {
                motion::swap("swap", icon == "pause", ("play", "pause"), 15.0, th.fg)
                    .into_any_element()
            }
            _ => ui::glyph(icon, 15.0, th.fg).into_any_element(),
        });
    kit::press(f, id, el, move |_, _| {
        if can {
            playback::control(what);
        }
    })
    .when(!can, |d| d.opacity(0.35))
    .when(can && f.live && hover, |d| d.hover(move |s| s.bg(shade)))
}

fn texts(f: &Face, p: &Playing) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(zpx(4.0))
        .child(f.cut(p.title.clone(), 12.5, 650.0, f.th.fg))
        .child(f.cut(p.subtitle.clone(), 10.5, 500.0, f.th.dim))
}

#[derive(Clone, Copy, PartialEq)]
enum Layout {
    Full,
    Compact,
    Bar,
}

fn playing(f: &mut Face, layout: Layout) -> AnyElement {
    let p = Playing::of(f, layout == Layout::Full);
    let th = f.th;
    let large = f.size == Size::Large;
    let wide = layout == Layout::Full && f.xlarge();
    let group: SharedString = format!("np-{}", f.at.key).into();
    let side = |f: &Face, id, icon, can, what| {
        // Seen while the cursor is on the widget.
        let group = group.clone();
        control(f, id, icon, 28.0, (false, true), can, what)
            .opacity(0.0)
            .group_hover(group, |s| s.opacity(1.0))
    };
    let previous = wide.then(|| side(f, "previous", "previous", p.can_previous, Control::Previous));
    let next = match layout {
        Layout::Full if wide => Some(side(f, "next", "next", p.can_next, Control::Next)),
        Layout::Bar => Some(control(
            f,
            "next",
            "next",
            26.0,
            (false, false),
            p.can_next,
            Control::Next,
        )),
        _ => None,
    };
    let play = control(
        f,
        "play",
        p.icon(),
        32.0,
        (true, true),
        p.there,
        Control::PlayPause,
    );
    let (art, r) = if large { (44.0, 10.0) } else { (48.0, 11.0) };
    let bar = p.frac.filter(|_| layout == Layout::Bar);
    kit::tile(th)
        .group(group)
        .gap(zpx(if large { 8.0 } else { 10.0 }))
        .pl(zpx(8.0))
        .pr(zpx(10.0))
        .child(cover(f, &p, art, r))
        .child(texts(f, &p).when_some(bar, |d, frac| {
            d.child(
                div()
                    .mt(zpx(3.0))
                    .w_full()
                    .h(zpx(3.0))
                    .rounded(zpx(2.0))
                    .bg(th.strong)
                    .child(
                        div()
                            .h_full()
                            .w(relative(frac.clamp(0.0, 1.0)))
                            .rounded(zpx(2.0))
                            .bg(th.fg),
                    ),
            )
        }))
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(zpx(if wide { 6.0 } else { 4.0 }))
                .children(previous)
                .child(play)
                .children(next),
        )
        .into_any_element()
}

pub fn now_playing(f: &mut Face) -> AnyElement {
    playing(f, Layout::Full)
}

pub fn now_playing_compact(f: &mut Face) -> AnyElement {
    playing(f, Layout::Compact)
}

pub fn now_playing_bar(f: &mut Face) -> AnyElement {
    playing(f, Layout::Bar)
}

/// A ring of the progress around play or pause: one big button, small.
pub fn now_playing_mini(f: &mut Face) -> AnyElement {
    let p = Playing::of(f, false);
    let th = f.th;
    let small = f.small();
    let ring = kit::ring(p.frac.unwrap_or(0.0), 46.0, 4.0, th.strong, th.fg).child(motion::swap(
        "swap",
        p.playing,
        ("play", "pause"),
        18.0,
        th.fg,
    ));
    let el = kit::tile(th)
        .when(small, |d| d.justify_center())
        .when(!small, |d| d.pl(zpx(6.0)).pr(zpx(10.0)).gap(zpx(8.0)))
        .child(ring)
        .when(!small, |d| d.child(texts(f, &p)));
    if !small {
        return el.into_any_element();
    }
    let there = p.there;
    kit::press_tile(f, el, move |_, _| {
        if there {
            playback::control(Control::PlayPause);
        }
    })
    .into_any_element()
}

/// Scrolling changes the volume, 2 % at a time.
fn scrolls(f: &Face, el: Div, volume: Option<f32>) -> AnyElement {
    let Some(v) = volume.filter(|_| f.live) else {
        return el.into_any_element();
    };
    el.id("volume")
        .on_scroll(move |e, window: &mut Window, cx: &mut App| {
            cx.stop_propagation();
            let y = f32::from(e.delta.pixel_delta(window.line_height()).y);
            let step = if y > 0.0 { 0.02 } else { -0.02 };
            if y != 0.0 {
                audio::set_master((v + step).clamp(0.0, 1.0));
            }
        })
        .into_any_element()
}

pub fn audio_output(f: &mut Face) -> AnyElement {
    let (name, volume, muted) = if f.sample {
        (
            tr("Speakers", "Haut-parleurs").to_string(),
            Some(0.62),
            false,
        )
    } else {
        match audio::output() {
            Some(o) => {
                let name = if o.device.is_empty() {
                    tr("Speakers", "Haut-parleurs").into()
                } else {
                    o.device
                };
                (name, Some(if o.muted { 0.0 } else { o.volume }), o.muted)
            }
            None => (tr("No output", "Aucune sortie").into(), None, false),
        }
    };
    let th = f.th;
    let icon = if muted { "speaker-muted" } else { "speaker" };
    let v = volume.unwrap_or(0.0);
    match f.size {
        Size::Small => {
            let color = if muted { th.faint } else { th.blue };
            let el = kit::tile(th).justify_center().child(
                kit::ring(v, 44.0, 4.0, th.hover, color).child(ui::glyph(icon, 16.0, th.fg)),
            );
            scrolls(f, el, volume)
        }
        Size::Medium => {
            let label = match volume {
                None => "—".into(),
                Some(_) if muted => tr("Muted", "Muet").to_string(),
                Some(v) => percent((v * 100.0).round() as i64),
            };
            let el = kit::tile(th)
                .gap(zpx(9.0))
                .px(zpx(12.0))
                .child(
                    div()
                        .size(zpx(32.0))
                        .flex_none()
                        .rounded_full()
                        .bg(if muted { th.strong } else { th.blue })
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(ui::glyph(
                            icon,
                            15.0,
                            if muted { th.dim } else { gpui::white() },
                        )),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(zpx(5.0))
                        .child(f.fg(label, 14.0, 700.0, 0.0))
                        .child(kit::bar(v, 4.0, th.strong, th.blue)),
                );
            scrolls(f, el, volume)
        }
        _ => {
            let icon = div()
                .size(zpx(20.0))
                .flex_none()
                .rounded_full()
                .bg(th.hover)
                .flex()
                .items_center()
                .justify_center()
                .child(ui::glyph(icon, 13.0, th.dim))
                .into_any_element();
            kit::slider_card(f, icon, &name, volume, th.blue, |v, _, _| {
                audio::set_master(v)
            })
        }
    }
}

pub fn microphone(f: &mut Face) -> AnyElement {
    let (mic, sound) = if f.sample {
        (false, false)
    } else {
        (
            controls::controls().and_then(|c| c.mic_muted) == Some(true),
            audio::output().is_some_and(|o| o.muted),
        )
    };
    let th = f.th;
    let button = |id: &'static str, icon: &str, off: bool, run: Box<dyn Fn()>| {
        let strong = th.strong;
        kit::press(
            f,
            id,
            div()
                .size(zpx(48.0))
                .flex_none()
                .rounded_full()
                .bg(if off { th.red } else { th.hover })
                .flex()
                .items_center()
                .justify_center()
                .child(ui::glyph(icon, 22.0, kit::on_disc(off, th))),
            move |_, _| run(),
        )
        .when(!off && f.live, |d| d.hover(move |s| s.bg(strong)))
    };
    kit::tile(th)
        .justify_center()
        .gap(zpx(if f.size == Size::Large { 18.0 } else { 8.0 }))
        .child(button(
            "mic",
            if mic { "mic-off" } else { "mic" },
            mic,
            Box::new(controls::toggle_mic),
        ))
        .child(button(
            "sound",
            if sound {
                "headphones-off"
            } else {
                "headphones"
            },
            sound,
            Box::new(move || audio::mute_master(!sound)),
        ))
        .into_any_element()
}
