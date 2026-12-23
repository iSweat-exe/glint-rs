// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! CPU, RAM, Top CPU, Top RAM, Storage, Network, Temperature.

use std::f32::consts::PI;

use glint_i18n::fmt;
use glint_platform::process;
use glint_system::{hardware, processes};
use glint_ui::{self as ui, zpx};
use gpui::{
    AnyElement, Hsla, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _,
};

use crate::face::{Face, bytes, num, speed, tr};
use crate::kit::{self, draw_over};
use crate::probe;

/// A ring with its label and value; wider, a sparkline or a detail
/// (Meter.tsx). `value` is 0..1.
fn meter(
    f: &Face,
    value: Option<f32>,
    label: &str,
    detail: Option<String>,
    history: &[f32],
) -> AnyElement {
    let v = value.unwrap_or(0.0);
    let text = value.map_or("--".into(), |v| format!("{:.0}", v * 100.0));
    let th = f.th;
    let tint = if v >= 0.9 {
        th.red
    } else if v >= 0.75 {
        th.orange
    } else {
        th.accent
    };
    if f.small() {
        return kit::tile(th)
            .justify_center()
            .child(
                kit::ring(v, 50.0, 4.5, th.hover, tint)
                    .flex_col()
                    .gap(zpx(1.0))
                    .child(f.t(label, 8.0, 600.0, 0.04, th.dim))
                    .child(f.fg(text, 14.0, 700.0, -0.02)),
            )
            .into_any_element();
    }
    kit::tile(th)
        .gap(zpx(9.0))
        .pl(zpx(9.0))
        .pr(zpx(10.0))
        .child(kit::ring(v, 46.0, 4.5, th.hover, tint))
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(zpx(2.0))
                .child(f.t(label, 9.5, 600.0, 0.02, th.dim))
                .child(
                    div()
                        .flex()
                        .items_end()
                        .gap(zpx(1.0))
                        .child(f.fg(text, 19.0, 700.0, -0.03))
                        .child(div().pb(zpx(1.5)).child(f.dim("%", 11.0, 600.0))),
                )
                .child(match detail {
                    Some(d) => f.dim(d, 8.5, 500.0),
                    None => kit::sparkline(history, 62.0, 12.0, 1.0, tint, false),
                }),
        )
        .into_any_element()
}

pub fn cpu(f: &mut Face) -> AnyElement {
    if f.sample {
        let history = [12, 18, 15, 22, 30, 24, 19, 16, 21, 17, 14, 16].map(|v| v as f32 / 100.0);
        return meter(f, Some(0.16), "CPU", None, &history);
    }
    let s = hardware::snapshot();
    let history = s.as_ref().map_or(&[][..], |s| &s.cpu_history);
    meter(f, s.as_ref().map(|s| s.cpu), "CPU", None, history)
}

pub fn ram(f: &mut Face) -> AnyElement {
    let (used, total) = if f.sample {
        (Some(11.0), 15.3)
    } else {
        match hardware::snapshot() {
            Some(s) => (Some(s.memory_used_gb), s.memory_total_gb),
            None => (None, 1.0),
        }
    };
    let detail = used.map_or(" ".into(), |u| {
        format!(
            "{} {} {} GB",
            num(u.into(), 1),
            tr("of", "sur"),
            num(total.into(), 1)
        )
    });
    meter(f, used.map(|u| u / total), "RAM", Some(detail), &[])
}

/// A process: its name, its exe, its value, a colour instead of its icon.
type Row = (String, String, String, Option<u32>);

fn top(f: &Face, rows: Vec<Row>) -> AnyElement {
    let th = f.th;
    let el = kit::tile(th)
        .flex_col()
        .items_start()
        .justify_center()
        .gap(zpx(1.0))
        .pl(zpx(12.0))
        .pr(zpx(13.0))
        .when(rows.is_empty(), |d| {
            d.child(f.dim(tr("Measuring…", "Mesure…"), 11.0, 400.0))
        })
        .children(rows.into_iter().take(3).map(|(name, path, value, color)| {
            div()
                .w_full()
                .h(zpx(16.0))
                .flex()
                .items_center()
                .gap(zpx(7.0))
                .child(match color {
                    Some(c) => div()
                        .size(zpx(12.0))
                        .flex_none()
                        .rounded(zpx(3.5))
                        .bg(kit::hex(c))
                        .into_any_element(),
                    None => ui::app_tile(&path, &name, 12.0),
                })
                .child(f.cut(name, 11.5, 600.0, th.fg).flex_1())
                .child(f.fg(value, 11.5, 700.0, 0.0))
        }));
    kit::press_tile(f, el, |_, _| process::open("taskmgr.exe")).into_any_element()
}

fn percent(v: f32) -> String {
    let v = v * 100.0;
    if v >= 10.0 {
        format!("{v:.0}%")
    } else {
        format!("{v:.1}%")
    }
}

const EXAMPLES: [(&str, u32); 3] = [
    ("Google Chrome", 0x1a73e8),
    ("Visual Studio Code", 0x0078d4),
    ("Spotify", 0x1db954),
];

fn examples(values: [&str; 3]) -> Vec<Row> {
    EXAMPLES
        .iter()
        .zip(values)
        .map(|((name, color), v)| (name.to_string(), String::new(), v.into(), Some(*color)))
        .collect()
}

pub fn top_cpu(f: &mut Face) -> AnyElement {
    if f.sample {
        return top(f, examples(["15%", "6.2%", "1.4%"]));
    }
    let top_ = processes::top().unwrap_or_default();
    let rows = top_.cpu.iter();
    top(
        f,
        rows.map(|p| (p.name.clone(), p.path.clone(), percent(p.cpu), None))
            .collect(),
    )
}

pub fn top_ram(f: &mut Face) -> AnyElement {
    if f.sample {
        return top(f, examples(["2.4 GB", "812 MB", "340 MB"]));
    }
    let size = |mb: f32| {
        let v = f64::from(mb) * 1024.0 * 1024.0;
        if v >= 1e9 {
            format!("{:.1} GB", v / 1e9)
        } else {
            format!("{:.0} MB", v / 1e6)
        }
    };
    let top_ = processes::top().unwrap_or_default();
    let rows = top_.memory.iter();
    top(
        f,
        rows.map(|p| (p.name.clone(), p.path.clone(), size(p.memory_mb), None))
            .collect(),
    )
}

pub fn storage(f: &mut Face) -> AnyElement {
    let disk = if f.sample {
        Some((24e9, 476e9))
    } else {
        hardware::snapshot().and_then(|s| {
            let d = s.disks.first()?;
            let gb = 1024f64.powi(3);
            Some((
                f64::from(d.total_gb - d.used_gb) * gb,
                f64::from(d.total_gb) * gb,
            ))
        })
    };
    let used = disk.map_or(0.0, |(free, total)| (1.0 - free / total) as f32);
    let th = f.th;
    let (from, to) = if used >= 0.9 {
        (0xff6961, th.red)
    } else if used >= 0.75 {
        (0xffb340, th.orange)
    } else {
        (0x4cd964, th.green)
    };
    let value = disk.map_or("—".into(), |(free, _)| {
        let (v, u) = bytes(free);
        format!("{v} {u}")
    });
    kit::tile(th)
        .flex_col()
        .items_start()
        .justify_center()
        .gap(zpx(9.0))
        .px(zpx(14.0))
        .child(
            div()
                .flex()
                .items_end()
                .gap(zpx(5.0))
                .child(f.fg(value, 22.0, 700.0, -0.02))
                .child(
                    div()
                        .pb(zpx(1.5))
                        .child(f.dim(tr("free", "libres"), 14.0, 500.0)),
                ),
        )
        .child(kit::bar(
            used.max(0.02),
            7.0,
            th.hover,
            kit::across(kit::hex(from), to),
        ))
        .into_any_element()
}

pub fn network(f: &mut Face) -> AnyElement {
    let th = f.th;
    let (now, history) = if f.sample {
        let down = [20e3, 22e3, 60e3, 64e3, 120e3, 150e3];
        let up = [9e3, 12e3, 30e3, 52e3, 61e3];
        let history = (0..40usize)
            .map(|i| {
                (
                    i.checked_sub(34).map_or(4e3, |i| down[i]),
                    i.checked_sub(35).map_or(2.5e3, |i| up[i]),
                )
            })
            .collect();
        (Some((150e3, 61e3)), history)
    } else {
        match hardware::snapshot() {
            Some(s) => (
                Some((
                    f64::from(s.net_down_kbps) * 1024.0,
                    f64::from(s.net_up_kbps) * 1024.0,
                )),
                s.net_history
                    .iter()
                    .map(|(d, u)| (f64::from(*d) * 1024.0, f64::from(*u) * 1024.0))
                    .collect(),
            ),
            None => (None, Vec::new()),
        }
    };
    let max = history
        .iter()
        .map(|(d, u): &(f64, f64)| d.max(*u))
        .fold(1024.0, f64::max);
    let side = |v: Option<f64>| f.fg(v.map_or("—".into(), speed), 14.0, 700.0, 0.0);
    let (teal, purple) = (th.teal, th.purple);
    let seen = history.clone();
    kit::tile(th)
        .flex_col()
        .justify_center()
        .gap(zpx(8.0))
        .px(zpx(14.0))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(zpx(5.0))
                        .child(ui::glyph("net-down", 16.0, teal))
                        .child(side(now.map(|n| n.0))),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(zpx(5.0))
                        .child(side(now.map(|n| n.1)))
                        .child(ui::glyph("net-up", 16.0, purple)),
                ),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(zpx(22.0))
                .child(draw_over(move |p, w, h| {
                    if history.len() < 2 {
                        return;
                    }
                    let step = w / (history.len() - 1) as f32;
                    let line = |of: fn(&(f64, f64)) -> f64| -> Vec<(f32, f32)> {
                        history
                            .iter()
                            .enumerate()
                            .map(|(i, v)| {
                                let y = h - 1.5 - (of(v) / max) as f32 * (h - 3.0);
                                (i as f32 * step, y)
                            })
                            .collect()
                    };
                    p.line(&line(|v| v.1), 2.0, purple);
                    p.line(&line(|v| v.0), 2.0, teal);
                }))
                .children(probe::probe(f, "net", move |x| {
                    let n = seen.len();
                    if n < 2 {
                        return None;
                    }
                    let pos = probe::sample_pos(x, n);
                    let back = n - 1 - pos.round() as usize;
                    let down: Vec<f32> = seen.iter().map(|h| h.0 as f32).collect();
                    let up: Vec<f32> = seen.iter().map(|h| h.1 as f32).collect();
                    let title = if back == 0 {
                        tr("Now", "Maintenant").to_string()
                    } else {
                        fmt(tr("{}s ago", "il y a {} s"), &[&back])
                    };
                    Some((
                        Some(title),
                        format!(
                            "↓ {}   ↑ {}",
                            speed(f64::from(probe::lerp_at(&down, pos))),
                            speed(f64::from(probe::lerp_at(&up, pos)))
                        ),
                    ))
                })),
        )
        .into_any_element()
}

pub fn temperature(f: &mut Face) -> AnyElement {
    let th = f.th;
    let (temp, cpu, ram) = if f.sample {
        (Some(58.0), Some(0.23), Some(0.65))
    } else {
        hardware::want_temperatures();
        let s = hardware::snapshot();
        (
            s.as_ref().and_then(|s| s.cpu_temp),
            s.as_ref().map(|s| s.cpu),
            s.as_ref().map(|s| s.memory_used_gb / s.memory_total_gb),
        )
    };
    let color = match temp.unwrap_or(0.0) {
        v if v >= 85.0 => th.red,
        v if v >= 70.0 => th.orange,
        _ => th.green,
    };
    let frac = temp.map_or(0.0, |v| ((v - 20.0) / 80.0).clamp(0.0, 1.0));
    let track = th.strong;
    let bar = |label: &str, v: Option<f32>| {
        div()
            .w_full()
            .flex()
            .items_center()
            .gap(zpx(8.0))
            .child(div().w(zpx(34.0)).child(f.dim(label, 13.0, 700.0)))
            .child(div().flex_1().min_w_0().child(kit::bar(
                v.unwrap_or(0.0).max(0.04),
                5.0,
                th.hover,
                th.accent,
            )))
            .child(div().w(zpx(38.0)).flex().justify_end().child(f.fg(
                v.map_or("—".into(), |v| format!("{:.0}%", v * 100.0)),
                14.0,
                700.0,
                0.0,
            )))
    };
    kit::tile(th)
        .gap(zpx(12.0))
        .pl(zpx(8.0))
        .pr(zpx(14.0))
        .child(
            div()
                .relative()
                .size(zpx(52.0))
                .flex_none()
                .child(kit::draw(52.0, 52.0, move |p| {
                    // 270° with the gap at the bottom.
                    let from = -0.75 * PI;
                    let sweep = 1.5 * PI;
                    let arc = |p: &mut kit::Pen, f: f32, color: Hsla| {
                        p.arc((26.0, 26.0), 23.5, (from, from + sweep * f), 5.0, color)
                    };
                    arc(p, 1.0, track);
                    if frac > 0.0 {
                        arc(p, frac, color);
                    }
                }))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .w_full()
                        .h(zpx(46.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(f.fg(
                            temp.map_or("—".into(), |v| format!("{v:.0}°")),
                            17.0,
                            700.0,
                            -0.02,
                        )),
                )
                .child(
                    div()
                        .absolute()
                        .bottom(zpx(-1.0))
                        .left(zpx(-6.0))
                        .right(zpx(-6.0))
                        .flex()
                        .justify_center()
                        .child(match temp {
                            Some(_) => f.dim("CPU", 9.5, 700.0),
                            None => f.dim(tr("No sensor", "Pas de capteur"), 7.5, 700.0),
                        }),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(zpx(9.0))
                .child(bar("CPU", cpu))
                .child(bar("RAM", ram)),
        )
        .into_any_element()
}
