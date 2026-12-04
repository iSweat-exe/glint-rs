// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Clocks: day, month and year progress, Clock & Weather, Today.

use glint_i18n::t;
use glint_online::weather;
use glint_platform::time::days_from_civil;
use glint_ui::{self as ui, zpx};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, rgb};

use crate::face::{Face, Now, month_day, short_month};
use crate::kit;
use crate::model::Size;

/// Thursday, October 1, 2026, 5:04 PM.
const EXAMPLE: Now = Now::new(2026, 10, 1, 3, 17, 4);

/// 30 dots of 48 minutes.
pub fn day_progress(f: &mut Face) -> AnyElement {
    let now = f.now(EXAMPLE);
    let frac = f64::from(now.minutes()) / 1440.0;
    let lit = (frac * 30.0) as u32;
    let label = month_day(now.month, now.day);
    if f.size == Size::Large {
        kit::dot_grid(f, 30, lit, 15, 10.0, 3.6, label, frac)
    } else {
        kit::dot_grid(f, 30, lit, 10, 9.0, 3.0, label, frac)
    }
}

/// A dot for each day.
pub fn month_progress(f: &mut Face) -> AnyElement {
    let now = f.now(Now::new(2026, 10, 1, 3, 23, 10));
    let (y, m) = (now.year, i64::from(now.month));
    let next = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    let days = (days_from_civil(next.0, next.1, 1) - days_from_civil(y, m, 1)) as u32;
    let frac = (f64::from(now.day - 1) + f64::from(now.minutes()) / 1440.0) / f64::from(days);
    let label = format!("{} {}", short_month(now.month), now.year);
    if f.size == Size::Large {
        kit::dot_grid(f, days, now.day, 16, 9.0, 3.4, label, frac)
    } else {
        kit::dot_grid(f, days, now.day, 11, 8.0, 3.0, label, frac)
    }
}

pub fn year_progress(f: &mut Face) -> AnyElement {
    let now = f.now(Now::new(2026, 10, 1, 3, 12, 0));
    let first = days_from_civil(now.year, 1, 1);
    let days = days_from_civil(now.year + 1, 1, 1) - first;
    let today = days_from_civil(now.year, now.month.into(), now.day.into()) - first;
    let frac = (today as f64 + f64::from(now.minutes()) / 1440.0) / days as f64;
    let label = now.year.to_string();
    let (cols, dot, gap) = if f.size == Size::Large {
        (20, 6.4, 3.0)
    } else {
        (14, 6.0, 2.6)
    };
    let total = cols * 4;
    let lit = (frac * f64::from(total)) as u32;
    kit::dot_grid(f, total, lit, cols, dot, gap, label, frac)
}

/// "4:12", "PM".
fn clock(now: &Now, hour12: bool) -> (String, &'static str) {
    if hour12 {
        let h = match now.hour % 12 {
            0 => 12,
            h => h,
        };
        let suffix = if now.hour < 12 { "AM" } else { "PM" };
        (format!("{h}:{:02}", now.minute), suffix)
    } else {
        (format!("{:02}:{:02}", now.hour, now.minute), "")
    }
}

/// The time on red, the date on black, the temperature in a disc.
pub fn clock_weather(f: &mut Face) -> AnyElement {
    let now = f.now(Now::new(2026, 10, 15, 3, 16, 12));
    let hour12 = f.sample || f.text("format") == "12h";
    let temp = if f.sample {
        Some(23.0)
    } else {
        weather::forecast().map(|w| w.temp)
    };
    let (time, suffix) = clock(&now, hour12);
    let weekday = t().common.weekdays[now.weekday];
    let white = gpui::white();
    let small = f.small();
    let size = if small { 17.0 } else { 26.0 };
    let r = |v: f32| zpx(v);
    let time = div()
        .bg(f.th.red)
        .flex()
        .items_center()
        .justify_center()
        .gap(zpx(1.0))
        .child(f.t(time, size, 700.0, -0.03, white))
        .when(!suffix.is_empty(), |d| {
            d.child(
                div()
                    .h(zpx(size))
                    .flex()
                    .items_end()
                    .pb(zpx(size * 0.1))
                    .child(f.t(suffix, size / 2.0, 700.0, 0.0, white)),
            )
        });
    let (wd, day) = if small { (8.5, 14.0) } else { (8.0, 12.0) };
    let date = div()
        .bg(f.th.black)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(zpx(1.0))
        .child(f.t(weekday, wd, 600.0, 0.0, white.opacity(0.86)))
        .child(f.t(now.day.to_string(), day, 700.0, 0.0, white));
    let (disc, text) = if small { (26.0, 9.5) } else { (28.0, 10.0) };
    let temp = div().flex().items_center().justify_center().child(
        div()
            .size(zpx(disc))
            .rounded_full()
            .bg(rgb(0xe5e5ea))
            .flex()
            .items_center()
            .justify_center()
            .child(f.t(
                temp.map_or("--".into(), |v| format!("{v:.0}°")),
                text,
                600.0,
                0.0,
                kit::hex(0x1d1d1f),
            )),
    );
    if small {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(zpx(2.0))
            .child(
                time.h(zpx(33.0))
                    .rounded_tl(r(14.0))
                    .rounded_tr(r(14.0))
                    .rounded_br(r(12.0))
                    .rounded_bl(r(4.0)),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .gap(zpx(2.0))
                    .child(
                        date.w(zpx(34.0))
                            .h_full()
                            .rounded_tl(r(4.0))
                            .rounded_tr(r(4.0))
                            .rounded_br(r(4.0))
                            .rounded_bl(r(14.0)),
                    )
                    .child(temp.flex_1().h_full()),
            )
            .into_any_element()
    } else {
        div()
            .size_full()
            .flex()
            .gap(zpx(2.0))
            .child(time.flex_1().h_full().rounded_l(r(16.0)).rounded_r(r(4.0)))
            .child(
                div()
                    .w(zpx(40.0))
                    .h_full()
                    .flex()
                    .flex_col()
                    .gap(zpx(2.0))
                    .child(
                        date.flex_1()
                            .rounded_tl(r(4.0))
                            .rounded_tr(r(16.0))
                            .rounded_br(r(4.0))
                            .rounded_bl(r(4.0)),
                    )
                    .child(temp.h(zpx(30.0))),
            )
            .into_any_element()
    }
}

/// The weekday in red over the date, a hairline, the time over the weather.
pub fn today(f: &mut Face) -> AnyElement {
    let now = f.now(EXAMPLE);
    // Not chosen: as the language writes hours.
    let hour12 = f.sample
        || match f.chosen("format").as_deref() {
            Some(v) => v == "12h",
            None => !glint_i18n::is_continental(),
        };
    let sky = if f.sample {
        Some((36.0, weather::Sky::Clear, true))
    } else {
        weather::forecast().map(|w| (w.temp, w.sky, w.day))
    };
    let (time, suffix) = clock(&now, hour12);
    let th = f.th;
    kit::tile(th)
        .px(zpx(16.0))
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_start()
                .gap(zpx(5.0))
                .child(f.t(
                    t().common.weekdays_long[now.weekday].to_uppercase(),
                    10.0,
                    700.0,
                    0.06,
                    th.red,
                ))
                .child(f.fg(month_day(now.month, now.day), 19.0, 700.0, -0.02)),
        )
        .child(
            div()
                .mx(zpx(14.0))
                .w(zpx(1.0))
                .h(gpui::relative(0.66))
                .bg(th.fg.opacity(th.fg.a * 0.16)),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_end()
                .gap(zpx(6.0))
                .child(
                    div()
                        .flex()
                        .items_end()
                        .gap(zpx(2.0))
                        .child(f.fg(time, 17.0, 700.0, -0.02))
                        .when(!suffix.is_empty(), |d| {
                            d.child(div().pb(zpx(1.5)).child(f.fg(suffix, 9.0, 700.0, 0.0)))
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(zpx(4.0))
                        .when_some(sky, |d, (_, sky, day)| {
                            d.child(ui::picture(sky.icon(day), 14.0))
                        })
                        .child(f.dim(
                            sky.map_or("--°".into(), |s| format!("{:.0}°", s.0)),
                            12.0,
                            600.0,
                        )),
                ),
        )
        .into_any_element()
}
