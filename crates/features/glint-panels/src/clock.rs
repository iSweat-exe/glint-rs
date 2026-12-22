// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Clock panel (ClockPanel.tsx): the time in detail, and world clocks.

use gpui::{
    BoxShadow, Context, Div, InteractiveElement, IntoElement, MouseButton, ParentElement, Render,
    SharedString, StatefulInteractiveElement, Styled, Task, Window, div, point,
    prelude::FluentBuilder as _, px,
};

use crate::kit;
use glint_host::Ctx;
use glint_i18n::{fmt, percent, t};
use glint_online::weather;
use glint_platform::time;
use glint_ui::{self as ui, Theme, Type, line, tracked};

/// The cities offered, in the order of their names in glint-i18n:
/// the IANA zone, Windows' name of it.
const ZONES: [(&str, &str); 20] = [
    ("Pacific/Honolulu", "Hawaiian Standard Time"),
    ("America/Los_Angeles", "Pacific Standard Time"),
    ("America/Denver", "Mountain Standard Time"),
    ("America/Chicago", "Central Standard Time"),
    ("America/New_York", "Eastern Standard Time"),
    ("America/Sao_Paulo", "E. South America Standard Time"),
    ("Europe/London", "GMT Standard Time"),
    ("Europe/Paris", "Romance Standard Time"),
    ("Europe/Berlin", "W. Europe Standard Time"),
    ("Europe/Moscow", "Russian Standard Time"),
    ("Africa/Cairo", "Egypt Standard Time"),
    ("Asia/Dubai", "Arabian Standard Time"),
    ("Asia/Kolkata", "India Standard Time"),
    ("Asia/Bangkok", "SE Asia Standard Time"),
    ("Asia/Singapore", "Singapore Standard Time"),
    ("Asia/Shanghai", "China Standard Time"),
    ("Asia/Seoul", "Korea Standard Time"),
    ("Asia/Tokyo", "Tokyo Standard Time"),
    ("Australia/Sydney", "AUS Eastern Standard Time"),
    ("Pacific/Auckland", "New Zealand Standard Time"),
];

/// The most clocks the panel shows.
const MAX_CLOCKS: usize = 8;

pub struct Panel {
    ctx: Ctx,
    /// The menu of cities is open.
    adding: bool,
    _tick: Task<()>,
}

impl Panel {
    pub fn new(ctx: Ctx, cx: &mut Context<Self>) -> Self {
        let tick = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(time::until_next_second())
                    .await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        });
        Self {
            ctx,
            adding: false,
            _tick: tick,
        }
    }
}

fn leap(y: u32) -> bool {
    y.is_multiple_of(4) && !y.is_multiple_of(100) || y.is_multiple_of(400)
}

fn days_in_year(y: u32) -> u32 {
    if leap(y) { 366 } else { 365 }
}

fn day_of_year(y: u32, month: u32, day: u32) -> u32 {
    const BEFORE: [u32; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    BEFORE[month as usize - 1] + day + u32::from(leap(y) && month > 2)
}

/// ISO 8601 week number (`weekday`: 0 = Monday).
fn iso_week(y: u32, doy: u32, weekday: u32) -> u32 {
    let weeks = |y: u32| {
        // The weekday of December 31, and of the one before (0 = Sunday).
        let p = |y: u32| (y + y / 4 - y / 100 + y / 400) % 7;
        if p(y) == 4 || p(y - 1) == 3 { 53 } else { 52 }
    };
    match (doy + 9 - weekday) / 7 {
        0 => weeks(y - 1),
        w if w > weeks(y) => 1,
        w => w,
    }
}

fn offset_text(mins: i32) -> String {
    let c = &t().clock;
    let sign = if mins > 0 { "+" } else { "−" };
    let (h, m) = (mins.abs() / 60, mins.abs() % 60);
    match (mins, m) {
        (0, _) => c.same_time.into(),
        (_, 0) => fmt(c.offset, &[&sign, &h]),
        _ => fmt(c.offset_minutes, &[&sign, &h, &m]),
    }
}

fn capitalized(s: &str) -> String {
    let mut chars = s.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

fn progress(label: String, frac: f32, th: &Theme) -> Div {
    let text = |s: String| line(s, 12.0, 600.0, th.dim);
    let id = SharedString::from(label.clone());
    div()
        .mt(px(6.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .child(text(label).w(px(44.0)).flex_none())
        .child(kit::bar(id, frac, 6.0, th.accent, th).flex_1())
        .child(
            div()
                .w(px(36.0))
                .flex_none()
                .flex()
                .justify_end()
                .child(text(percent((frac * 100.0).floor()))),
        )
}

impl Panel {
    fn main(&self, th: &Theme, window: &Window) -> Div {
        let (y, mo, d, wd, ..) = time::local_now();
        let (h, mi, s) = time::local_hms();
        let (c, k) = (&t().common, &t().clock);
        let year = y as u32;
        let doy = day_of_year(year, mo as u32, d as u32);
        let days = days_in_year(year);
        let day = (h as f32 * 3600.0 + mi as f32 * 60.0 + s as f32) / 86_400.0;
        let of_year = (doy as f32 - 1.0 + day) / days as f32;
        // Once a place is chosen for the weather.
        let sky = weather::forecast();
        let sun = |f: fn(&weather::Forecast) -> &String| {
            sky.as_ref().map_or_else(|| "—".into(), |w| f(w).clone())
        };
        let zone = time::local_zone();
        let city = ZONES.iter().position(|z| z.1 == zone).map_or_else(
            || zone.trim_end_matches(" Standard Time").to_string(),
            |i| k.cities[i].to_string(),
        );
        let big = Type::new(62.0, 700.0, -0.04).leading(1.0);
        let small = Type::new(30.0, 600.0, -0.02).leading(1.0);
        let date = (c.long_date)(
            &capitalized(c.weekdays_long[wd as usize]),
            d,
            c.months[mo as usize - 1],
            y,
        );
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(line(city, 12.0, 700.0, th.dim))
            .child(
                div()
                    .flex()
                    .child(tracked(&format!("{h:02}:{mi:02}"), big, th.fg, window))
                    .child(
                        div()
                            .pt(px(big.baseline() - small.baseline()))
                            .child(tracked(&format!(":{s:02}"), small, th.dim, window)),
                    ),
            )
            .child(line(date, 15.0, 600.0, th.dim))
            .child(
                div()
                    .mt(px(12.0))
                    .mb(px(4.0))
                    .flex()
                    .gap(px(8.0))
                    .child(kit::fact(
                        k.week,
                        iso_week(year, doy, wd as u32).to_string(),
                        None,
                        th,
                    ))
                    .child(kit::fact(
                        k.day_of_year,
                        doy.to_string(),
                        Some(format!(" / {days}")),
                        th,
                    ))
                    .child(kit::fact(k.sunrise, sun(|w| &w.sunrise), None, th))
                    .child(kit::fact(k.sunset, sun(|w| &w.sunset), None, th)),
            )
            .child(progress(k.day.into(), day, th))
            .child(progress(y.to_string(), of_year, th))
    }

    /// A city's row; it can be removed while the pointer is over it.
    fn city(&self, i: usize, zone: &str, th: &Theme, window: &Window) -> Option<Div> {
        let z = ZONES.iter().position(|z| z.0 == zone)?;
        let (c, k) = (&t().common, &t().clock);
        let off = time::zone_offset(ZONES[z].1)? - time::local_offset();
        let (h, mi, _) = time::local_hms();
        let there = h as i32 * 60 + mi as i32 + off;
        let mins = there.rem_euclid(24 * 60);
        let day = match there.div_euclid(24 * 60) {
            0 => c.today,
            1.. => c.tomorrow,
            _ => c.yesterday,
        };
        let sun = (7..19).contains(&(mins / 60));
        let group = format!("clock-city-{i}");
        let settings = self.ctx.settings.clone();
        let key = zone.to_string();
        let (hover, fg) = (th.hover, th.fg);
        Some(
            div()
                .group(group.clone())
                .flex_none()
                .flex()
                .items_center()
                .gap(px(10.0))
                .py(px(9.0))
                .pl(px(11.0))
                .pr(px(8.0))
                .rounded(px(12.0))
                .bg(th.card)
                .child(
                    div()
                        .size(px(10.0))
                        .flex_none()
                        .rounded_full()
                        .bg(if sun { th.yellow } else { th.indigo })
                        .when(sun, |d| {
                            d.shadow(vec![BoxShadow {
                                color: th.yellow.opacity(0.6),
                                offset: point(px(0.0), px(0.0)),
                                blur_radius: px(8.0),
                                spread_radius: px(0.0),
                                inset: false,
                            }])
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(line(k.cities[z], 13.0, 700.0, th.fg).truncate())
                        .child(
                            line(format!("{day}, {}", offset_text(off)), 11.0, 400.0, th.dim)
                                .truncate(),
                        ),
                )
                .child(tracked(
                    &format!("{:02}:{:02}", mins / 60, mins % 60),
                    Type::new(22.0, 600.0, -0.02),
                    th.fg,
                    window,
                ))
                .child(
                    div()
                        .id(("clock-remove", i))
                        .size(px(22.0))
                        .flex_none()
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .opacity(0.0)
                        .group_hover(group, |s| s.opacity(1.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover).text_color(fg))
                        .child(ui::glyph("xmark-circle", 16.0, th.faint))
                        .on_click(move |_, _, cx| {
                            settings.update(cx, |s, cx| {
                                s.set(cx, |v| v.world_clocks.retain(|z| *z != key))
                            })
                        }),
                ),
        )
    }

    /// The cities not shown yet (macOS pull-down menu: 24 px rows).
    fn menu(
        &self,
        shown: &[String],
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let accent = th.accent;
        let rows = ZONES
            .iter()
            .enumerate()
            .filter(|(_, z)| !shown.iter().any(|s| s == z.0))
            .map(|(i, z)| {
                div()
                    .id(("clock-add", i))
                    .flex_none()
                    .h(px(24.0))
                    .pl(px(22.0))
                    .pr(px(14.0))
                    .rounded(px(7.0))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(accent).text_color(gpui::white()))
                    .text_size(px(13.0))
                    .child(t().clock.cities[i])
                    .on_click(cx.listener(move |p, _, _, cx| {
                        p.adding = false;
                        p.ctx.settings.clone().update(cx, |s, cx| {
                            s.set(cx, |v| v.world_clocks.push(z.0.to_string()))
                        });
                        cx.notify();
                    }))
            })
            .collect::<Vec<_>>();
        div()
            .id("clock-menu")
            .absolute()
            .top(px(48.0))
            .right(px(22.0))
            .w(px(180.0))
            .max_h(px(221.0))
            .p(px(5.0))
            .rounded(px(12.0))
            .bg(th.popover)
            .border_1()
            .border_color(th.stroke)
            .overflow_y_scroll()
            .occlude()
            .flex()
            .flex_col()
            .children(rows)
            .on_mouse_down_out(cx.listener(|p, _, _, cx| {
                p.adding = false;
                cx.notify();
            }))
    }
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = &self.ctx.theme(cx);
        let k = &t().clock;
        let zones = self.ctx.settings.read(cx).v.world_clocks.clone();
        let hover = th.hover;
        let rows: Vec<Div> = zones
            .iter()
            .enumerate()
            .filter_map(|(i, z)| self.city(i, z, th, window))
            .collect();
        let menu = self.adding.then(|| self.menu(&zones, th, cx));
        kit::panel(th)
            .relative()
            .px(px(22.0))
            .py(px(20.0))
            .flex()
            .gap(px(24.0))
            .child(self.main(th, window))
            .child(
                div()
                    .w(px(280.0))
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .flex_none()
                            .h(px(24.0))
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(line(k.world_clocks, 12.0, 700.0, th.dim))
                            .when(zones.len() < MAX_CLOCKS, |d| {
                                d.child(
                                    div()
                                        .id("clock-add-city")
                                        .h(px(24.0))
                                        .px(px(8.0))
                                        .rounded_full()
                                        .flex()
                                        .items_center()
                                        .gap(px(5.0))
                                        .cursor_pointer()
                                        .when(self.adding, |d| d.bg(hover))
                                        .hover(move |s| s.bg(hover))
                                        .child(line(k.add_city, 11.0, 600.0, th.accent))
                                        .child(ui::glyph("pull-down", 9.0, th.accent))
                                        // The menu closes on any press outside it, this one too.
                                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                            cx.stop_propagation()
                                        })
                                        .on_click(cx.listener(|p, _, _, cx| {
                                            p.adding = !p.adding;
                                            cx.notify();
                                        })),
                                )
                            }),
                    )
                    .child(if rows.is_empty() {
                        line(k.empty, 12.0, 500.0, th.dim).into_any_element()
                    } else {
                        div()
                            .id("clock-cities")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .children(rows)
                            .into_any_element()
                    }),
            )
            .children(menu)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weeks_are_iso() {
        // (year, month, day, weekday, week)
        for (y, m, d, wd, w) in [
            (2026, 11, 24, 1, 48),
            (2021, 1, 3, 6, 53),
            (2024, 12, 30, 0, 1),
            (2026, 1, 1, 3, 1),
        ] {
            assert_eq!(iso_week(y, day_of_year(y, m, d), wd), w);
        }
    }

    #[test]
    fn days_are_counted() {
        assert_eq!(day_of_year(2026, 11, 24), 328);
        assert_eq!(day_of_year(2024, 12, 31), 366);
    }
}
