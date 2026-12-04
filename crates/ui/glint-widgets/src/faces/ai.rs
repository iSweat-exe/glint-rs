// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Claude and Codex: usage, limits, cost.

use glint_i18n::{duration, fmt, t};
use glint_online::ai_usage::{self, Claude, Codex, Cost};
use glint_platform::time::{days_from_civil, local_of, unix_ms};
use glint_ui::{self as ui, zpx};
use gpui::{
    AnyElement, Div, Hsla, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _,
};

use crate::face::{Face, num, tr};
use crate::{kit, probe};

/// The installed apps whose icons are shown.
const CLAUDE: &str = "shell:AppsFolder\\Claude_pzs8sxrjxfjjc!Claude";
const CODEX: &str = "shell:AppsFolder\\OpenAI.Codex_2p2nqsd0c76g0!App";

#[derive(Clone, Copy, PartialEq)]
enum App {
    Claude,
    ChatGpt,
}

/// The app's icon; ChatGPT's is white: on black.
fn app_logo(app: App, side: f32) -> Div {
    let r = if side > 30.0 { 12.0 } else { 5.0 };
    let base = div()
        .relative()
        .size(zpx(side))
        .flex_none()
        .rounded(zpx(r))
        .overflow_hidden()
        .flex()
        .items_center()
        .justify_center();
    match app {
        App::Claude => base.child(ui::app_tile(CLAUDE, "Claude", side)),
        App::ChatGpt => base
            .bg(gpui::linear_gradient(
                160.0,
                gpui::linear_color_stop(kit::hex(0x2a2a2d), 0.0),
                gpui::linear_color_stop(kit::hex(0x0e0e10), 1.0),
            ))
            .border(zpx(0.5))
            .border_color(kit::white(0.16))
            .child(ui::app_tile(CODEX, "ChatGPT", side * 0.64)),
    }
}

/// A row of usage.
#[derive(Clone)]
struct Row {
    label: String,
    detail: String,
    value: String,
    frac: Option<f32>,
    icon: Option<App>,
}

/// 88_561_335 -> "88.6M".
fn tokens(n: u64) -> String {
    let v = n as f64;
    for (div, unit) in [(1e9, "B"), (1e6, "M"), (1e3, "K")] {
        let q = v / div;
        let r = if q >= 99.95 {
            format!("{q:.0}")
        } else {
            format!("{q:.1}")
        };
        let shown: f64 = r.parse().unwrap_or(0.0);
        if shown >= 1.0 && (unit == "B" || shown < 1000.0) {
            return format!("{r}{unit}");
        }
    }
    n.to_string()
}

/// "2h 13m" under a day, "6 Tue" beyond.
fn until(at: Option<i64>, now: i64) -> String {
    let Some(at) = at else { return String::new() };
    let ms = at - now;
    if ms <= 0 {
        return tr("reset", "réinitialisé").into();
    }
    if ms < 86_400_000 {
        return duration((ms / 60_000) as u32);
    }
    let (y, m, d, ..) = local_of(at);
    let wd = (days_from_civil(y, m, d) + 3).rem_euclid(7) as usize;
    format!("{d} {}", t().common.weekdays[wd])
}

/// A window of a plan; one that expired is at 0.
fn window(label: &str, used: f32, resets: Option<i64>, now: i64) -> Row {
    let expired = resets.is_some_and(|at| at <= now);
    let used = if expired { 0.0 } else { used };
    Row {
        label: label.into(),
        detail: until(resets, now),
        value: format!("{:.0}%", used * 100.0),
        frac: Some(used),
        icon: None,
    }
}

fn claude_rows(c: &Claude, now: i64) -> Vec<Row> {
    let session = tr("Session", "Session");
    let mut rows = Vec::new();
    match &c.limits {
        Some(l) => {
            rows.push(window(
                session,
                l.five_hour.used,
                l.five_hour.resets_at,
                now,
            ));
            if let Some(w) = &l.seven_day {
                rows.push(window(tr("Weekly", "Semaine"), w.used, w.resets_at, now));
            }
        }
        None => {
            let live = c.session_resets.is_some_and(|at| at > now);
            let used = if live { c.session } else { 0 };
            rows.push(Row {
                label: session.into(),
                detail: if live {
                    until(c.session_resets, now)
                } else {
                    tr("idle", "inactive").into()
                },
                value: tokens(used),
                frac: Some(if c.session_peak > 0 {
                    (used as f64 / c.session_peak as f64) as f32
                } else {
                    0.0
                }),
                icon: None,
            });
            let delta = (c.last_week > 0).then(|| {
                let d = (c.week as f64 - c.last_week as f64) / c.last_week as f64 * 100.0;
                let sign = if d >= 0.0 { "+" } else { "−" };
                format!(
                    "{sign}{} {}",
                    glint_i18n::percent(d.abs().round()),
                    tr("wk", "sem.")
                )
            });
            rows.push(Row {
                label: tr("7 days", "7 jours").into(),
                detail: delta.unwrap_or_default(),
                value: tokens(c.week),
                frac: Some((c.week as f64 / c.week.max(c.last_week).max(1) as f64) as f32),
                icon: None,
            });
        }
    }
    if let Some((name, n)) = &c.top_model {
        rows.push(Row {
            label: name.clone(),
            detail: tr("most used", "le plus utilisé").into(),
            value: tokens(*n),
            frac: None,
            icon: None,
        });
    }
    rows
}

fn codex_rows(c: &Codex, now: i64) -> Vec<Row> {
    let name = |m: i64| match m {
        300 => tr("Session", "Session").to_string(),
        10_080 => tr("Weekly", "Semaine").into(),
        43_200 => tr("Monthly", "Mois").into(),
        m if m % 1440 == 0 => fmt(tr("{} days", "{} jours"), &[&(m / 1440)]),
        m => fmt(tr("{} hours", "{} heures"), &[&((m + 30) / 60)]),
    };
    let mut rows: Vec<Row> = c
        .limits
        .iter()
        .map(|l| window(&name(l.window_minutes), l.used, l.resets_at, now))
        .collect();
    if let Some(p) = &c.plan {
        let mut chars = p.chars();
        let first = chars.next().map(|c| c.to_uppercase().to_string());
        rows.push(Row {
            label: tr("Plan", "Forfait").into(),
            detail: String::new(),
            value: first.unwrap_or_default() + chars.as_str(),
            frac: None,
            icon: None,
        });
    }
    rows
}

fn bar(f: &Face, frac: f32) -> Div {
    let color = if frac >= 0.9 {
        f.th.red
    } else if frac >= 0.75 {
        f.th.orange
    } else {
        f.th.green
    };
    let shown = if frac > 0.0 { frac.max(0.03) } else { 0.0 };
    kit::bar(shown, 6.0, f.th.strong, color)
}

/// The logo and the usage: one row, large; several, wide (UsageView.tsx).
fn usage(f: &Face, app: Option<App>, rows: &[Row], empty: &str) -> AnyElement {
    let th = f.th;
    let wide = f.xlarge() || app.is_none();
    let base = kit::tile(th)
        .gap(zpx(if wide { 11.0 } else { 12.0 }))
        .pl(zpx(if app.is_some() { 9.0 } else { 12.0 }))
        .pr(zpx(13.0))
        .when_some(app, |d, a| d.child(app_logo(a, 46.0)));
    if rows.is_empty() {
        return base
            .child(
                ui::text(empty.to_string(), 10.0, th.dim)
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .line_height(gpui::relative(1.3)),
            )
            .into_any_element();
    }
    if wide {
        let narrow = !f.xlarge();
        return base
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(zpx(7.0))
                    .children(rows.iter().take(3).map(|r| {
                        let label = match (r.icon, narrow) {
                            (Some(_), true) => 74.0,
                            (Some(_), false) => 82.0,
                            _ => 58.0,
                        };
                        div()
                            .flex()
                            .items_center()
                            .gap(zpx(8.0))
                            .child(
                                div()
                                    .w(zpx(label))
                                    .flex_none()
                                    .flex()
                                    .items_center()
                                    .gap(zpx(7.0))
                                    .when_some(r.icon, |d, a| d.child(app_logo(a, 18.0)))
                                    .child(f.cut(r.label.clone(), 11.0, 700.0, th.fg)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(zpx(40.0))
                                    .when_some(r.frac, |d, v| d.child(bar(f, v))),
                            )
                            .when(!(narrow && r.icon.is_some()), |d| {
                                d.child(f.dim(&r.detail, 9.0, 500.0))
                            })
                            .child(
                                div()
                                    .w(zpx(if narrow { 34.0 } else { 40.0 }))
                                    .flex_none()
                                    .flex()
                                    .justify_end()
                                    .child(f.fg(&r.value, 11.5, 750.0, 0.0)),
                            )
                    })),
            )
            .into_any_element();
    }
    let r = &rows[0];
    base.child(
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(zpx(4.0))
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap(zpx(6.0))
                    .child(f.fg(&r.label, 11.0, 700.0, 0.0))
                    .child(f.dim(&r.detail, 9.0, 500.0)),
            )
            .child(f.fg(&r.value, 15.5, 750.0, -0.015))
            .when_some(r.frac, |d, v| d.child(bar(f, v).mt(zpx(2.0)))),
    )
    .into_any_element()
}

fn example(label: &str, detail: &str, value: &str, frac: Option<f32>) -> Row {
    Row {
        label: label.into(),
        detail: detail.into(),
        value: value.into(),
        frac,
        icon: None,
    }
}

const READING: (&str, &str) = ("Reading logs…", "Lecture des journaux…");

pub fn claude_usage(f: &mut Face) -> AnyElement {
    if f.sample {
        let rows = [
            example("Session", &duration(85), "64%", Some(0.64)),
            example(
                tr("Weekly", "Semaine"),
                &format!("19 {}", t().common.weekdays[1]),
                "37%",
                Some(0.37),
            ),
            example(
                "Opus 5.5",
                tr("most used", "le plus utilisé"),
                "31.0M",
                None,
            ),
        ];
        return usage(f, Some(App::Claude), &rows, "");
    }
    f.now(crate::face::Now::local());
    let u = ai_usage::usage();
    let claude = u.as_ref().and_then(|u| u.claude.as_ref());
    let rows = claude.map_or(Vec::new(), |c| claude_rows(c, unix_ms()));
    let empty = match &u {
        Some(_) => tr("Claude Code not found", "Claude Code introuvable"),
        None => tr(READING.0, READING.1),
    };
    usage(f, Some(App::Claude), &rows, empty)
}

pub fn codex_usage(f: &mut Face) -> AnyElement {
    if f.sample {
        let rows = [
            example("Session", &duration(132), "34%", Some(0.34)),
            example(
                tr("Weekly", "Semaine"),
                &format!("18 {}", t().common.weekdays[0]),
                "21%",
                Some(0.21),
            ),
        ];
        return usage(f, Some(App::ChatGpt), &rows, "");
    }
    f.now(crate::face::Now::local());
    let u = ai_usage::usage();
    let codex = u.as_ref().and_then(|u| u.codex.as_ref());
    let rows = codex.map_or(Vec::new(), |c| codex_rows(c, unix_ms()));
    let empty = match &u {
        Some(_) => tr("No Codex activity yet", "Pas encore d'activité Codex"),
        None => tr(READING.0, READING.1),
    };
    usage(f, Some(App::ChatGpt), &rows, empty)
}

/// The most pressing window of each.
pub fn ai_limits(f: &mut Face) -> AnyElement {
    let row = |label: &str, app: App, rows: Option<Vec<Row>>| {
        let mut r = rows
            .and_then(|rows| {
                let percent = rows
                    .iter()
                    .filter(|r| r.frac.is_some() && r.value.ends_with('%'));
                let worst = percent.max_by(|a, b| {
                    a.frac
                        .partial_cmp(&b.frac)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
                worst.or(rows.first()).cloned()
            })
            .unwrap_or_else(|| example("", "", "—", None));
        r.label = label.into();
        r.icon = Some(app);
        r
    };
    if f.sample {
        let rows = [
            row(
                "Claude",
                App::Claude,
                Some(vec![example("", &duration(134), "41%", Some(0.41))]),
            ),
            row(
                "ChatGPT",
                App::ChatGpt,
                Some(vec![example("", &duration(150), "34%", Some(0.34))]),
            ),
        ];
        return usage(f, None, &rows, "");
    }
    f.now(crate::face::Now::local());
    let Some(u) = ai_usage::usage() else {
        return usage(f, None, &[], tr(READING.0, READING.1));
    };
    let now = unix_ms();
    let rows = [
        row(
            "Claude",
            App::Claude,
            u.claude.as_ref().map(|c| claude_rows(c, now)),
        ),
        row(
            "ChatGPT",
            App::ChatGpt,
            u.codex.as_ref().map(|c| codex_rows(c, now)),
        ),
    ];
    usage(f, None, &rows, "")
}

/// "$0.42", "$12.30", "$1,234", "$12.4K"; compact: "$32", "$1.9K".
fn usd(v: f32, compact: bool) -> String {
    let k = |v: f32| {
        let s = format!("{:.1}", v / 1000.0);
        format!("${}K", s.strip_suffix(".0").unwrap_or(&s))
    };
    if compact && v >= 1000.0 || v >= 10_000.0 {
        k(v)
    } else if compact && v >= 10.0 {
        format!("${v:.0}")
    } else if v >= 100.0 {
        format!("${}", num(v.round().into(), 0))
    } else {
        format!("${v:.2}")
    }
}

/// What Claude Code's use would cost at API prices.
pub fn claude_cost(f: &mut Face) -> AnyElement {
    let th = f.th;
    let u = if f.sample { None } else { ai_usage::usage() };
    let cost: Option<Cost> = if f.sample {
        let mut days = [0.0; 30];
        let known = [
            3.1, 4.2, 0.0, 6.8, 5.5, 7.9, 2.4, 0.0, 8.6, 9.3, 4.1, 6.2, 7.7, 3.3, 0.0, 5.8, 10.4,
            8.8, 6.1, 7.4, 2.9, 0.0, 9.9, 11.2, 6.6, 8.1, 7.3, 4.4, 9.1, 6.4,
        ];
        days.copy_from_slice(&known);
        Some(Cost {
            today: 6.42,
            week: 31.87,
            month: 128.4,
            all: 1874.25,
            days,
            models: vec![("Opus 5.5".into(), 1.0)],
        })
    } else {
        u.as_ref()
            .and_then(|u| u.claude.as_ref())
            .map(|c| c.cost.clone())
    };
    let Some(c) = cost else {
        let hint = match u {
            Some(_) => tr(
                "No Claude Code logs on this PC",
                "Aucun journal Claude Code sur ce PC",
            ),
            None => tr(READING.0, READING.1),
        };
        return kit::tile(th)
            .gap(zpx(10.0))
            .px(zpx(12.0))
            .child(app_logo(App::Claude, 18.0))
            .child(f.cut(hint, 11.0, 600.0, th.dim))
            .into_any_element();
    };
    if f.small() {
        return kit::tile(th)
            .flex_col()
            .justify_center()
            .gap(zpx(3.0))
            .child(f.dim(t().common.today, 10.0, 600.0))
            .child(f.fg(usd(c.today, false), 15.0, 800.0, -0.03))
            .child(f.dim(
                format!("{} {}", usd(c.month, false), tr("mo", "mois")),
                10.0,
                600.0,
            ))
            .into_any_element();
    }
    let wide = f.xlarge();
    let cells = [
        (
            if wide {
                t().common.today
            } else {
                tr("Today", "Auj.")
            },
            c.today,
        ),
        (tr("Week", "Semaine"), c.week),
        (tr("Month", "Mois"), c.month),
        (tr("All time", "Total"), c.all),
    ];
    let orange: Hsla = th.orange;
    let max = c.days.iter().copied().fold(0.01, f32::max) * 1.1;
    kit::tile(th)
        .gap(zpx(10.0))
        .px(zpx(12.0))
        .when(wide, |d| d.child(app_logo(App::Claude, 18.0)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .gap(zpx(6.0))
                .children(cells.map(|(k, v)| {
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(zpx(3.0))
                        .child(f.cut(k, if wide { 10.0 } else { 9.0 }, 600.0, th.dim))
                        .child(f.fg(usd(v, !wide), if wide { 15.0 } else { 13.0 }, 700.0, -0.02))
                })),
        )
        .when(wide, |d| {
            let model = c.models.first().map_or(String::new(), |m| {
                fmt(tr(" · mostly {}", " · surtout {}"), &[&m.0])
            });
            let hot = probe::hot(f, "days").map(|t| (t, th.tip));
            let days = c.days;
            let trend = div()
                .relative()
                .flex_none()
                .w(zpx(96.0))
                .h(zpx(30.0))
                .child(kit::sparkline_at(
                    &c.days, 96.0, 30.0, max, orange, false, hot,
                ))
                .children(probe::probe(f, "days", move |x| {
                    let n = days.len();
                    if n < 2 {
                        return None;
                    }
                    let pos = probe::sample_pos(x, n);
                    let back = n - 1 - pos.round() as usize;
                    let title = if back == 0 {
                        t().common.today.to_string()
                    } else {
                        fmt(t().usage.days_back, &[&back])
                    };
                    Some((Some(title), usd(probe::lerp_at(&days, pos), false)))
                }));
            d.child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .items_end()
                    .gap(zpx(2.0))
                    .child(trend)
                    .child(f.dim(format!("{}{model}", tr("30 days", "30 jours")), 10.0, 600.0)),
            )
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_short() {
        let got = [88_561_335, 999_999, 940, 1_500, 250_000_000].map(tokens);
        assert_eq!(got, ["88.6M", "1.0M", "940", "1.5K", "250M"]);
    }

    #[test]
    fn money_is_short() {
        assert_eq!(usd(0.42, false), "$0.42");
        assert_eq!(usd(31.87, true), "$32");
        assert_eq!(usd(1874.25, true), "$1.9K");
        assert_eq!(usd(12_400.0, false), "$12.4K");
    }

    #[test]
    fn a_window_that_expired_is_empty() {
        let r = window("Session", 0.8, Some(10), 20);
        assert_eq!((r.value.as_str(), r.frac), ("0%", Some(0.0)));
    }
}
