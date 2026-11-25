// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Timer, Stopwatch, Focus Timer. They run while the dock is hidden: they are
//! made of times, not of frames. They end with Glint.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use glint_core::feed;
use glint_i18n::fmt;
use glint_platform::time::unix_ms;
use glint_ui::{self as ui, zpx};
use gpui::{
    AnyElement, Div, Hsla, InteractiveElement, IntoElement, ParentElement, Stateful, Styled, div,
    prelude::FluentBuilder as _,
};

use crate::face::{Face, again, tr};
use crate::kit;
use crate::model::Size;

thread_local! {
    static TIMERS: RefCell<HashMap<&'static str, Timer>> = RefCell::default();
    static WATCHES: RefCell<HashMap<&'static str, Watch>> = RefCell::default();
    static ROUNDS: RefCell<HashMap<&'static str, Round>> = RefCell::default();
}

/// Drawn again when `ms` goes to the next whole second.
fn tick(ms: i64) {
    again(Duration::from_millis((ms.rem_euclid(1000) + 15) as u64));
}

/// "1:05", "1:02:03".
fn clock(seconds: i64) -> String {
    let (h, m, s) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// A round 40 px button.
fn round(
    f: &Face,
    id: &'static str,
    icon: &str,
    size: f32,
    (bg, fg): (Hsla, Hsla),
    run: impl Fn() + 'static,
) -> Stateful<Div> {
    let el = div()
        .size(zpx(40.0))
        .flex_none()
        .rounded_full()
        .bg(bg)
        .flex()
        .items_center()
        .justify_center()
        .child(ui::glyph(icon, size, fg));
    kit::press(f, id, el, move |_, _| {
        run();
        feed::changed();
    })
    .hover(|s| s.opacity(0.9))
}

/// The tile's outline, burning down with the time left (ProgressBorder.tsx).
fn border(progress: f32, color: Hsla) -> impl IntoElement {
    let p = progress.clamp(0.0, 1.0);
    kit::draw_over(move |pen, w, h| {
        let r = crate::metrics::ITEM_R - 1.0;
        let (l, t, rr, b) = (1.0, 1.0, w - 1.0, h - 1.0);
        let mut points = vec![(w / 2.0, t)];
        let mut corner = |cx: f32, cy: f32, from: f32| {
            for i in 0..=12 {
                let a = (from + 90.0 * i as f32 / 12.0).to_radians();
                points.push((cx + r * a.sin(), cy - r * a.cos()));
            }
        };
        corner(rr - r, t + r, 0.0);
        corner(rr - r, b - r, 90.0);
        corner(l + r, b - r, 180.0);
        corner(l + r, t + r, 270.0);
        points.push((w / 2.0, t));
        pen.stroke(&points, 2.0, color.opacity(0.18), false, false);
        if p <= 0.0 {
            return;
        }
        let dist = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
        let whole: f32 = points.windows(2).map(|s| dist(s[0], s[1])).sum();
        let mut left = whole * p;
        let mut part = vec![points[0]];
        for s in points.windows(2) {
            let d = dist(s[0], s[1]);
            if d >= left {
                let k = left / d.max(1e-6);
                part.push((
                    s[0].0 + (s[1].0 - s[0].0) * k,
                    s[0].1 + (s[1].1 - s[0].1) * k,
                ));
                break;
            }
            part.push(s[1]);
            left -= d;
        }
        pen.line(&part, 2.0, color);
    })
}

/// The tint of a tile whose timer runs.
fn glow(color: Hsla, alpha: f32) -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .rounded(zpx(crate::metrics::ITEM_R))
        .bg(color.opacity(alpha))
}

#[derive(Clone, Copy)]
struct Timer {
    /// Ms since 1970, running.
    ends: Option<i64>,
    /// Ms, stopped.
    left: i64,
    full: i64,
}

pub fn timer(f: &mut Face) -> AnyElement {
    let full = (f.number("minutes").max(1.0) * 60_000.0) as i64;
    let key = f.at.key;
    let fresh = Timer {
        ends: None,
        left: full,
        full,
    };
    let mut t = if f.sample {
        fresh
    } else {
        TIMERS.with_borrow(|m| m.get(key).copied()).unwrap_or(fresh)
    };
    // Another duration in the settings, while it waits.
    if t.full != full && t.ends.is_none() {
        t = fresh;
        TIMERS.with_borrow_mut(|m| m.insert(key, t));
    }
    let ms = match t.ends {
        Some(at) => (at - unix_ms()).max(0),
        None => t.left,
    };
    if t.ends.is_some() && ms == 0 {
        t = fresh;
        TIMERS.with_borrow_mut(|m| m.insert(key, t));
    }
    let running = t.ends.is_some();
    if running {
        tick(ms);
    }
    let th = f.th;
    let accent = th.accent;
    let put = move |t: Timer| {
        TIMERS.with_borrow_mut(|m| m.insert(key, t));
    };
    let play = round(
        f,
        "play",
        if running { "w-pause" } else { "w-play" },
        16.0,
        (accent, gpui::white()),
        move || {
            let now = unix_ms();
            put(match t.ends {
                Some(at) => Timer {
                    ends: None,
                    left: (at - now).max(0),
                    ..t
                },
                None => Timer {
                    ends: Some(now + t.left),
                    ..t
                },
            });
        },
    );
    let time = div()
        .id("time")
        .child(f.t(clock((ms + 999) / 1000), 27.0, 700.0, -0.02, th.fg))
        .when(f.live, |d| {
            // Twice: from the start.
            d.on_mouse_down(gpui::MouseButton::Left, move |e, _, _| {
                if e.click_count == 2 {
                    put(fresh);
                    feed::changed();
                }
            })
        });
    kit::tile(th)
        .justify_between()
        .gap(zpx(8.0))
        .pl(zpx(14.0))
        .pr(zpx(10.0))
        .child(border(ms as f32 / full as f32, accent))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(zpx(3.0))
                .child(f.t(tr("Timer", "Minuteur"), 12.0, 700.0, 0.0, accent))
                .child(time),
        )
        .child(play)
        .into_any_element()
}

#[derive(Clone, Default)]
struct Watch {
    started: Option<i64>,
    /// Ms before it started.
    base: i64,
    /// Ms at each lap.
    laps: Vec<i64>,
}

/// "0:05.3".
fn tenths(ms: i64) -> String {
    format!("{}.{}", clock(ms / 1000), ms % 1000 / 100)
}

pub fn stopwatch(f: &mut Face) -> AnyElement {
    let key = f.at.key;
    let w = if f.sample {
        Watch::default()
    } else {
        WATCHES
            .with_borrow(|m| m.get(key).cloned())
            .unwrap_or_default()
    };
    let running = w.started.is_some();
    let ms = w.base + w.started.map_or(0, |at| unix_ms() - at);
    if running {
        tick(999 - ms.rem_euclid(1000));
    }
    let th = f.th;
    let orange = th.orange;
    let change = move |f: &dyn Fn(&mut Watch)| {
        WATCHES.with_borrow_mut(|m| f(m.entry(key).or_default()));
    };
    let splits: Vec<i64> = w
        .laps
        .iter()
        .enumerate()
        .map(|(i, at)| at - i.checked_sub(1).map_or(0, |p| w.laps[p]))
        .collect();
    let lap_n = |n: usize| fmt(tr("Lap {}", "Tour {}"), &[&n]);
    let play = round(
        f,
        "play",
        if running { "w-pause" } else { "w-play" },
        16.0,
        (orange, gpui::white()),
        move || {
            change(&|w| match w.started.take() {
                Some(at) => w.base += unix_ms() - at,
                None => w.started = Some(unix_ms()),
            })
        },
    );
    let second = (running || ms > 0).then(|| {
        round(
            f,
            "second",
            if running { "flag" } else { "w-reset" },
            16.0,
            (th.hover, th.fg),
            move || {
                change(&|w| match w.started {
                    Some(at) => w.laps.push(w.base + unix_ms() - at),
                    None => *w = Watch::default(),
                })
            },
        )
    });
    let wide = f.xlarge();
    let last = splits.last().filter(|_| !wide);
    kit::tile(th)
        .justify_between()
        .gap(zpx(8.0))
        .pl(zpx(14.0))
        .pr(zpx(10.0))
        .when(running, |d| d.child(glow(orange, 0.06)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(zpx(3.0))
                .child(
                    div()
                        .flex()
                        .items_end()
                        .gap(zpx(6.0))
                        .child(f.t(tr("Stopwatch", "Chronomètre"), 12.0, 700.0, 0.0, orange))
                        .when_some(last, |d, ms| {
                            d.child(f.dim(
                                format!("{} · {}", lap_n(splits.len()), tenths(*ms)),
                                10.0,
                                600.0,
                            ))
                        }),
                )
                .child(f.fg(clock(ms / 1000), 27.0, 700.0, -0.02)),
        )
        .when(wide && !splits.is_empty(), |d| {
            d.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(zpx(4.0))
                    .flex()
                    .flex_col()
                    .gap(zpx(4.0))
                    .children(splits.iter().enumerate().rev().take(3).enumerate().map(
                        |(row, (i, ms))| {
                            let color = if row == 0 { th.fg } else { th.dim };
                            div()
                                .flex()
                                .justify_between()
                                .child(f.t(lap_n(i + 1), 10.0, 600.0, 0.0, color))
                                .child(f.t(tenths(*ms), 10.0, 600.0, 0.0, color))
                        },
                    )),
            )
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(zpx(8.0))
                .children(second)
                .child(play),
        )
        .into_any_element()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Focus,
    Short,
    Long,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Round {
    phase: Phase,
    /// From 1.
    round: u32,
    ends: Option<i64>,
    left: i64,
    full: i64,
}

#[derive(Clone, Copy)]
struct Durations {
    focus: i64,
    short: i64,
    long: i64,
    rounds: u32,
}

impl Durations {
    fn of(&self, p: Phase) -> i64 {
        let minutes = match p {
            Phase::Focus => self.focus,
            Phase::Short => self.short,
            Phase::Long => self.long,
        };
        minutes.max(1) * 60_000
    }

    fn start(&self, phase: Phase, round: u32) -> Round {
        let full = self.of(phase);
        Round {
            phase,
            round,
            ends: None,
            left: full,
            full,
        }
    }

    /// The phase after this one, waiting.
    fn next(&self, r: &Round) -> Round {
        match r.phase {
            Phase::Focus if r.round >= self.rounds => self.start(Phase::Long, r.round),
            Phase::Focus => self.start(Phase::Short, r.round),
            Phase::Short => self.start(Phase::Focus, r.round + 1),
            Phase::Long => self.start(Phase::Focus, 1),
        }
    }
}

/// The focus rounds finished (start, end): what the Day Timeline shows.
pub(super) fn focus_rounds() -> Vec<(i64, i64)> {
    with_log(|log| log.clone())
}

fn with_log<T>(f: impl FnOnce(&mut Vec<(i64, i64)>) -> T) -> T {
    static LOG: Mutex<Option<Vec<(i64, i64)>>> = Mutex::new(None);
    let mut log = LOG.lock().unwrap_or_else(|e| e.into_inner());
    f(log.get_or_insert_with(|| {
        log_file()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|s| {
                s.lines()
                    .filter_map(|l| {
                        let (a, b) = l.split_once(' ')?;
                        Some((a.parse().ok()?, b.parse().ok()?))
                    })
                    .collect()
            })
            .unwrap_or_default()
    }))
}

fn log_file() -> Option<std::path::PathBuf> {
    glint_core::paths::local_dir().map(|d| d.join("focus-rounds.txt"))
}

/// Those of the last two days are kept.
fn log_round(start: i64, end: i64) {
    let text = with_log(|log| {
        log.retain(|r| r.1 > end - 2 * 86_400_000);
        log.push((start, end));
        let lines: Vec<String> = log.iter().map(|r| format!("{} {}", r.0, r.1)).collect();
        lines.join("\n")
    });
    if let Some(p) = log_file()
        && let Err(e) = std::fs::write(p, text)
    {
        log::warn!("focus rounds: {e}");
    }
}

pub fn pomodoro(f: &mut Face) -> AnyElement {
    let n = |k: &str| f.number(k).round();
    let d = Durations {
        focus: n("focus") as i64,
        short: n("short") as i64,
        long: n("long") as i64,
        rounds: n("rounds").max(1.0) as u32,
    };
    let key = f.at.key;
    let put = move |r: Round| {
        ROUNDS.with_borrow_mut(|m| m.insert(key, r));
    };
    let mut r = if f.sample {
        d.start(Phase::Focus, 1)
    } else {
        ROUNDS
            .with_borrow(|m| m.get(key).copied())
            .unwrap_or_else(|| d.start(Phase::Focus, 1))
    };
    let full = d.of(r.phase);
    // Other durations in the settings, while it waits.
    if r.full != full && r.ends.is_none() {
        if r.left == r.full || r.left > full {
            r.left = full;
        }
        r.full = full;
        put(r);
    }
    let mut ms = r.ends.map_or(r.left, |at| (at - unix_ms()).max(0));
    if let Some(end) = r.ends
        && ms == 0
    {
        if r.phase == Phase::Focus {
            log_round(end - full, end);
        }
        r = d.next(&r);
        put(r);
        ms = r.left;
    }
    let running = r.ends.is_some();
    if running {
        tick(ms);
    }
    let th = f.th;
    let focus = r.phase == Phase::Focus;
    let color = if focus { th.red } else { th.green };
    let label = match r.phase {
        Phase::Focus => tr("Focus", "Concentration"),
        Phase::Long => tr("Long break", "Pause longue"),
        Phase::Short => tr("Break", "Pause"),
    };
    let compact = f.size == Size::Medium;
    let seconds = (ms + 999) / 1000;
    let play = round(
        f,
        "play",
        if running { "w-pause" } else { "w-play" },
        16.0,
        (color, gpui::white()),
        move || {
            let now = unix_ms();
            put(match r.ends {
                Some(at) => Round {
                    ends: None,
                    left: (at - now).max(0),
                    ..r
                },
                None => Round {
                    ends: Some(now + r.left),
                    ..r
                },
            });
        },
    );
    let skip = (!compact).then(|| {
        round(f, "skip", "w-skip", 15.0, (th.hover, th.fg), move || {
            put(d.next(&r))
        })
    });
    kit::tile(th)
        .justify_between()
        .gap(zpx(8.0))
        .pl(zpx(if compact { 12.0 } else { 14.0 }))
        .pr(zpx(10.0))
        .when(running, |e| e.child(glow(color, 0.07)))
        .child(border(ms as f32 / r.full.max(1) as f32, color))
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(zpx(3.0))
                .child(
                    div()
                        .flex()
                        .items_end()
                        .gap(zpx(6.0))
                        .child(f.t(
                            label,
                            if label.len() > 9 { 9.5 } else { 12.0 },
                            600.0,
                            0.0,
                            color,
                        ))
                        .when(focus && !compact, |e| {
                            e.child(f.dim(format!("{}/{}", r.round, d.rounds), 12.0, 600.0))
                        }),
                )
                .child(f.fg(
                    format!("{:02}:{:02}", seconds / 60, seconds % 60),
                    if compact { 22.0 } else { 27.0 },
                    700.0,
                    -0.02,
                )),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(zpx(8.0))
                .children(skip)
                .child(play),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    const D: Durations = Durations {
        focus: 25,
        short: 5,
        long: 15,
        rounds: 2,
    };

    #[test]
    fn rounds_go_to_the_long_break_and_start_again() {
        let mut r = D.start(Phase::Focus, 1);
        let mut seen = Vec::new();
        for _ in 0..4 {
            r = D.next(&r);
            seen.push((r.phase, r.round));
        }
        assert_eq!(
            seen,
            [
                (Phase::Short, 1),
                (Phase::Focus, 2),
                (Phase::Long, 2),
                (Phase::Focus, 1)
            ]
        );
        assert_eq!(D.next(&D.start(Phase::Focus, 1)).left, 5 * 60_000);
    }

    #[test]
    fn times_are_written_short() {
        assert_eq!(clock(65), "1:05");
        assert_eq!(clock(3723), "1:02:03");
        assert_eq!(tenths(5_340), "0:05.3");
    }
}
