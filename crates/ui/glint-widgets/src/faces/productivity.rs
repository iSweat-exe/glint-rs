// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! To-dos, Notes, Calendar, Day Timeline, App Usage, Clipboard History, the
//! Widget Stack.

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use glint_clipboard as clipboard;
use glint_core::feed;
use glint_i18n::{duration, fmt, t};
use glint_media::playback;
use glint_online::{calendar, weather};
use glint_platform::time::{days_from_civil, local_of, unix_ms, unix_of_local};
use glint_settings::Value;
use glint_system::screen_time;
use glint_ui::{self as ui, zpx};
use gpui::{
    AnyElement, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder as _, relative,
};

use super::timers::focus_rounds;
use crate::face::{Face, Now, month_day, tr};
use crate::kit::{self, hex};
use crate::model::{Instance, Size, Widget};

/// The tasks, one per line.
fn lines(s: &str) -> Vec<String> {
    s.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

pub fn todos(f: &mut Face) -> AnyElement {
    let wide = f.xlarge();
    let (open, total): (Vec<String>, usize) = if f.sample {
        let mut all = vec![
            tr("Ship the 0.1.11 update", "Publier la mise à jour 0.1.11").to_string(),
            tr(
                "Reply to the design review",
                "Répondre à la revue de design",
            )
            .into(),
        ];
        all.truncate(if wide { 2 } else { 1 });
        (all, 4)
    } else {
        let items = lines(&f.text("items"));
        let done = f.kept_list("done");
        let total = items.len();
        (
            items.into_iter().filter(|i| !done.contains(i)).collect(),
            total,
        )
    };
    let th = f.th;
    let done = total - open.len().min(total);
    let frac = if total > 0 {
        done as f32 / total as f32
    } else {
        0.0
    };
    let first = open.first().cloned();
    let check = first.clone().map(|task| {
        let (saver, mut all) = (f.saver(), f.kept_list("done"));
        let items = lines(&f.text("items"));
        // Those no longer in the list are forgotten.
        all.retain(|d| items.contains(d));
        all.push(task);
        kit::press(
            f,
            "check",
            div()
                .size(zpx(15.0))
                .flex_none()
                .rounded_full()
                .border(zpx(1.8))
                .border_color(th.dim),
            move |_, cx| saver.keep("done", Value::List(all.clone()), cx),
        )
        .when(f.live, |d| d.hover(|s| s.bg(th.blue.opacity(0.5))))
    });
    let title = match &first {
        Some(s) => f.cut(s.clone(), 11.0, 600.0, th.fg),
        None if total > 0 => f.cut(tr("All done", "Tout est fait"), 11.0, 600.0, th.dim),
        None => f.cut(tr("Add a to-do", "Ajouter une tâche"), 11.0, 600.0, th.dim),
    };
    let edit = f.editor();
    kit::tile(th)
        .gap(zpx(10.0))
        .pl(zpx(13.0))
        .pr(zpx(10.0))
        .child(kit::ring(frac, 32.0, 4.0, th.strong, th.blue).child(f.fg(
            open.len().min(99).to_string(),
            13.0,
            700.0,
            0.0,
        )))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(zpx(4.0))
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(zpx(7.0))
                        .children(check)
                        .child(kit::press(
                            f,
                            "edit",
                            div().flex_1().min_w_0().child(title),
                            move |window, cx| edit(window, cx),
                        )),
                )
                .when_some(open.get(1).filter(|_| wide), |d, next| {
                    d.child(
                        div()
                            .pl(zpx(22.0))
                            .child(f.cut(next.clone(), 11.0, 500.0, th.dim)),
                    )
                }),
        )
        .into_any_element()
}

pub fn notes(f: &mut Face) -> AnyElement {
    let note = if f.sample {
        tr(
            "Meeting notes\nDiscuss launch timeline and assign owners for each workstream.",
            "Notes de réunion\nDiscuter du calendrier de lancement et désigner un responsable pour chaque chantier.",
        )
        .to_string()
    } else {
        f.text("note")
    };
    let mut parts = lines(&note).into_iter();
    let title = parts.next();
    let body = parts.collect::<Vec<_>>().join(" ");
    let th = f.th;
    let under = if !body.is_empty() {
        body
    } else if title.is_some() {
        tr("No additional text", "Pas d'autre texte").into()
    } else {
        tr(
            "Click the pencil to write",
            "Cliquez sur le crayon pour écrire",
        )
        .into()
    };
    let edit = f.editor();
    kit::tile(th)
        .gap(zpx(10.0))
        .px(zpx(10.0))
        .child(ui::picture("notes", 44.0))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(zpx(2.0))
                .child(match title {
                    Some(s) => f.cut(s, 13.0, 700.0, th.fg),
                    None => f.cut(tr("New note", "Nouvelle note"), 13.0, 700.0, th.dim),
                })
                .child(
                    ui::text(under, 10.0, th.dim)
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(relative(1.3))
                        .text_ellipsis()
                        .line_clamp(2),
                ),
        )
        .child(kit::press(
            f,
            "edit",
            div()
                .size(zpx(28.0))
                .flex_none()
                .rounded_full()
                .bg(th.hover)
                .flex()
                .items_center()
                .justify_center()
                .child(ui::glyph("pencil-square", 15.0, th.fg)),
            move |window, cx| edit(window, cx),
        ))
        .into_any_element()
}

/// "16:05", "4:05 PM".
fn clock_time(h: i64, m: i64) -> String {
    if glint_i18n::is_continental() {
        format!("{h:02}:{m:02}")
    } else {
        let h12 = match h % 12 {
            0 => 12,
            h => h,
        };
        format!("{h12}:{m:02} {}", if h < 12 { "AM" } else { "PM" })
    }
}

/// "in 23 min", "in 2 h", "now".
fn until(ms: i64) -> String {
    let min = (ms + 30_000) / 60_000;
    match min {
        ..=0 => tr("now", "maintenant").into(),
        1..60 => fmt(tr("in {} min", "dans {} min"), &[&min]),
        60..1440 => fmt(tr("in {} h", "dans {} h"), &[&((min + 30) / 60)]),
        _ => fmt(tr("in {} d", "dans {} j"), &[&((min + 720) / 1440)]),
    }
}

/// A calendar's badge: the glyph on its colour.
fn badge(color: u32, side: f32) -> gpui::Div {
    div()
        .size(zpx(side))
        .flex_none()
        .rounded(zpx(side * 0.25))
        .bg(hex(color))
        .flex()
        .items_center()
        .justify_center()
        .child(ui::glyph("calendar-lines", side, gpui::white()))
}

pub fn calendar(f: &mut Face) -> AnyElement {
    let th = f.th;
    f.now(Now::local());
    let now = unix_ms();
    // The event (title, day of the week, of the month, when), the calendars.
    type Shown = (String, usize, i64, String);
    let (event, colors, empty): (Option<Shown>, Vec<u32>, String) = if f.sample {
        let when = format!("{} · {}", clock_time(16, 5), until(23 * 60_000));
        let title = tr("Design review", "Revue de design").to_string();
        (
            Some((title, 1, 21, when)),
            vec![0x3b82f6, 0x30d158, 0xff9f0a],
            String::new(),
        )
    } else {
        let all = calendar::events();
        let next = all
            .as_ref()
            .and_then(|e| e.iter().find(|e| e.end > now).cloned());
        let mut colors: Vec<u32> = Vec::new();
        for e in all.iter().flat_map(|e| e.iter()) {
            if !colors.contains(&e.color) {
                colors.push(e.color);
            }
        }
        let empty = if calendar::calendars().is_empty() && !calendar::has_local() {
            tr(
                "Add an iCal link in the calendar panel",
                "Ajoutez un lien iCal dans le panneau du calendrier",
            )
        } else if all.is_some() {
            tr("No upcoming events", "Aucun événement à venir")
        } else if calendar::error().is_some() {
            tr(
                "Couldn't load the calendar",
                "Impossible de charger le calendrier",
            )
        } else {
            "…"
        };
        let shown = next.map(|e| {
            let (y, m, d, h, mi, _) = local_of(e.start);
            let wd = (days_from_civil(y, m, d) + 3).rem_euclid(7) as usize;
            let time = if e.all_day {
                tr("All day", "Toute la journée").to_string()
            } else {
                clock_time(h, mi)
            };
            (
                e.title.clone(),
                wd,
                d,
                format!("{time} · {}", until(e.start - now)),
            )
        });
        (shown, colors, empty.to_string())
    };
    let (wd, day) = match &event {
        Some((_, wd, d, _)) => (*wd, *d),
        None => {
            let n = Now::local();
            (n.weekday, n.day.into())
        }
    };
    let dow = t().common.weekdays[wd].trim_end_matches('.').to_uppercase();
    kit::tile(th)
        .gap(zpx(11.0))
        .pl(zpx(8.0))
        .pr(zpx(12.0))
        .child(
            div()
                .size(zpx(48.0))
                .flex_none()
                .rounded(zpx(12.0))
                .bg(th.hover)
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(zpx(2.0))
                .child(f.t(dow, 9.5, 700.0, 0.02, th.red))
                .child(f.fg(day.to_string(), 21.0, 500.0, 0.0)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .pr(zpx(if colors.is_empty() { 0.0 } else { 22.0 }))
                .flex()
                .flex_col()
                .gap(zpx(4.0))
                .map(|d| match event {
                    Some((title, _, _, when)) => d
                        .child(
                            div()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(zpx(6.0))
                                .child(ui::picture("calendar-glyph", 16.0))
                                .child(f.cut(title, 14.0, 700.0, th.fg)),
                        )
                        .child(f.cut(when, 12.0, 500.0, th.dim)),
                    None => d.child(
                        ui::text(empty, 12.0, th.dim)
                            .font_weight(FontWeight::MEDIUM)
                            .line_height(relative(1.25))
                            .line_clamp(2),
                    ),
                }),
        )
        .child(
            div()
                .absolute()
                .right(zpx(10.0))
                .bottom(zpx(9.0))
                .flex()
                .gap(zpx(3.0))
                .children(colors.into_iter().take(3).map(|c| badge(c, 15.0))),
        )
        .into_any_element()
}

/// Kinds of app, in stacking order, with their colour (kinds.ts).
const KINDS: [(u32, &[&str]); 6] = [
    (
        0x0a84ff,
        &[
            "chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "arc", "zen", "iexplore",
        ],
    ),
    (
        0x30d158,
        &[
            "code",
            "cursor",
            "windsurf",
            "windowsterminal",
            "wt",
            "powershell",
            "pwsh",
            "cmd",
            "devenv",
            "idea64",
            "rider64",
            "pycharm64",
            "webstorm64",
            "studio64",
            "sublime_text",
            "notepad++",
            "git-bash",
            "mintty",
            "claude",
            "zed",
        ],
    ),
    (
        0xff9f0a,
        &[
            "discord",
            "slack",
            "teams",
            "ms-teams",
            "telegram",
            "whatsapp",
            "signal",
            "zoom",
            "outlook",
            "olk",
            "thunderbird",
            "skype",
        ],
    ),
    (
        0xffd60a,
        &[
            "winword", "excel", "powerpnt", "onenote", "notion", "obsidian", "acrobat", "acrord32",
            "figma", "notepad", "wordpad", "logseq",
        ],
    ),
    (
        0xbf5af2,
        &[
            "spotify",
            "vlc",
            "music",
            "netflix",
            "steam",
            "steamwebhelper",
            "epicgameslauncher",
            "obs64",
            "mpv",
            "applemusic",
        ],
    ),
    (0x8e8e93, &[]),
];

fn kind_of(exe: &str) -> usize {
    let base = exe.strip_suffix(".exe").unwrap_or(exe);
    KINDS
        .iter()
        .position(|k| k.1.contains(&base))
        .unwrap_or(KINDS.len() - 1)
}

/// Hours since midnight of "07:42".
fn hours_of(s: &str) -> Option<f32> {
    let (h, m) = s.split_once(':')?;
    Some(h.parse::<f32>().ok()? + m.parse::<f32>().ok()? / 60.0)
}

/// The line covers 6:00 to midnight.
pub fn day_timeline(f: &mut Face) -> AnyElement {
    const FROM: f32 = 6.0;
    const TO: f32 = 24.0;
    let now = f.now(Now::new(2026, 10, 20, 1, 15, 20));
    let th = f.th;
    // Seconds of each kind, by hour.
    let mut stacks = [[0u32; KINDS.len()]; 24];
    let rounds: Vec<(f32, f32)>;
    let meetings: Vec<f32>;
    let (sunrise, sunset, total, at);
    if f.sample {
        let known: [(usize, [u32; 5]); 8] = [
            (8, [1500, 500, 0, 300, 0]),
            (9, [2000, 700, 500, 0, 0]),
            (10, [1200, 900, 400, 600, 0]),
            (11, [2400, 0, 300, 0, 300]),
            (12, [900, 0, 200, 400, 700]),
            (13, [600, 0, 0, 500, 0]),
            (14, [2000, 600, 600, 0, 0]),
            (15, [1100, 0, 900, 400, 0]),
        ];
        for (h, k) in known {
            stacks[h][..5].copy_from_slice(&k);
        }
        rounds = vec![(8.1, 8.6), (9.1, 9.6), (10.1, 10.6), (14.1, 14.6)];
        meetings = vec![9.5, 16.0];
        (sunrise, sunset, total, at) = (Some(7.7), Some(18.6), 6 * 60 + 5, 15.75);
    } else {
        let days = screen_time::days();
        let mut seconds = 0;
        if let Some(h) = &days {
            for (hour, apps) in h.today().hours.iter().enumerate().take(24) {
                for (app, s) in apps {
                    let exe = h.apps.get(*app).map_or("", |a| &a.exe);
                    stacks[hour][kind_of(exe)] += s;
                    seconds += s;
                }
            }
        }
        let midnight = unix_of_local(now.year, now.month.into(), now.day.into(), 0, 0, 0);
        let end = midnight + 86_400_000;
        let hour = |ms: i64| (ms - midnight) as f32 / 3_600_000.0;
        rounds = focus_rounds()
            .into_iter()
            .filter(|r| r.1 > midnight && r.0 < end)
            .map(|r| (hour(r.0), hour(r.1)))
            .collect();
        meetings = calendar::events()
            .iter()
            .flat_map(|e| e.iter())
            .filter(|e| !e.all_day && (midnight..end).contains(&e.start))
            .map(|e| hour(e.start))
            .collect();
        let sky = weather::forecast();
        sunrise = sky.as_ref().and_then(|w| hours_of(&w.sunrise));
        sunset = sky.as_ref().and_then(|w| hours_of(&w.sunset));
        total = seconds / 60;
        at = now.minutes() as f32 / 60.0;
    }
    let n_rounds = rounds.len();
    let wide = f.xlarge();
    let w = if wide { 328.0 } else { 184.0 };
    let label = {
        let wd = t().common.weekdays[now.weekday];
        let date = month_day(now.month, now.day);
        if glint_i18n::is_continental() {
            format!("{wd} {date}")
        } else {
            format!("{wd}, {date}")
        }
    };
    let (track, fg, blue, red, orange) = (th.strong, th.fg, th.blue, th.red, th.orange);
    kit::tile(th)
        .flex_col()
        .justify_center()
        .gap(zpx(3.0))
        .px(zpx(12.0))
        .child(
            div()
                .w_full()
                .flex()
                .items_end()
                .justify_between()
                .gap(zpx(8.0))
                .child(f.fg(label, 11.0, 700.0, 0.0))
                .child(
                    div()
                        .flex()
                        .child(f.dim(
                            format!("{} {}", duration(total), tr("on the PC", "sur le PC")),
                            if wide { 9.5 } else { 8.5 },
                            500.0,
                        ))
                        .when(n_rounds > 0 && wide, |d| {
                            let unit = if n_rounds == 1 {
                                tr("round", "session")
                            } else {
                                tr("rounds", "sessions")
                            };
                            d.child(f.dim(" · ", 9.5, 500.0)).child(f.t(
                                format!("{n_rounds} {unit}"),
                                9.5,
                                500.0,
                                0.0,
                                red,
                            ))
                        }),
                ),
        )
        .child(kit::draw(w, 34.0, move |p| {
            let slot = w / (TO - FROM);
            let x = |h: f32| (h.clamp(FROM, TO) - FROM) * slot;
            let (base, max) = (25.0, 17.0);
            let inside = |h: &f32| (FROM..=TO).contains(h);
            for (i, kinds) in stacks[FROM as usize..].iter().enumerate() {
                let total: u32 = kinds.iter().sum();
                let left = i as f32 * slot;
                if total <= 60 {
                    p.rect(
                        (left + slot * 0.12, base - 0.75, slot * 0.76, 1.5),
                        0.75,
                        track,
                    );
                    continue;
                }
                let height = ((total as f32 / 3600.0).min(1.0) * max).max(3.0);
                let mut y = base;
                for (k, v) in kinds.iter().enumerate().filter(|k| *k.1 > 0) {
                    let part = *v as f32 / total as f32 * height;
                    y -= part;
                    p.rect(
                        (left + slot * 0.09, y, slot * 0.82, part),
                        0.0,
                        hex(KINDS[k].0),
                    );
                }
            }
            for (from, to) in &rounds {
                let wide = (x(*to) - x(*from) - 2.0).max(3.0);
                p.rect(
                    (x(*from) + 1.0, base + 3.5, wide, 2.0),
                    1.0,
                    red.opacity(0.85),
                );
            }
            for h in meetings.iter().filter(|h| inside(h)) {
                p.disc((x(*h), 3.0), 2.4, blue);
            }
            if let Some(h) = sunrise.filter(inside) {
                p.rect((x(h) - 2.6, 0.4, 5.2, 5.2), 1.6, fg);
            }
            if let Some(h) = sunset.filter(inside) {
                p.arc((x(h), 3.0), 2.3, (0.0, std::f32::consts::TAU), 1.3, orange);
            }
            if inside(&at) {
                p.rect((x(at) - 0.6, base - max - 2.0, 1.2, max + 10.0), 0.6, blue);
            }
        }))
        .into_any_element()
}

/// App Usage: the time spent in apps today.
pub fn screen_time(f: &mut Face) -> AnyElement {
    let th = f.th;
    let (total, hours) = if f.sample {
        let mut h = vec![0u32; 24];
        for (i, v) in [(14, 2600), (15, 300), (19, 600), (20, 1500), (21, 900)] {
            h[i] = v;
        }
        (Some(98), h)
    } else {
        match screen_time::days() {
            Some(h) => (Some(h.today().total_min()), h.today().hour_seconds()),
            None => (None, Vec::new()),
        }
    };
    let max = hours.iter().copied().max().unwrap_or(1).max(1) as f32;
    let (accent, dots) = (th.accent, th.strong);
    kit::tile(th)
        .pl(zpx(13.0))
        .pr(zpx(12.0))
        .gap(zpx(11.0))
        .child(
            gpui::img(gpui::SharedString::from("icons/watch.svg"))
                .w(zpx(24.0))
                .h(zpx(34.0))
                .flex_none(),
        )
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(zpx(3.0))
                .child(f.dim(t().app_usage, 12.0, 700.0))
                .child(f.fg(total.map_or("—".into(), duration), 23.0, 700.0, -0.02)),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .min_w(zpx(20.0))
                .h(zpx(30.0))
                .child(kit::draw_over(move |p, w, h| {
                    let mut x = 1.5;
                    while x < w {
                        p.disc((x, h - 1.0), 0.7, dots);
                        x += 3.0;
                    }
                    let col = (w - 23.0) / 24.0;
                    for (i, v) in hours.iter().enumerate().filter(|v| *v.1 > 0) {
                        let height = (*v as f32 / max).max(0.08) * h;
                        let x = i as f32 * (col + 1.0) + col / 2.0 - 1.0;
                        p.rect((x, h - height, 2.0, height), 1.0, accent);
                    }
                })),
        )
        .into_any_element()
}

pub fn clipboard_history(f: &mut Face) -> AnyElement {
    let status = if f.sample {
        "git switch -c fix/dock-spacing".to_string()
    } else {
        match clipboard::history() {
            None => tr("Reading…", "Lecture…").into(),
            Some(h) => {
                let latest = h.entries.iter().find(|e| !e.pinned).or(h.entries.first());
                match latest {
                    Some(e) => label(e),
                    None => match h.status {
                        clipboard::Status::Disabled => {
                            tr("History is off", "Historique désactivé").into()
                        }
                        clipboard::Status::Ok => tr("Nothing copied yet", "Rien de copié").into(),
                        _ => tr("Unavailable", "Indisponible").into(),
                    },
                }
            }
        }
    };
    let icon = ui::glyph("clipboard", 19.0, f.th.fg).into_any_element();
    let name = tr("Clipboard", "Presse-papiers");
    kit::icon_tile(f, icon, name, Some(status), None, None)
}

/// What an entry of the clipboard is, on one line.
fn label(e: &clipboard::Entry) -> String {
    let text = e.text.split_whitespace().collect::<Vec<_>>().join(" ");
    match e.kind {
        clipboard::Kind::Image => tr("Picture", "Image").into(),
        clipboard::Kind::Files => {
            let mut names = e.text.lines().filter(|l| !l.is_empty());
            match (names.next(), names.count()) {
                (Some(first), 0) => first.to_string(),
                (Some(first), more) => format!("{first} +{more}"),
                (None, _) => tr("Files", "Fichiers").into(),
            }
        }
        _ if !text.is_empty() => text,
        _ => tr("Blank text", "Texte vide").into(),
    }
}

/// How long a page of the stack takes to come.
const FLIP: Duration = Duration::from_millis(320);

/// A stack: its page, the one before and when it left, which way.
#[derive(Clone, Copy)]
struct Stack {
    page: usize,
    before: usize,
    at: Option<Instant>,
    up: bool,
    playing: bool,
}

thread_local! {
    static STACKS: RefCell<HashMap<&'static str, Stack>> = RefCell::default();
}

fn pages(list: &[String], size: Size) -> Vec<&'static Widget> {
    list.iter()
        .filter_map(|id| Widget::of_id(id))
        .filter(|w| w.has_size(size) && w.id != "smart-stack")
        .collect()
}

/// The widget a stack shows (a click opens its panel).
pub fn stack_page(
    at: &Instance,
    settings: &glint_settings::DockSettings,
) -> Option<&'static Widget> {
    let field = at.widget.fields.iter().find(|f| f.key == "pages")?;
    let Value::List(list) = crate::model::value(settings, at.key, field) else {
        return None;
    };
    let all = pages(&list, at.size);
    let page = STACKS.with_borrow(|s| s.get(at.key).map_or(0, |s| s.page));
    all.get(page.min(all.len().saturating_sub(1))).copied()
}

pub fn smart_stack(f: &mut Face) -> AnyElement {
    let all = pages(&f.list("pages"), f.size);
    let th = f.th;
    if all.is_empty() {
        return kit::tile(th).into_any_element();
    }
    let key = f.at.key;
    let mut s = if f.sample {
        None
    } else {
        STACKS.with_borrow(|m| m.get(key).copied())
    }
    .unwrap_or(Stack {
        page: 0,
        before: 0,
        at: None,
        up: true,
        playing: false,
    });
    s.page = s.page.min(all.len() - 1);
    s.before = s.before.min(all.len() - 1);
    if !f.sample {
        // Music that starts brings what plays to the front.
        let playing = playback::media()
            .and_then(|m| m.playing.as_ref().map(|p| p.playing))
            .unwrap_or(false);
        if playing && !s.playing && f.flag("smart") {
            let media = all.iter().position(|w| w.id.starts_with("now-playing"));
            if let Some(p) = media.filter(|p| *p != s.page) {
                s = Stack {
                    page: p,
                    before: s.page,
                    at: Some(Instant::now()),
                    up: p > s.page,
                    ..s
                };
            }
        }
        s.playing = playing;
        STACKS.with_borrow_mut(|m| m.insert(key, s));
    }
    let gone = s.at.map_or(FLIP, |at| at.elapsed());
    let k = (gone.as_secs_f32() / FLIP.as_secs_f32()).min(1.0);
    if k < 1.0 {
        glint_ui::frames::next_frame(f.window);
    }
    // Ease out.
    let left = (1.0 - k).powi(3) * 64.0;
    let dir = if s.up { 1.0 } else { -1.0 };
    let page = |f: &mut Face, w: &'static Widget, y: f32| {
        let at = Instance {
            widget: w,
            key: key_of(key, w.id),
            size: f.size,
        };
        let mut inner = Face {
            at,
            size: f.size,
            live: f.live,
            sample: f.sample,
            th: f.th,
            ctx: f.ctx,
            window: &mut *f.window,
            cx: &mut *f.cx,
        };
        let el = (w.face)(&mut inner);
        div()
            .id(gpui::SharedString::from(w.id))
            .absolute()
            .left_0()
            .top(zpx(y))
            .size_full()
            .child(el)
    };
    let shown = page(f, all[s.page], dir * left);
    let leaving =
        (k < 1.0 && s.before != s.page).then(|| page(f, all[s.before], dir * (left - 64.0)));
    let n = all.len();
    let flip = move |up: bool| {
        STACKS.with_borrow_mut(|m| {
            let Some(s) = m.get_mut(key) else { return };
            if s.at
                .is_some_and(|at| at.elapsed() < Duration::from_millis(380))
                || n < 2
            {
                return;
            }
            *s = Stack {
                page: (s.page + if up { 1 } else { n - 1 }) % n,
                before: s.page,
                at: Some(Instant::now()),
                up,
                ..*s
            };
        });
        feed::changed();
    };
    let (on, off) = (th.dim, th.faint);
    div()
        .id("stack")
        .relative()
        .size_full()
        .overflow_hidden()
        .children(leaving)
        .child(shown)
        .when(n > 1, |d| {
            d.child(
                div()
                    .absolute()
                    .right(zpx(3.0))
                    .top_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(zpx(3.0))
                    .children((0..n).map(move |i| {
                        div()
                            .w(zpx(4.0))
                            .h(zpx(if i == s.page { 8.0 } else { 4.0 }))
                            .rounded(zpx(2.0))
                            .bg(if i == s.page { on } else { off })
                    })),
            )
        })
        .when(f.live, |d| {
            d.on_scroll(move |e, window, cx| {
                cx.stop_propagation();
                let y = f32::from(e.delta.pixel_delta(window.line_height()).y);
                if y.abs() >= 4.0 {
                    flip(y < 0.0);
                }
            })
        })
        .into_any_element()
}

/// The id of a widget in a stack.
fn key_of(stack: &'static str, id: &'static str) -> &'static str {
    thread_local! {
        static KEYS: RefCell<HashMap<(&'static str, &'static str), &'static str>> =
            RefCell::default();
    }
    KEYS.with_borrow_mut(|m| {
        *m.entry((stack, id))
            .or_insert_with(|| Box::leak(format!("{stack}:{id}").into_boxed_str()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_have_a_kind() {
        assert_eq!(kind_of("brave.exe"), 0);
        assert_eq!(kind_of("code.exe"), 1);
        assert_eq!(kind_of("unknown.exe"), 5);
    }

    #[test]
    fn empty_lines_are_not_tasks() {
        assert_eq!(lines(" a \n\n b"), ["a", "b"]);
    }

    #[test]
    fn a_stack_holds_what_fits() {
        let list = ["today", "cpu", "smart-stack", "nothing"].map(String::from);
        let got: Vec<_> = pages(&list, Size::Large).iter().map(|w| w.id).collect();
        assert_eq!(got, ["today"]);
    }
}
