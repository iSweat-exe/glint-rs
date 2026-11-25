// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The battery: liquid, ring, core, dots and gauge.

use std::f32::consts::{PI, TAU};
use std::time::SystemTime;

use glint_i18n::duration;
use glint_system::hardware;
use glint_ui::{self as ui, zpx};
use gpui::{
    AnyElement, Div, Hsla, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _,
};

use crate::face::{Face, tr};
use crate::kit::{self, draw, draw_over};
use crate::metrics::ITEM_R;

#[derive(Clone, Copy)]
struct Reading {
    /// None: no battery.
    percent: Option<u32>,
    charging: bool,
    minutes_left: Option<u32>,
}

impl Reading {
    fn of(f: &Face, example: Reading) -> Reading {
        if f.sample {
            return example;
        }
        let b = hardware::snapshot().and_then(|s| s.battery.clone());
        Reading {
            percent: b.as_ref().map(|b| (b.level * 100.0).round() as u32),
            charging: b.as_ref().is_some_and(|b| b.charging),
            minutes_left: b.and_then(|b| b.minutes_left),
        }
    }

    fn level(&self) -> f32 {
        self.percent.map_or(1.0, |p| p.min(100) as f32 / 100.0)
    }

    fn number(&self) -> String {
        self.percent.map_or("AC".into(), |p| p.to_string())
    }

    fn low(&self) -> bool {
        self.percent.is_some_and(|p| p <= 20) && !self.charging
    }

    /// Green, or red when it is low.
    fn color(&self, f: &Face) -> Hsla {
        if self.low() { f.th.red } else { f.th.green }
    }

    fn line(&self) -> String {
        if self.percent.is_none() {
            return tr("No battery", "Pas de batterie").into();
        }
        if self.charging {
            return tr("Charging", "En charge").into();
        }
        match self.minutes_left {
            None => tr("On battery", "Sur batterie").into(),
            Some(m) => glint_i18n::fmt(tr("{} left", "{} restantes"), &[&duration(m)]),
        }
    }
}

const CHARGED: Reading = Reading {
    percent: Some(86),
    charging: false,
    minutes_left: None,
};

/// The percentage and what the battery does, on the wider tiles.
fn beside(f: &Face, r: &Reading, icon: Div) -> AnyElement {
    let small = f.small();
    kit::tile(f.th)
        .gap(zpx(10.0))
        .when(small, |d| d.justify_center())
        .when(!small, |d| d.px(zpx(10.0)))
        .child(icon)
        .when(!small, |d| {
            let value = r.percent.map_or("AC".into(), |p| format!("{p}%"));
            d.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(zpx(3.0))
                    .child(f.fg(value, 17.0, 700.0, 0.0))
                    .child(f.cut(r.line(), 10.0, 500.0, f.th.dim)),
            )
        })
        .into_any_element()
}

/// The level as a liquid, with a wave on it.
pub fn battery(f: &mut Face) -> AnyElement {
    let r = Reading::of(
        f,
        Reading {
            percent: Some(88),
            charging: true,
            ..CHARGED
        },
    );
    let low = r.low();
    let (top, bottom) = if low {
        (0xffb3ad, 0xff9a92)
    } else {
        (0x8fd0ff, 0x6bb8ff)
    };
    let fill: gpui::Background = if low {
        f.th.red.into()
    } else {
        kit::down(kit::hex(0x2b95ff), f.th.blue)
    };
    let level = r.level().max(0.08);
    // The wave goes by in 6 s.
    let phase = if f.sample {
        0.0
    } else {
        f.moving();
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0.0, |d| (d.as_millis() % 6000) as f32 / 6000.0)
    };
    let small = f.small();
    let white = gpui::white();
    let value = r.percent.map_or("AC".into(), |p| p.to_string());
    let sub = if r.percent.is_some() {
        r.line()
    } else {
        tr("Plugged in", "Branché").into()
    };
    kit::rounded_card(kit::down(kit::hex(top), kit::hex(bottom)))
        .flex_col()
        .justify_center()
        .when(small, |d| d.items_center())
        .when(!small, |d| d.pl(zpx(14.0)))
        .child(draw_over(move |p, w, h| {
            // The outline of the tile, under the wave.
            let edge = |x: f32| {
                let d = (x - ITEM_R).min(0.0).min(w - ITEM_R - x);
                ITEM_R - (ITEM_R * ITEM_R - d * d).max(0.0).sqrt()
            };
            let n = (w / 1.5) as usize;
            let at = |i: usize| w * i as f32 / n as f32;
            let mut points: Vec<(f32, f32)> = (0..=n)
                .map(|i| {
                    let x = at(i);
                    let a = TAU * (x / w + 2.0 * phase) / (4.0 / 3.0);
                    let wave = h * (1.0 - level) - 2.8 - 2.6 * a.sin();
                    (x, wave.max(edge(x)))
                })
                .collect();
            points.extend((0..=n).rev().map(|i| (at(i), h - edge(at(i)))));
            p.fill(&points, fill);
        }))
        .child(
            div()
                .relative()
                .flex()
                .items_end()
                .gap(zpx(1.0))
                .child(f.t(value, if small { 18.0 } else { 24.0 }, 700.0, -0.02, white))
                .when(!small && r.percent.is_some(), |d| {
                    d.child(div().pb(zpx(1.5)).child(f.t(
                        "%",
                        12.0,
                        600.0,
                        0.0,
                        white.opacity(0.85),
                    )))
                }),
        )
        .when(!small, |d| {
            d.child(div().relative().mt(zpx(4.0)).child(f.t(
                sub,
                9.5,
                600.0,
                0.0,
                white.opacity(0.9),
            )))
        })
        .into_any_element()
}

pub fn battery_ring(f: &mut Face) -> AnyElement {
    let r = Reading::of(
        f,
        Reading {
            charging: true,
            ..CHARGED
        },
    );
    let sparks = r.charging && r.percent.is_some();
    // A spark goes round in 2.6 s.
    let turn = if f.sample || !sparks {
        0.0
    } else {
        f.moving();
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0.0, |d| (d.as_millis() % 2600) as f32 / 2600.0 * TAU)
    };
    let icon = kit::ring(r.level(), 50.0, 5.5, f.th.strong, r.color(f))
        .gap(zpx(1.0))
        .when(sparks, |d| {
            d.child(
                draw(50.0, 50.0, move |p| {
                    let radius = (50.0 - 5.5) / 2.0;
                    for (i, o) in [0.25, 0.4, 0.6, 1.0].into_iter().enumerate() {
                        let a = (i as f32 - 3.0) * 0.16 + turn;
                        let size = if i == 3 { 2.6 } else { 1.4 + i as f32 * 0.25 };
                        p.disc(
                            (25.0 + radius * a.sin(), 25.0 - radius * a.cos()),
                            size,
                            kit::white(o),
                        );
                    }
                })
                .absolute()
                .top_0()
                .left_0(),
            )
        })
        .when(r.charging, |d| d.child(ui::glyph("bolt", 11.0, f.th.fg)))
        .child(f.fg(r.number(), 16.0, 700.0, -0.02));
    beside(f, &r, icon)
}

pub fn battery_core(f: &mut Face) -> AnyElement {
    let r = Reading::of(
        f,
        Reading {
            minutes_left: Some(150),
            ..CHARGED
        },
    );
    const CELLS: usize = 12;
    let lit = (r.level() * CELLS as f32).round() as usize;
    let (color, off) = (r.color(f), f.th.strong);
    // color-mix(currentColor 12%, #050a07).
    let core = {
        let (c, b): (gpui::Rgba, gpui::Rgba) = (color.into(), gpui::rgb(0x050a07));
        let mix = |a: f32, b: f32| a * 0.12 + b * 0.88;
        Hsla::from(gpui::Rgba {
            r: mix(c.r, b.r),
            g: mix(c.g, b.g),
            b: mix(c.b, b.b),
            a: 1.0,
        })
    };
    let icon = div()
        .relative()
        .size(zpx(54.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .child(
            draw(54.0, 54.0, move |p| {
                let c = (27.0, 27.0);
                for i in 0..CELLS {
                    let a = |n: usize| n as f32 / CELLS as f32 * TAU;
                    let arc = (a(i) + 0.16, a(i + 1) - 0.16);
                    p.arc(c, 24.0, arc, 3.4, if i < lit { color } else { off });
                }
                // Its glow.
                for i in 1..=5 {
                    let r = 16.6 + i as f32 * 0.9;
                    p.disc(c, r, color.opacity(0.10));
                }
                p.disc(c, 15.5, core);
                p.arc(c, 15.5, (0.0, TAU), 2.2, color);
            })
            .absolute()
            .top_0()
            .left_0(),
        )
        .child(f.t(r.number(), 14.0, 700.0, 0.0, gpui::white()));
    beside(f, &r, icon)
}

/// A font of 3 by 5 dots: rows top to bottom, 3 bits each (left = 4).
fn glyph(c: char) -> [u8; 5] {
    match c {
        '1' => [2, 6, 2, 2, 7],
        '2' => [7, 1, 7, 4, 7],
        '3' => [7, 1, 7, 1, 7],
        '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 7, 1, 7],
        '6' => [7, 4, 7, 5, 7],
        '7' => [7, 1, 2, 2, 2],
        '8' => [7, 5, 7, 5, 7],
        '9' => [7, 5, 7, 1, 7],
        'A' => [2, 5, 7, 5, 5],
        'C' => [7, 4, 4, 4, 7],
        _ => [7, 5, 5, 5, 7],
    }
}

pub fn battery_dots(f: &mut Face) -> AnyElement {
    let r = Reading::of(f, CHARGED);
    let cols = if f.small() { 7usize } else { 14 };
    let lit = (r.level() * (cols * 4) as f32).round() as usize;
    let (color, off) = (r.color(f), f.th.strong);
    let digits: Vec<[u8; 5]> = r.number().chars().map(glyph).collect();
    let (dot, gap) = (2.6, 0.8);
    let digit = 3.0 * dot + 2.0 * gap;
    let w = digits.len() as f32 * (digit + 2.0) - 2.0;
    kit::tile(f.th)
        .flex_col()
        .justify_center()
        .gap(zpx(5.0))
        .child(draw(w, 5.0 * dot + 4.0 * gap, move |p| {
            for (d, rows) in digits.iter().enumerate() {
                for (y, row) in rows.iter().enumerate() {
                    for x in 0..3 {
                        if row & (4 >> x) != 0 {
                            let left = d as f32 * (digit + 2.0) + x as f32 * (dot + gap);
                            let top = y as f32 * (dot + gap);
                            p.rect((left, top, dot, dot), dot / 2.0, color);
                        }
                    }
                }
            }
        }))
        .child(draw(cols as f32 * 7.3 - 2.3, 4.0 * 7.3 - 2.3, move |p| {
            for i in 0..cols * 4 {
                let (x, y) = (i % cols, i / cols);
                // From the bottom row up.
                let on = (3 - y) * cols + x < lit;
                p.rect(
                    (x as f32 * 7.3, y as f32 * 7.3, 5.0, 5.0),
                    2.5,
                    if on { color } else { off },
                );
            }
        }))
        .into_any_element()
}

/// A car's fuel gauge.
pub fn battery_gauge(f: &mut Face) -> AnyElement {
    let r = Reading::of(f, CHARGED);
    const C: (f32, f32) = (27.0, 25.0);
    const R: f32 = 18.0;
    let (from, to) = (-125.0f32, 125.0f32);
    let needle = from + (to - from) * r.level();
    let (red, orange, fg, dim, tile) = (f.th.red, f.th.orange, f.th.fg, f.th.dim, f.th.surface);
    let at = |deg: f32, r: f32| {
        let a = deg * PI / 180.0;
        (C.0 + r * a.sin(), C.1 - r * a.cos())
    };
    let label = |s: &str, x: f32| {
        div()
            .absolute()
            .left(zpx(x))
            .top(zpx(C.1 + 6.5 - 5.9))
            .child(f.dim(s, 6.5, 700.0))
    };
    let icon = div()
        .w(zpx(54.0))
        .flex_none()
        .flex()
        .flex_col()
        .items_center()
        .child(
            div()
                .relative()
                .child(draw(54.0, 34.0, move |p| {
                    let a = |deg: f32| deg * PI / 180.0;
                    // The arc's angles are from the top: negative is the left.
                    p.arc(C, R, (a(from), a(from + 32.0)), 2.6, red);
                    for i in 0..7 {
                        let deg = from + 45.0 + (to - from - 45.0) * i as f32 / 6.0;
                        p.line(&[at(deg, R - 2.4), at(deg, R + 1.2)], 1.5, fg.opacity(0.85));
                    }
                    p.line(&[C, at(needle, R - 3.0)], 1.8, orange);
                    p.disc(C, 2.8, tile);
                    p.arc(C, 2.8, (0.0, TAU), 1.4, dim);
                }))
                .child(label("E", C.0 - 12.5))
                .child(label("F", C.0 + 8.5)),
        )
        .child(
            div()
                .relative()
                .mt(zpx(-3.0))
                .child(f.fg(r.number(), 14.0, 700.0, 0.0))
                .child(
                    div()
                        .absolute()
                        .left(zpx(24.0))
                        .top(zpx(5.0))
                        .size(zpx(4.5))
                        .rounded_full()
                        .bg(r.color(f)),
                ),
        );
    beside(f, &r, icon)
}
