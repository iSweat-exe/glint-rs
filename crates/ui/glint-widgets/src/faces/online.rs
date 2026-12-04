// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The account widgets: analytics, social, prices.

use std::sync::Arc;

use glint_core::polls::Reading;
use glint_i18n::{fmt, t};
use glint_online::osu::{self, Play, Player};
use glint_online::posthog::{self, Query};
use glint_online::social::{self, Contribution, Followers, NO_KEY, Quote, Traffic};
use glint_online::steam::{self, Friend, Game, Steam};
use glint_platform::time::{local_now, unix_ms};
use glint_ui::{self as ui, Fit, Photo, zoomed, zpx};
use gpui::{
    AnyElement, Background, Div, Hsla, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder as _, relative,
};

use crate::face::{Face, count, month_day, num, tr};
use crate::kit::{self, Stat, hex};
use crate::model::Size;
use crate::probe;

// What an account widget shows before it has data.

/// What to set up, the error, or that it loads; a click opens its settings.
fn waiting(
    f: &Face,
    logo: Div,
    title: &str,
    error: Option<&str>,
    missing: Option<&str>,
) -> AnyElement {
    let key = tr(
        "Add your key in settings",
        "Ajoutez votre clé dans les réglages",
    );
    let hint = match (missing, error) {
        (Some(m), _) => m.to_string(),
        (None, Some(NO_KEY)) => key.into(),
        (None, Some(e)) => failure(title, e),
        (None, None) => tr("Loading…", "Chargement…").into(),
    };
    let edit = f.editor();
    let el = div().size_full().child(kit::setup(f, logo, title, &hint));
    kit::press(f, "setup", el, move |window, cx| edit(window, cx)).into_any_element()
}

/// Why it could not be read, in a few words.
fn failure(service: &str, e: &str) -> String {
    let text = match e {
        "the key was refused" => tr(
            "Check your {} key in settings",
            "Vérifiez votre clé {} dans les réglages",
        ),
        "not found" => tr(
            "{} couldn't find that account",
            "{} ne trouve pas ce compte",
        ),
        "rate limited, try later" => tr(
            "{} asked to slow down · retrying later",
            "{} demande de ralentir · nouvel essai plus tard",
        ),
        e if e.starts_with("error 5") => tr(
            "{} is having trouble · retrying",
            "{} rencontre un problème · nouvel essai",
        ),
        e if e.starts_with("request failed") => tr(
            "Can't reach {} · retrying",
            "Impossible de joindre {} · nouvel essai",
        ),
        e => return e.to_string(),
    };
    fmt(text, &[&service])
}

/// The value, or what to show without it.
fn read<T>(
    f: &Face,
    r: Reading<T>,
    logo: Div,
    title: &str,
    missing: Option<&str>,
) -> Result<Arc<T>, AnyElement> {
    match r.value {
        Some(v) if missing.is_none() => Ok(v),
        _ => Err(waiting(f, logo, title, r.error.as_deref(), missing)),
    }
}

/// Nothing is read: an account's setting is missing.
fn none<T>() -> Reading<T> {
    Reading {
        value: None,
        error: None,
    }
}

fn mark(background: impl Into<Background>, name: &str, side: f32, of: f32, r: f32) -> Div {
    kit::logo_at(
        background,
        ui::picture(name, side * of).into_any_element(),
        side,
        r,
    )
}

// Social.

fn followers(
    f: &Face,
    logo: Div,
    title: &str,
    r: Reading<Followers>,
    missing: Option<&str>,
    (example, name): (f64, &str),
    sub: Option<&str>,
) -> AnyElement {
    let (value, name) = if f.sample {
        (example, Some(name.to_string()))
    } else {
        match (r.value, missing) {
            (Some(v), None) => (v.count, v.name.clone()),
            _ => return waiting(f, logo, title, r.error.as_deref(), missing),
        }
    };
    kit::stat(
        f,
        Stat {
            logo,
            value: count(value),
            delta: None,
            sub: sub.map(String::from).or(name).unwrap_or_default(),
            spark: &[],
            big: true,
        },
    )
}

const ADD_USER: (&str, &str) = (
    "Add your user name in settings",
    "Ajoutez votre nom d'utilisateur dans les réglages",
);

pub fn x_profile(f: &mut Face) -> AnyElement {
    let user = f.text("user").trim().trim_start_matches('@').to_string();
    let missing = user.is_empty().then(|| tr(ADD_USER.0, ADD_USER.1));
    let r = if f.sample || user.is_empty() {
        none()
    } else {
        social::x(&user)
    };
    let logo = mark(gpui::black(), "logo-x", 44.0, 0.5, 11.0);
    let sub = tr("followers", "abonnés");
    followers(f, logo, "X", r, missing, (2400.0, ""), Some(sub))
}

pub fn tiktok(f: &mut Face) -> AnyElement {
    let r = if f.sample { none() } else { social::tiktok() };
    let logo = mark(gpui::black(), "logo-tiktok", 44.0, 0.52, 11.0);
    followers(f, logo, "TikTok", r, None, (8900.0, "@yourname"), None)
}

pub fn youtube(f: &mut Face) -> AnyElement {
    let channel = f.text("channel").trim().to_string();
    let missing = channel.is_empty().then(|| {
        tr(
            "Add your channel in settings",
            "Ajoutez votre chaîne dans les réglages",
        )
    });
    let r = if f.sample || channel.is_empty() {
        none()
    } else {
        social::youtube(&channel)
    };
    let logo = mark(hex(0xff0000), "logo-youtube", 44.0, 0.6, 11.0);
    let example = (12_400.0, tr("@yourchannel", "@votrechaine"));
    followers(f, logo, "YouTube", r, missing, example, None)
}

pub fn instagram(f: &mut Face) -> AnyElement {
    let r = if f.sample {
        none()
    } else {
        social::instagram()
    };
    let logo = div()
        .size(zpx(44.0))
        .flex_none()
        .child(ui::picture("logo-instagram", 44.0));
    let example = (21_700.0, "@northwind.studio");
    followers(f, logo, "Instagram", r, None, example, None)
}

fn mail_logo() -> Div {
    mark(
        kit::down(hex(0x1ec8ff), hex(0x0a6cff)),
        "logo-mail",
        44.0,
        0.66,
        10.0,
    )
}

/// Needs Google's sign-in, which Glint does not have.
const NO_GOOGLE: (&str, &str) = (
    "Google sign-in isn't available yet",
    "La connexion Google n'est pas encore disponible",
);

pub fn gmail(f: &mut Face) -> AnyElement {
    if !f.sample {
        return kit::setup(f, mail_logo(), "Gmail", tr(NO_GOOGLE.0, NO_GOOGLE.1));
    }
    kit::stat(
        f,
        Stat {
            logo: mail_logo(),
            value: "12".into(),
            delta: None,
            sub: tr("Unread · +4 today", "Non lus · +4 aujourd'hui").into(),
            spark: &[],
            big: true,
        },
    )
}

pub fn search_console(f: &mut Face) -> AnyElement {
    let logo = |s| mark(gpui::white(), "logo-search-console", s, 0.7, s / 4.4);
    if !f.sample {
        return kit::setup(
            f,
            logo(44.0),
            "Search Console",
            tr(NO_GOOGLE.0, NO_GOOGLE.1),
        );
    }
    kit::stat(
        f,
        Stat {
            logo: logo(46.0),
            value: "834".into(),
            delta: Some(19.0),
            sub: tr("clicks", "clics").into(),
            spark: &[],
            big: true,
        },
    )
}

// Analytics.

fn traffic(
    f: &Face,
    logo: impl Fn() -> Div,
    title: &str,
    r: Reading<Traffic>,
    missing: Option<&str>,
    example: (f64, f64, &[f32]),
    sub: &str,
) -> AnyElement {
    let (value, change, days) = if f.sample {
        (example.0, example.1, example.2.to_vec())
    } else {
        match read(f, r, logo(), title, missing) {
            Ok(v) => (v.count, v.change, v.days.clone()),
            Err(e) => return e,
        }
    };
    kit::stat(
        f,
        Stat {
            logo: logo(),
            value: num(value, 0),
            delta: Some(change),
            sub: sub.into(),
            spark: &days,
            big: false,
        },
    )
}

const VISITORS_7: (&str, &str) = ("visitors · 7 days", "visiteurs · 7 jours");

pub fn plausible(f: &mut Face) -> AnyElement {
    let site = f.text("site").trim().to_string();
    let missing = site.is_empty().then(|| {
        tr(
            "Add your site in settings",
            "Ajoutez votre site dans les réglages",
        )
    });
    let r = if f.sample || site.is_empty() {
        none()
    } else {
        social::plausible(&site)
    };
    let days = [40., 42., 38., 47., 45., 52., 50., 58., 55., 63., 60., 70.];
    traffic(
        f,
        || mark(hex(0x5850ec), "logo-plausible", 44.0, 0.56, 10.0),
        "Plausible",
        r,
        missing,
        (8214.0, 16.0, &days),
        tr(VISITORS_7.0, VISITORS_7.1),
    )
}

pub fn dub(f: &mut Face) -> AnyElement {
    let r = if f.sample { none() } else { social::dub() };
    let days = [30., 34., 31., 38., 35., 41., 39., 44., 42., 48., 46., 52.];
    traffic(
        f,
        || mark(gpui::black(), "logo-dub", 44.0, 0.66, 10.0),
        "Dub",
        r,
        None,
        (3906.0, 9.0, &days),
        tr("clicks · 7 days", "clics · 7 jours"),
    )
}

fn bars_disc(f: &Face, side: f32) -> Div {
    div()
        .size(zpx(side))
        .flex_none()
        .rounded_full()
        .bg(f.th.hover)
        .flex()
        .items_center()
        .justify_center()
        .child(ui::picture("logo-bars", side * 0.6))
}

/// An area chart under a total and its change (DataFast, PostHog).
fn area_card(
    f: &Face,
    logo: Div,
    title: &str,
    total: f64,
    change: Option<f64>,
    days: Vec<f32>,
    // What a point is called (an insight's dates), and what it counts.
    (labels, unit): (Vec<String>, String),
    color: Hsla,
) -> AnyElement {
    let th = f.th;
    let readings = days.clone();
    kit::tile(th)
        .flex_col()
        .justify_center()
        .px(zpx(12.0))
        .child(
            div()
                .w_full()
                .flex()
                .items_start()
                .justify_between()
                .gap(zpx(6.0))
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(zpx(6.0))
                        .child(logo)
                        .child(f.cut(title.to_string(), 12.0, 700.0, th.fg)),
                )
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .flex_col()
                        .items_end()
                        .gap(zpx(2.0))
                        .child(f.fg(num(total, 0), 14.0, 700.0, 0.0))
                        .when_some(change, |d, v| d.child(kit::delta(f, v, 8.5, true))),
                ),
        )
        .child(
            div()
                .relative()
                .mt(zpx(2.0))
                .w_full()
                .h(zpx(24.0))
                .child(kit::draw_over(move |p, w, h| {
                    if days.len() < 2 {
                        return;
                    }
                    let max = days.iter().copied().fold(0.0, f32::max) * 1.08;
                    let min = days.iter().copied().fold(f32::MAX, f32::min) * 0.7;
                    let step = w / (days.len() - 1) as f32;
                    let line: Vec<(f32, f32)> = days
                        .iter()
                        .enumerate()
                        .map(|(i, v)| {
                            let y = h - (v - min) / (max - min).max(1e-6) * (h - 4.0) - 2.0;
                            (i as f32 * step, y)
                        })
                        .collect();
                    let mut under = line.clone();
                    under.extend([(w, h), (0.0, h)]);
                    p.fill(&under, kit::down(color.opacity(0.45), color.opacity(0.0)));
                    p.line(&line, 2.0, color);
                    if let Some(end) = line.last() {
                        p.disc(*end, 2.6, color);
                    }
                }))
                .children(probe::probe(f, "area", move |x| {
                    let n = readings.len();
                    if n < 2 {
                        return None;
                    }
                    let pos = probe::sample_pos(x, n);
                    let i = pos.round() as usize;
                    let title = match labels.get(i) {
                        Some(l) => label_day(l),
                        None if i == n - 1 => t().common.today.to_string(),
                        None => fmt(t().usage.days_back, &[&(n - 1 - i)]),
                    };
                    let v = probe::lerp_at(&readings, pos).round();
                    Some((Some(title), format!("{} {unit}", num(f64::from(v), 0))))
                })),
        )
        .into_any_element()
}

/// An insight's date for a point: "Oct 3", "Oct 3, 14:00".
fn label_day(raw: &str) -> String {
    let n = |r: std::ops::Range<usize>| raw.get(r).and_then(|v| v.parse::<u32>().ok());
    let (Some(m), Some(d)) = (n(5..7), n(8..10)) else {
        return raw.to_string();
    };
    let day = month_day(m, d);
    match (n(11..13), n(14..16)) {
        (Some(h), Some(mi)) if h != 0 || mi != 0 => format!("{day}, {h:02}:{mi:02}"),
        _ => day,
    }
}

/// DataFast has no API Glint can read yet.
pub fn datafast_chart(f: &mut Face) -> AnyElement {
    if !f.sample {
        let why = tr("Not connected yet", "Pas encore connecté");
        return kit::setup(f, bars_disc(f, 40.0), "DataFast", why);
    }
    let days = [
        210., 232., 240., 238., 246., 228., 224., 262., 270., 266., 280., 286., 282., 300.,
    ];
    area_card(
        f,
        bars_disc(f, 17.0),
        "",
        4049.0,
        Some(32.0),
        days.to_vec(),
        (Vec::new(), tr("visitors", "visiteurs").into()),
        hex(0xff7a3d),
    )
}

fn posthog_logo(side: f32) -> Div {
    mark(hex(0xeeefe9), "logo-posthog", side, 0.66, side / 4.4)
}

fn posthog_query(f: &Face) -> Query {
    Query {
        eu: f.text("host") == "eu",
        project: f.text("project").trim().into(),
        event: f.text("event").trim().into(),
        metric: f.text("metric"),
        period: f.text("period"),
        insight: f.text("insight").trim().into(),
        detail: false,
    }
}

/// "visitors · 7 days", "App Started · 30 days".
fn caption(q: &Query) -> String {
    if q.metric == "cumulative" {
        return tr("users in total", "utilisateurs au total").into();
    }
    if q.metric == "users" && q.event == "$pageview" && q.period == "7d" {
        return tr(VISITORS_7.0, VISITORS_7.1).into();
    }
    let what = if q.metric == "users" {
        tr("users", "utilisateurs")
    } else if !q.event.is_empty() && q.event != "$pageview" {
        &q.event
    } else {
        tr("events", "événements")
    };
    let period = match q.period.as_str() {
        "24h" => tr("24 hours", "24 heures"),
        "30d" => tr("30 days", "30 jours"),
        "all" => tr("all time", "depuis le début"),
        _ => tr("7 days", "7 jours"),
    };
    format!("{what} · {period}")
}

const CURVE: [f32; 14] = [
    210., 236., 228., 250., 244., 230., 268., 274., 262., 290., 284., 302., 296., 318.,
];
const VIEWS: [f32; 14] = [
    620., 700., 680., 760., 740., 690., 810., 830., 790., 880., 860., 920., 900., 960.,
];

fn posthog_stats(f: &Face, q: &Query) -> Result<Arc<posthog::Stats>, AnyElement> {
    let missing = q.project.is_empty().then(|| {
        tr(
            "Add your project in settings",
            "Ajoutez votre projet dans les réglages",
        )
    });
    let r = if missing.is_some() {
        none()
    } else {
        posthog::stats(q)
    };
    read(f, r, posthog_logo(44.0), "PostHog", missing)
}

pub fn posthog(f: &mut Face) -> AnyElement {
    let q = posthog_query(f);
    let (value, change, sub, curve) = if f.sample {
        let sub = tr(VISITORS_7.0, VISITORS_7.1).to_string();
        (3812.0, Some(12.0), sub, CURVE.to_vec())
    } else {
        match posthog_stats(f, &q) {
            Ok(s) => (
                s.value,
                s.change,
                s.insight.clone().unwrap_or_else(|| caption(&q)),
                s.curve.clone(),
            ),
            Err(e) => return e,
        }
    };
    kit::stat(
        f,
        Stat {
            logo: posthog_logo(44.0),
            value: num(value, 0),
            delta: change,
            sub,
            spark: &curve,
            big: false,
        },
    )
}

pub fn posthog_chart(f: &mut Face) -> AnyElement {
    let q = posthog_query(f);
    let views = tr("Pageviews", "Pages vues");
    let (value, change, title, curve, naming) = if f.sample {
        let naming = (Vec::new(), tr("pageviews", "pages vues").to_string());
        (
            11_407.0,
            Some(9.0),
            views.to_string(),
            VIEWS.to_vec(),
            naming,
        )
    } else {
        match posthog_stats(f, &q) {
            Ok(s) => {
                let plain = q.metric == "events" && q.event == "$pageview";
                let title = match &s.insight {
                    Some(i) => i.clone(),
                    None if plain => views.into(),
                    None => caption(&q),
                };
                let curve = if s.curve.len() > 1 {
                    s.curve.clone()
                } else {
                    vec![s.value as f32; 2]
                };
                let unit = if plain {
                    tr("pageviews", "pages vues")
                } else if q.metric == "events" {
                    tr("events", "événements")
                } else {
                    tr("users", "utilisateurs")
                };
                let labels = if s.curve.len() > 1 {
                    s.labels.clone()
                } else {
                    Vec::new()
                };
                (s.value, s.change, title, curve, (labels, unit.to_string()))
            }
            Err(e) => return e,
        }
    };
    let blue = hex(0x1d4aff);
    area_card(
        f,
        posthog_logo(17.0),
        &title,
        value,
        change,
        curve,
        naming,
        blue,
    )
}

// GitHub, LeetCode.

fn github_disc(side: f32) -> Div {
    div()
        .size(zpx(side))
        .flex_none()
        .rounded_full()
        .bg(gpui::white())
        .flex()
        .items_center()
        .justify_center()
        .child(ui::glyph("github", side * 0.8, hex(0x0d1117)))
}

fn github_square(side: f32) -> Div {
    kit::logo_at(
        hex(0x0d1117),
        ui::glyph("github", side * 0.6, gpui::white()).into_any_element(),
        side,
        side / 4.0,
    )
}

fn github_user(f: &Face) -> String {
    f.text("user").trim().trim_start_matches('@').to_string()
}

pub fn github(f: &mut Face) -> AnyElement {
    let user = github_user(f);
    let (unread, user) = if f.sample {
        (7, tr("yourname", "votrenom").to_string())
    } else {
        let logo = github_disc(36.0);
        if user.is_empty() {
            return waiting(f, logo, "GitHub", None, Some(tr(ADD_USER.0, ADD_USER.1)));
        }
        let r = social::github(&user);
        let unread = r.value.as_ref().and_then(|g| g.unread);
        match unread {
            Some(n) => (n, user),
            None => {
                let missing = r.value.is_some().then(|| {
                    tr(
                        "Add a token in settings",
                        "Ajoutez un jeton dans les réglages",
                    )
                });
                return waiting(f, logo, "GitHub", r.error.as_deref(), missing);
            }
        }
    };
    let n = if unread >= 50 {
        "50+".into()
    } else {
        unread.to_string()
    };
    kit::tile(f.th)
        .px(zpx(14.0))
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(zpx(4.0))
                .child(f.fg(n, 24.0, 700.0, 0.0))
                .child(f.cut(
                    format!("{} – {user}", tr("Unread", "Non lues")),
                    11.0,
                    600.0,
                    f.th.dim,
                )),
        )
        .child(
            div()
                .absolute()
                .top(zpx(8.0))
                .right(zpx(9.0))
                .child(github_disc(22.0)),
        )
        .into_any_element()
}

pub fn github_overview(f: &mut Face) -> AnyElement {
    let user = github_user(f);
    let (unread, prs, stars) = if f.sample {
        (Some(7), Some(3), 248)
    } else {
        let missing = user.is_empty().then(|| tr(ADD_USER.0, ADD_USER.1));
        let r = if user.is_empty() {
            none()
        } else {
            social::github(&user)
        };
        match read(f, r, github_square(44.0), "GitHub", missing) {
            Ok(g) => (g.unread, g.pull_requests, g.stars),
            Err(e) => return e,
        }
    };
    let n = |v: Option<u64>| v.map_or("—".into(), |v| num(v as f64, 0));
    let unread = match unread {
        Some(50) => "50+".into(),
        v => n(v),
    };
    let row = |name: &str, value: String| {
        div()
            .flex()
            .justify_between()
            .child(f.dim(name, 11.0, 500.0))
            .child(f.fg(value, 11.0, 700.0, 0.0))
    };
    kit::tile(f.th)
        .gap(zpx(12.0))
        .pl(zpx(10.0))
        .pr(zpx(14.0))
        .child(github_square(44.0))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(zpx(4.5))
                .child(row(tr("Unread", "Non lues"), unread))
                .child(row("PRs", n(prs)))
                .child(row(tr("Stars", "Étoiles"), n(Some(stars)))),
        )
        .into_any_element()
}

/// Today's, the last seven days', the streak, the levels of the last days.
fn summary(days: &[Contribution], today: &str, cells: usize) -> (u32, u32, u32, Vec<u8>) {
    let upto: Vec<&Contribution> = days.iter().filter(|d| d.date.as_str() <= today).collect();
    let last = upto.last().filter(|d| d.date == today);
    let now = last.map_or(0, |d| d.count);
    let week = upto.iter().rev().take(7).map(|d| d.count).sum();
    // A streak survives a day that is not over.
    let skip = usize::from(last.is_some_and(|d| d.count == 0));
    let streak = upto
        .iter()
        .rev()
        .skip(skip)
        .take_while(|d| d.count > 0)
        .count();
    let mut levels: Vec<u8> = upto
        .iter()
        .rev()
        .take(cells)
        .rev()
        .map(|d| d.level)
        .collect();
    while levels.len() < cells {
        levels.insert(0, 0);
    }
    (now, week, streak as u32, levels)
}

pub fn github_activity(f: &mut Face) -> AnyElement {
    let cols = if f.xlarge() { 24usize } else { 14 };
    let th = f.th;
    let (today, week, streak, levels) = if f.sample {
        const LEVELS: [u8; 42] = [
            1, 3, 3, 0, 2, 0, 1, 3, 0, 3, 2, 3, 0, 0, 3, 2, 4, 3, 3, 3, 3, 2, 3, 2, 0, 3, 4, 0, 0,
            2, 2, 0, 2, 0, 3, 0, 0, 0, 2, 0, 2, 2,
        ];
        let levels = (0..cols * 3).map(|i| LEVELS[i % 42]).collect();
        (6, 37, 23, levels)
    } else {
        let user = github_user(f);
        let missing = user.is_empty().then(|| tr(ADD_USER.0, ADD_USER.1));
        let r = if user.is_empty() {
            none()
        } else {
            social::contributions(&user)
        };
        match read(f, r, github_square(44.0), "GitHub", missing) {
            Ok(days) => {
                let (y, m, d, ..) = local_now();
                summary(&days, &format!("{y:04}-{m:02}-{d:02}"), cols * 3)
            }
            Err(e) => return e,
        }
    };
    let part = |n: u32, word: &str| {
        div()
            .flex()
            .items_end()
            .gap(zpx(3.0))
            .child(f.fg(n.to_string(), 12.0, 700.0, 0.0))
            .child(f.dim(word, 10.5, 500.0))
    };
    let off = th.strong;
    kit::tile(th)
        .flex_col()
        .justify_center()
        .gap(zpx(5.0))
        .px(zpx(11.0))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .gap(zpx(6.0))
                .child(part(today, tr("today", "auj.")))
                .child(part(week, tr("week", "sem.")))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(zpx(3.0))
                        .child(ui::picture("flame", 17.0).my(zpx(-3.0)))
                        .child(part(streak, tr("streak", "série"))),
                ),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(zpx(33.0))
                .child(kit::draw_over(move |p, w, _| {
                    let cell = (w - (cols - 1) as f32 * 3.0) / cols as f32;
                    for (i, l) in levels.iter().enumerate() {
                        let x = (i % cols) as f32 * (cell + 3.0);
                        let y = (i / cols) as f32 * 12.0;
                        let color = match l {
                            0 => off,
                            1 => hex(0x0e4429),
                            2 => hex(0x006d32),
                            3 => hex(0x26a641),
                            _ => hex(0x39d353),
                        };
                        p.rect((x, y, cell, 9.0), 2.5, color);
                    }
                })),
        )
        .into_any_element()
}

pub fn leetcode_stats(f: &mut Face) -> AnyElement {
    let cols = if f.xlarge() { 24usize } else { 14 };
    let n = cols * 3;
    let th = f.th;
    let level = |c: u32| match c {
        0 => 0u8,
        1 => 1,
        2..=3 => 2,
        4..=6 => 3,
        _ => 4,
    };
    let (solved, streak, levels): (u64, usize, Vec<u8>) = if f.sample {
        const LEVELS: [u8; 42] = [
            3, 2, 0, 3, 0, 3, 0, 0, 2, 3, 0, 3, 2, 3, 2, 3, 2, 2, 3, 3, 2, 4, 3, 4, 2, 2, 3, 3, 2,
            4, 2, 2, 3, 3, 2, 3, 3, 4, 2, 0, 2, 3,
        ];
        (412, 14, (0..n).map(|i| LEVELS[i % 42]).collect())
    } else {
        let user = f.text("user").trim().to_string();
        let missing = user.is_empty().then(|| tr(ADD_USER.0, ADD_USER.1));
        let r = if user.is_empty() {
            none()
        } else {
            social::leetcode(&user)
        };
        let logo = kit::logo_at(
            hex(0xffa116),
            ui::glyph("brackets", 20.0, gpui::white()).into_any_element(),
            36.0,
            9.0,
        );
        match read(f, r, logo, "LeetCode", missing) {
            Ok(l) => {
                let today = unix_ms().div_euclid(86_400_000);
                let of = |back: i64| l.days.get(&(today - back)).copied().unwrap_or(0);
                let first = i64::from(of(0) == 0);
                let streak = (first..).take_while(|b| of(*b) > 0).count();
                // Columns are days: three rows, the newest at the bottom right.
                let levels = (0..n)
                    .map(|i| {
                        let day = (i % cols) * 3 + i / cols;
                        level(of((n - 1 - day) as i64))
                    })
                    .collect();
                (l.solved, streak, levels)
            }
            Err(e) => return e,
        }
    };
    let part = |n: String, word: &str| {
        div()
            .flex()
            .items_end()
            .gap(zpx(3.0))
            .child(f.fg(n, 13.0, 700.0, 0.0))
            .child(f.dim(word, 11.0, 600.0))
    };
    let off = th.strong;
    kit::tile(th)
        .flex_col()
        .justify_center()
        .gap(zpx(6.0))
        .px(zpx(14.0))
        .child(
            div()
                .w_full()
                .flex()
                .items_end()
                .justify_between()
                .child(part(solved.to_string(), tr("solved", "résolus")))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(zpx(3.0))
                        .child(ui::picture("flame-leet", 10.0))
                        .child(part(streak.to_string(), tr("streak", "série"))),
                ),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(zpx(30.0))
                .child(kit::draw_over(move |p, w, _| {
                    let step = (w - 8.0) / (cols - 1) as f32;
                    for (i, l) in levels.iter().enumerate() {
                        let color = match l {
                            0 => off,
                            1 => hex(0x6b4a12),
                            2 => hex(0x9a6a14),
                            3 => hex(0xd48b14),
                            _ => hex(0xffa116),
                        };
                        let x = (i % cols) as f32 * step + 4.0;
                        p.disc((x, (i / cols) as f32 * 11.0 + 4.0), 4.0, color);
                    }
                })),
        )
        .into_any_element()
}

// Crypto.

/// "BTCUSDT" -> ("BTC", "USDT").
fn pair(symbol: &str) -> (&str, &str) {
    const QUOTES: [&str; 9] = [
        "USDT", "USDC", "FDUSD", "BUSD", "EUR", "TRY", "BTC", "ETH", "BNB",
    ];
    QUOTES
        .iter()
        .find_map(|q| {
            let base = symbol.strip_suffix(q)?;
            (!base.is_empty()).then_some((base, *q))
        })
        .unwrap_or((symbol, ""))
}

fn price(p: f64) -> String {
    let digits = if p >= 1000.0 {
        2
    } else if p >= 1.0 {
        3
    } else {
        6
    };
    // Zeros at the end go, but for two decimals.
    let mut s = num(p, digits);
    let sep = if glint_i18n::is_continental() {
        ','
    } else {
        '.'
    };
    while s.ends_with('0') && s.rsplit(sep).next().is_some_and(|d| d.len() > 2) {
        s.pop();
    }
    s
}

pub fn crypto(f: &mut Face) -> AnyElement {
    let th = f.th;
    let mut symbol = f.text("symbol").trim().to_uppercase();
    if symbol.is_empty() {
        symbol = "BTCUSDT".into();
    }
    let (quote, error) = if f.sample {
        const LINE: [f32; 28] = [
            0., 2., 4., 6., 7., 7.5, 7., 6., 4., 2., 1., 0.5, 0., 0.5, 2., 4., 6., 8., 9.5, 10.,
            9.5, 8., 6., 4., 3., 2.5, 3., 3.5,
        ];
        let q = Quote {
            price: 80_852.4,
            change: 2.41,
            line: LINE.map(|v| 80_000.0 + v * 140.0).to_vec(),
        };
        (Some(Arc::new(q)), None)
    } else {
        let r = social::crypto(&symbol);
        (r.value, r.error)
    };
    let (base, q) = pair(&symbol);
    let (coin, glyph) = match base {
        "BTC" => (hex(0xf7931a), "₿"),
        "ETH" => (hex(0x627eea), "Ξ"),
        "SOL" => (hex(0x9945ff), "◎"),
        "BNB" => (hex(0xf3ba2f), "B"),
        "XRP" => (hex(0x23292f), "X"),
        "DOGE" => (hex(0xc2a633), "Ð"),
        b => (th.strong, b.get(..1).unwrap_or("?")),
    };
    let up = quote.as_ref().is_none_or(|q| q.change >= 0.0);
    let color = if up { th.green } else { th.red };
    let name = if q.is_empty() {
        base.to_string()
    } else {
        format!("{base}/{q}")
    };
    let line = quote.as_ref().map_or(Vec::new(), |q| q.line.clone());
    let readings = line.clone();
    kit::tile(th)
        .flex_col()
        .justify_between()
        .pt(zpx(7.0))
        .px(zpx(12.0))
        .pb(zpx(9.0))
        .child(
            div()
                .w_full()
                .flex()
                .items_start()
                .justify_between()
                .gap(zpx(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(zpx(6.0))
                        .child(
                            div()
                                .size(zpx(18.0))
                                .flex_none()
                                .rounded_full()
                                .bg(coin)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(f.t(glyph, 11.0, 800.0, 0.0, gpui::white())),
                        )
                        .child(f.fg(name, 13.0, 700.0, 0.0)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_end()
                        .gap(zpx(2.0))
                        .map(|d| match &quote {
                            Some(q) => d.child(f.fg(price(q.price), 15.0, 700.0, 0.0)).child(f.t(
                                format!("{} {:.2}%", if up { "▲" } else { "▼" }, q.change.abs()),
                                11.5,
                                600.0,
                                0.0,
                                color,
                            )),
                            None => d.child(f.dim(
                                match &error {
                                    Some(e) => failure("Binance", e),
                                    None => "…".into(),
                                },
                                10.0,
                                600.0,
                            )),
                        }),
                ),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(zpx(22.0))
                .child(kit::draw_over(move |p, w, h| {
                    if line.len() < 2 {
                        return;
                    }
                    let max = line.iter().copied().fold(f32::MIN, f32::max);
                    let min = line.iter().copied().fold(f32::MAX, f32::min);
                    let range = if max > min { max - min } else { 1.0 };
                    let points: Vec<(f32, f32)> = line
                        .iter()
                        .enumerate()
                        .map(|(i, v)| {
                            (
                                i as f32 / (line.len() - 1) as f32 * w,
                                h - 2.0 - (v - min) / range * (h - 5.0),
                            )
                        })
                        .collect();
                    let mut under = points.clone();
                    under.extend([(w, h), (0.0, h)]);
                    p.fill(&under, kit::down(color.opacity(0.32), color.opacity(0.0)));
                    p.line(&points, 2.0, color);
                    if let Some(end) = points.last() {
                        p.disc(*end, 3.0, color);
                    }
                }))
                .children(probe::probe(f, "line", move |x| {
                    let n = readings.len();
                    if n < 2 {
                        return None;
                    }
                    let v = probe::lerp_at(&readings, probe::sample_pos(x, n));
                    let first = readings[0];
                    let pct =
                        f64::from((v - first) / if first == 0.0 { 1.0 } else { first }) * 100.0;
                    let sign = if pct >= 0.0 { "+" } else { "" };
                    let title = fmt(
                        tr("{} since start", "{} depuis le début"),
                        &[&format!("{sign}{}%", num(pct, 2))],
                    );
                    Some((Some(title), price(f64::from(v))))
                })),
        )
        .into_any_element()
}

// Steam.

fn steam_mark(f: &Face, side: f32) -> Div {
    kit::logo_at(
        f.th.strong,
        ui::glyph("gamepad", side * 0.6, f.th.dim).into_any_element(),
        side,
        9.0,
    )
}

/// "45 min", "3.5 h", "120 h".
fn playtime(minutes: u64) -> String {
    if minutes < 60 {
        return format!("{minutes} min");
    }
    let h = minutes as f64 / 60.0;
    if h < 10.0 {
        let s = num(h, 1);
        let s = s.strip_suffix(".0").or(s.strip_suffix(",0")).unwrap_or(&s);
        format!("{s} h")
    } else {
        format!("{} h", num(h.round(), 0))
    }
}

fn friend_line(p: &Friend) -> String {
    match &p.game {
        Some(g) => fmt(tr("{} in {}", "{} joue à {}"), &[&p.name, g]),
        None => {
            let state = match p.state {
                2 => tr("Busy", "Occupé"),
                3 => tr("Away", "Absent"),
                4 => tr("Snooze", "En veille"),
                _ => tr("Online", "En ligne"),
            };
            format!("{} · {state}", p.name)
        }
    }
}

fn steam_example() -> Steam {
    let game = |id, name: &str, minutes_2weeks| Game {
        id,
        name: name.into(),
        icon: None,
        minutes_2weeks,
    };
    let friend = |name: &str, state, game: Option<&str>| Friend {
        name: name.into(),
        avatar: None,
        state,
        game: game.map(String::from),
    };
    Steam {
        public: true,
        games: Some(vec![
            game(1, "Orbital Drift", 312),
            game(2, "Lantern Keep", 95),
            game(3, "Tiny Harbor", 40),
        ]),
        friends: Some(vec![
            friend("Mika", 1, Some("Orbital Drift")),
            friend("Jonas", 1, None),
            friend("Rae", 3, None),
        ]),
    }
}

/// The most played games of the last two weeks, the friends online.
pub fn steam(f: &mut Face) -> AnyElement {
    let th = f.th;
    let data = if f.sample {
        Arc::new(steam_example())
    } else {
        let raw = f.text("id");
        let id = steam::id_of(&raw).map(String::from);
        let missing = if raw.trim().is_empty() {
            Some(tr(
                "Add your SteamID64 in settings",
                "Ajoutez votre SteamID64 dans les réglages",
            ))
        } else if id.is_none() {
            Some(tr(
                "That isn't a SteamID64 (17 digits starting 7656119)",
                "Ce n'est pas un SteamID64 (17 chiffres commençant par 7656119)",
            ))
        } else {
            None
        };
        let r = id.map_or_else(none, |id| steam::steam(&id));
        match read(f, r, steam_mark(f, 36.0), "Steam", missing) {
            Ok(d) => d,
            Err(e) => return e,
        }
    };
    let medium = f.size == Size::Medium;
    let line = th.line;
    let note = |title: &str, hint: &str| {
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .px(zpx(8.0))
            .flex()
            .items_center()
            .gap(zpx(8.0))
            .when(!medium, |d| d.child(steam_mark(f, 30.0)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(zpx(3.0))
                    .child(f.cut(title.to_string(), 11.5, 700.0, th.fg))
                    .child(
                        ui::text(hint.to_string(), 9.0, th.dim)
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .line_height(relative(1.2))
                            .line_clamp(3),
                    ),
            )
            .into_any_element()
    };
    let game = |i: usize, g: &Game| {
        let id = g.id;
        let hover = th.hover;
        let icon = div()
            .relative()
            .size(zpx(34.0))
            .flex_none()
            .rounded(zpx(9.0))
            .bg(th.strong)
            .flex()
            .items_center()
            .justify_center()
            .map(|d| match &g.icon {
                Some(p) => d.child(ui::photo(Photo::Bytes(p.clone()), Fit::Cover, zoomed(9.0))),
                None => d.child(ui::glyph("gamepad", 19.0, th.dim)),
            });
        let el = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .px(zpx(8.0))
            .rounded(zpx(12.0))
            .flex()
            .items_center()
            .gap(zpx(8.0))
            .when(i > 0, |d| d.border_l(zpx(1.0)).border_color(line))
            .child(icon)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(zpx(4.0))
                    .child(f.cut(g.name.clone(), 11.5, 700.0, th.fg))
                    .child(f.cut(
                        fmt(
                            tr("{} in 2 weeks", "{} sur 2 semaines"),
                            &[&playtime(g.minutes_2weeks)],
                        ),
                        9.5,
                        600.0,
                        th.dim,
                    )),
            );
        kit::press(f, ("game", i), el, move |_, _| steam::play(id))
            .when(f.live, |d| d.hover(move |s| s.bg(hover)))
            .into_any_element()
    };
    let avatar = |p: &Friend, side: f32| {
        let dot = match (&p.game, p.state) {
            (Some(_), _) => th.green,
            (None, 1 | 5 | 6) => th.blue,
            _ => th.faint,
        };
        let initial: String = p.name.chars().take(1).collect::<String>().to_uppercase();
        div()
            .relative()
            .size(zpx(side))
            .flex_none()
            .ml(zpx(-side / 4.0))
            .rounded_full()
            .border(zpx(2.0))
            .border_color(th.popover)
            .bg(th.strong)
            .flex()
            .items_center()
            .justify_center()
            .map(|d| match &p.avatar {
                Some(a) => d.child(ui::photo(
                    Photo::Bytes(a.clone()),
                    Fit::Cover,
                    zoomed(side / 2.0),
                )),
                None => d.child(f.dim(initial, 10.0, 700.0)),
            })
            .child(
                div()
                    .absolute()
                    .right(zpx(-3.0))
                    .bottom(zpx(-3.0))
                    .size(zpx(7.0))
                    .rounded_full()
                    .border(zpx(1.0))
                    .border_color(th.popover)
                    .bg(dot),
            )
    };
    let friends = |compact: bool| -> AnyElement {
        let Some(all) = &data.friends else {
            let hint = tr(
                "In Steam's Privacy Settings, set Friends List to Public",
                "Dans les paramètres de confidentialité de Steam, réglez Liste d'amis sur Public",
            );
            return if compact {
                div()
                    .w(zpx(66.0))
                    .h_full()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(zpx(2.0))
                    .child(f.fg(tr("Friends", "Amis"), 9.5, 700.0, 0.0))
                    .child(f.dim(tr("hidden", "masqués"), 9.5, 600.0))
                    .into_any_element()
            } else {
                note(tr("Friends hidden", "Amis masqués"), hint)
            };
        };
        let side = if compact { 20.0 } else { 24.0 };
        let faces = div()
            .flex_none()
            .flex()
            .pl(zpx(side / 4.0))
            .children(all.iter().take(3).map(|p| avatar(p, side)));
        let n = fmt(tr("{} online", "{} en ligne"), &[&all.len()]);
        if compact {
            return div()
                .w(zpx(66.0))
                .h_full()
                .flex_none()
                .border_l(zpx(1.0))
                .border_color(line)
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(zpx(4.0))
                .map(|d| {
                    if all.is_empty() {
                        d.child(f.fg(tr("No one", "Personne"), 9.5, 700.0, 0.0))
                            .child(f.dim(tr("online", "en ligne"), 9.5, 600.0))
                    } else {
                        d.child(faces).child(f.fg(n, 9.5, 700.0, 0.0))
                    }
                })
                .into_any_element();
        }
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .px(zpx(8.0))
            .flex()
            .items_center()
            .gap(zpx(8.0))
            .child(faces)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(zpx(4.0))
                    .child(f.cut(
                        if all.is_empty() {
                            tr("No friends online", "Aucun ami en ligne").into()
                        } else {
                            n
                        },
                        11.5,
                        700.0,
                        th.fg,
                    ))
                    .child(
                        f.cut(
                            all.first().map_or(
                                tr(
                                    "Nobody to play with right now",
                                    "Personne avec qui jouer pour le moment",
                                )
                                .to_string(),
                                friend_line,
                            ),
                            9.5,
                            600.0,
                            th.dim,
                        ),
                    ),
            )
            .into_any_element()
    };
    let base = kit::tile(th).px(zpx(4.0));
    if !data.public {
        return base
            .child(note(
                tr("Profile is private", "Profil privé"),
                tr(
                    "Steam > Edit Profile > Privacy Settings: set My profile and Game details to Public",
                    "Steam > Modifier le profil > Paramètres de confidentialité : réglez Mon profil et Détails des jeux sur Public",
                ),
            ))
            .into_any_element();
    }
    let shown: Vec<AnyElement> = match &data.games {
        None => vec![note(
            tr("Games hidden", "Jeux masqués"),
            tr(
                "In Steam's Privacy Settings, set Game details to Public",
                "Dans les paramètres de confidentialité de Steam, réglez Détails des jeux sur Public",
            ),
        )],
        Some(g) if g.is_empty() && !medium => vec![note(
            tr("No recent games", "Aucun jeu récent"),
            tr(
                "Nothing played in the last 2 weeks",
                "Aucun jeu lancé ces 2 dernières semaines",
            ),
        )],
        Some(g) => g
            .iter()
            .take(if f.xlarge() { 2 } else { 1 })
            .enumerate()
            .map(|(i, g)| game(i, g))
            .collect(),
    };
    let alone = medium && data.games.as_ref().is_some_and(Vec::is_empty);
    base.children(shown)
        .when(!medium || alone, |d| d.child(friends(!alone)))
        .into_any_element()
}

// osu!

const PINK: u32 = 0xff66aa;

fn osu_logo(side: f32) -> Div {
    let s = side * 1.11;
    let layer = |name: &str| {
        div()
            .absolute()
            .top(zpx((side - s) / 2.0))
            .left(zpx((side - s) / 2.0))
            .child(ui::picture(name, s))
    };
    div()
        .relative()
        .size(zpx(side))
        .flex_none()
        .child(layer("osu-logo"))
        .child(layer("osu-wordmark"))
}

fn osu_example() -> Player {
    let play =
        |grade: &str, pp, accuracy, combo, mods: &str, title: &str, version: &str, stars| Play {
            grade: grade.into(),
            pp,
            accuracy,
            combo,
            mods: mods.into(),
            at: None,
            title: title.into(),
            artist: String::new(),
            version: version.into(),
            stars,
        };
    Player {
        name: "circle_clicker".into(),
        country: "FR".into(),
        avatar: None,
        global_rank: Some(18_342),
        country_rank: Some(912),
        pp: 6284.7,
        accuracy: 0.9841,
        level: 101,
        level_progress: 0.64,
        ranks: (0..90)
            .map(|i| (21_900.0 - f64::from(i) * 41.0 + (f64::from(i) / 4.0).sin() * 160.0) as u64)
            .collect(),
        best: vec![
            play(
                "SH",
                Some(412.6),
                0.9912,
                1483,
                "HDDT",
                "Neon Harbor",
                "Midnight Extra",
                6.84,
            ),
            play(
                "S",
                Some(398.1),
                0.9874,
                1102,
                "HR",
                "Paper Satellites",
                "Insane+",
                6.51,
            ),
        ],
        recent: vec![
            Play {
                at: Some(unix_ms() - 42 * 60_000),
                ..play(
                    "A",
                    Some(241.3),
                    0.9688,
                    812,
                    "HD",
                    "Glass Orchard",
                    "Expert",
                    5.92,
                )
            },
            Play {
                at: Some(unix_ms() - 55 * 60_000),
                ..play(
                    "F",
                    None,
                    0.9411,
                    403,
                    "",
                    "Hollow Metronome",
                    "Extreme",
                    6.3,
                )
            },
        ],
        ..Default::default()
    }
}

fn osu_player(f: &Face) -> Result<Arc<Player>, AnyElement> {
    if f.sample {
        return Ok(Arc::new(osu_example()));
    }
    let user = f.text("user").trim().to_string();
    let missing = user.is_empty().then(|| {
        tr(
            "Add your osu! user name in settings",
            "Ajoutez votre nom d'utilisateur osu! dans les réglages",
        )
    });
    let r = if user.is_empty() {
        none()
    } else {
        osu::player(&user, &f.text("mode"))
    };
    read(f, r, osu_logo(36.0), "osu!", missing)
}

/// #1,234 under 100K, then #123K, #1.2M.
fn rank(r: Option<u64>) -> String {
    match r {
        None | Some(0) => "—".into(),
        Some(r) if r < 100_000 => format!("#{}", num(r as f64, 0)),
        Some(r) if r < 1_000_000 => format!("#{:.0}K", r as f64 / 1e3),
        Some(r) => format!("#{:.1}M", r as f64 / 1e6),
    }
}

fn pp(v: f64) -> String {
    format!("{}pp", num(v.round(), 0))
}

fn accuracy(v: f64) -> String {
    let s = num(v * 100.0, 2);
    if glint_i18n::is_continental() && glint_i18n::current() != glint_i18n::Language::It {
        format!("{s} %")
    } else {
        format!("{s}%")
    }
}

/// How many ranks were climbed in 30 days.
fn climb(f: &Face, ranks: &[u64]) -> Option<AnyElement> {
    let last = *ranks.last()? as i64;
    let from = ranks[ranks.len().saturating_sub(31)] as i64;
    let up = from - last;
    if up == 0 || ranks.len() < 2 {
        return None;
    }
    let color = if up > 0 { f.th.green } else { f.th.red };
    let sign = if up > 0 { "▲" } else { "▼" };
    Some(
        f.t(
            format!("{sign}{}", count(up.unsigned_abs() as f64)),
            8.5,
            700.0,
            0.0,
            color,
        )
        .into_any_element(),
    )
}

fn kicker(f: &Face, s: &str) -> gpui::Canvas<()> {
    f.t(s.to_uppercase(), 8.5, 700.0, 0.04, hex(PINK))
}

fn mode_name(f: &Face) -> &'static str {
    match f.text("mode").as_str() {
        "taiko" => "taiko",
        "fruits" => "catch",
        "mania" => "mania",
        _ => "osu!",
    }
}

pub fn osu_profile(f: &mut Face) -> AnyElement {
    let p = match osu_player(f) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let th = f.th;
    let wide = f.size != Size::Medium;
    let side = if wide { 44.0 } else { 38.0 };
    let avatar = match &p.avatar {
        Some(a) => div()
            .relative()
            .size(zpx(side))
            .flex_none()
            .child(ui::photo(
                Photo::Bytes(a.clone()),
                Fit::Cover,
                zoomed(side * 0.28),
            )),
        None => osu_logo(side),
    };
    kit::tile(th)
        .gap(zpx(9.0))
        .px(zpx(10.0))
        .child(avatar)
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
                        .gap(zpx(5.0))
                        .child(f.cut(p.name.clone(), 11.0, 700.0, th.fg))
                        .when(wide, |d| {
                            d.child(
                                div()
                                    .flex_none()
                                    .px(zpx(4.0))
                                    .py(zpx(1.0))
                                    .rounded(zpx(4.0))
                                    .bg(th.hover)
                                    .child(f.dim(&p.country, 8.0, 700.0)),
                            )
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_end()
                        .child(f.fg(rank(p.global_rank), 17.0, 700.0, -0.02))
                        .when(wide, |d| {
                            d.child(div().pb(zpx(1.5)).child(f.dim(
                                format!(" · {}", pp(p.pp)),
                                11.0,
                                600.0,
                            )))
                        }),
                )
                .child(if wide {
                    div()
                        .flex()
                        .items_center()
                        .gap(zpx(5.0))
                        .child(f.dim(format!("Lv {}", p.level), 8.5, 600.0))
                        .child(div().flex_1().child(kit::bar(
                            p.level_progress,
                            4.0,
                            th.strong,
                            hex(PINK),
                        )))
                        .child(f.dim(accuracy(p.accuracy), 8.5, 600.0))
                } else {
                    div().child(f.dim(pp(p.pp), 9.5, 600.0))
                }),
        )
        .into_any_element()
}

pub fn osu_rank(f: &mut Face) -> AnyElement {
    let p = match osu_player(f) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let th = f.th;
    let mode = mode_name(f);
    if f.small() {
        return kit::tile(th)
            .flex_col()
            .justify_center()
            .gap(zpx(3.0))
            .child(kicker(f, mode))
            .child(f.fg(rank(p.global_rank), 13.0, 800.0, -0.03))
            .children(climb(f, &p.ranks))
            .into_any_element();
    }
    // The last 30 days, upwards when the rank gets better.
    let days = &p.ranks[p.ranks.len().saturating_sub(30)..];
    let worst = days.iter().copied().max().unwrap_or(0) as f32;
    let best = days.iter().copied().min().unwrap_or(0) as f32;
    let span = (worst - best).max(1.0);
    let curve: Vec<f32> = days
        .iter()
        .map(|r| worst - *r as f32 + span * 0.15)
        .collect();
    kit::tile(th)
        .gap(zpx(6.0))
        .pl(zpx(12.0))
        .pr(zpx(10.0))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(zpx(4.0))
                .child(
                    div()
                        .flex()
                        .gap(zpx(3.0))
                        .child(kicker(f, mode))
                        .children(climb(f, &p.ranks)),
                )
                .child(f.fg(rank(p.global_rank), 18.0, 800.0, -0.03))
                .child(f.dim(
                    format!("{} {}", p.country, rank(p.country_rank)),
                    9.5,
                    600.0,
                )),
        )
        .when(curve.len() > 1, |d| {
            d.child(kit::sparkline(
                &curve,
                46.0,
                30.0,
                span * 1.3,
                hex(PINK),
                false,
            ))
        })
        .into_any_element()
}

/// One play, or two side by side.
fn plays(f: &Face, list: &[Play], best: bool) -> AnyElement {
    let th = f.th;
    let n = if f.xlarge() { 2 } else { 1 };
    if list.is_empty() {
        let text = if best {
            tr(
                "No ranked plays yet",
                "Aucune partie classée pour l'instant",
            )
        } else {
            tr(
                "No plays in the last 24 hours",
                "Aucune partie ces dernières 24 heures",
            )
        };
        return kit::tile(th)
            .gap(zpx(9.0))
            .px(zpx(12.0))
            .child(osu_logo(30.0))
            .child(f.cut(text, 9.5, 600.0, th.dim))
            .into_any_element();
    }
    let play = |i: usize, p: &Play| {
        let (grade, color) = match p.grade.as_str() {
            "XH" => ("SS", hex(0xcfd8e6)),
            "X" => ("SS", hex(0xffd84a)),
            "SH" => ("S", hex(0xcfd8e6)),
            "S" => ("S", hex(0xffc53d)),
            "A" => ("A", hex(0x5fd36b)),
            "B" => ("B", hex(0x4aa3ff)),
            "C" => ("C", hex(0xc46bff)),
            "F" => ("F", th.faint),
            _ => ("D", hex(0xff5a5a)),
        };
        let label = if best {
            fmt(tr("Top play #{}", "Meilleure partie n°{}"), &[&(i + 1)])
        } else {
            match p.at {
                Some(at) => {
                    let m = ((unix_ms() - at).max(0) + 30_000) / 60_000;
                    let h = (m + 30) / 60;
                    match m {
                        0..60 => fmt(tr("{}m ago", "il y a {} min"), &[&m]),
                        _ if h < 48 => fmt(tr("{}h ago", "il y a {} h"), &[&h]),
                        _ => fmt(tr("{}d ago", "il y a {} j"), &[&((h + 12) / 24)]),
                    }
                }
                None => tr("Recent", "Récente").into(),
            }
        };
        let mods = if p.mods.is_empty() {
            String::new()
        } else {
            format!("+{}", p.mods)
        };
        let (top, under) = match p.pp {
            Some(v) => (pp(v), accuracy(p.accuracy)),
            None => (accuracy(p.accuracy), format!("{}x", p.combo)),
        };
        div()
            .flex_1()
            .min_w_0()
            .px(zpx(7.0))
            .flex()
            .items_center()
            .gap(zpx(8.0))
            .when(i > 0, |d| d.border_l(zpx(1.0)).border_color(th.line))
            .child(
                div()
                    .w(zpx(30.0))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .text_size(zpx(24.0))
                    .line_height(relative(1.0))
                    .font_weight(gpui::FontWeight::BLACK)
                    .text_color(color)
                    .child(grade),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(zpx(4.0))
                    .child(f.cut(label.to_uppercase(), 8.5, 700.0, hex(PINK)))
                    .child(f.cut(p.title.clone(), 11.5, 700.0, th.fg))
                    .child(
                        div()
                            .min_w_0()
                            .flex()
                            .gap(zpx(4.0))
                            .child(f.cut(
                                format!("★{:.2} {}", p.stars, p.version),
                                9.5,
                                600.0,
                                th.dim,
                            ))
                            .when(!mods.is_empty(), |d| {
                                d.child(div().flex_none().child(f.fg(mods, 9.5, 800.0, 0.0)))
                            }),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .items_end()
                    .gap(zpx(3.0))
                    .child(f.fg(top, 12.5, 800.0, 0.0))
                    .child(f.dim(under, 9.0, 600.0)),
            )
    };
    kit::tile(th)
        .px(zpx(4.0))
        .children(list.iter().take(n).enumerate().map(|(i, p)| play(i, p)))
        .into_any_element()
}

pub fn osu_best(f: &mut Face) -> AnyElement {
    match osu_player(f) {
        Ok(p) => plays(f, &p.best, true),
        Err(e) => e,
    }
}

pub fn osu_recent(f: &mut Face) -> AnyElement {
    match osu_player(f) {
        Ok(p) => plays(f, &p.recent, false),
        Err(e) => e,
    }
}

#[cfg(test)]
mod tests {
    use glint_platform::time::{civil_from_days, days_from_civil};

    use super::*;

    fn day(n: i64) -> String {
        let (y, m, d) = civil_from_days(days_from_civil(2026, 11, 1) + n);
        format!("{y:04}-{m:02}-{d:02}")
    }

    #[test]
    fn a_streak_survives_today() {
        let days: Vec<Contribution> = [1, 0, 2, 3, 4, 0]
            .into_iter()
            .enumerate()
            .map(|(i, count)| Contribution {
                date: day(i as i64),
                count,
                level: count as u8,
            })
            .collect();
        let (today, week, streak, levels) = summary(&days, &day(5), 8);
        assert_eq!((today, week, streak), (0, 10, 3));
        assert_eq!(levels, [0, 0, 1, 0, 2, 3, 4, 0]);
    }

    #[test]
    fn pairs_are_split() {
        assert_eq!(pair("BTCUSDT"), ("BTC", "USDT"));
        assert_eq!(pair("ETHBTC"), ("ETH", "BTC"));
        assert_eq!(pair("BTC"), ("BTC", ""));
    }

    #[test]
    fn ranks_are_short() {
        assert_eq!(rank(None), "—");
        assert_eq!(rank(Some(123_456)), "#123K");
        assert_eq!(rank(Some(1_250_000)), "#1.2M");
    }
}
