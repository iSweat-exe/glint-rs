// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The weather widgets, on their sky.

use std::sync::Arc;

use glint_i18n::t;
use glint_online::weather::{self, Day, Forecast, Hour, Sky};
use glint_platform::time::local_now;
use glint_ui::{self as ui, zpx};
use gpui::{
    AnyElement, Background, Canvas, Div, Hsla, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder as _,
};

use crate::face::{Face, num, tr};
use crate::kit::{self, hex, white};
use crate::model::Size;

/// The sky's gradient, by day and by night (WeatherCard.tsx).
fn gradient(sky: Sky, day: bool) -> Background {
    let (dt, db, nt, nb) = match sky {
        Sky::Clear => (0x2a74d6, 0x5aa7f2, 0x0a1430, 0x1d2b52),
        Sky::MostlyClear => (0x3479d2, 0x6aa9ea, 0x101a38, 0x25335a),
        Sky::PartlyCloudy => (0x4677b5, 0x7fa3cf, 0x151d36, 0x2c3858),
        Sky::Cloudy => (0x5b6c83, 0x8494a8, 0x1f2632, 0x38414f),
        Sky::Fog => (0x76818f, 0xa1aab5, 0x262c35, 0x434b56),
        Sky::Drizzle => (0x4f6178, 0x7a8a9e, 0x1a212b, 0x323c49),
        Sky::Rain => (0x44546a, 0x6c7c90, 0x161c25, 0x2c3542),
        Sky::HeavyRain => (0x38465a, 0x5d6c80, 0x12171f, 0x262e3a),
        Sky::Snow => (0x7489a5, 0xa7b6c9, 0x283044, 0x46506a),
        Sky::Storm => (0x2e3645, 0x525b6d, 0x0f131a, 0x272d39),
    };
    if day {
        kit::down(hex(dt), hex(db))
    } else {
        kit::down(hex(nt), hex(nb))
    }
}

fn card(sky: Sky, day: bool) -> Div {
    kit::rounded_card(gradient(sky, day))
        .border(zpx(0.5))
        .border_color(white(0.14))
        // The light from above, on the left.
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .rounded(zpx(crate::metrics::ITEM_R))
                .bg(gpui::linear_gradient(
                    160.0,
                    gpui::linear_color_stop(white(0.14), 0.0),
                    gpui::linear_color_stop(white(0.0), 0.6),
                )),
        )
}

pub fn label(sky: Sky, day: bool) -> &'static str {
    match sky {
        Sky::Clear if day => tr("Sunny", "Ensoleillé"),
        Sky::Clear => tr("Clear", "Dégagé"),
        Sky::MostlyClear if day => tr("Mostly Sunny", "Plutôt ensoleillé"),
        Sky::MostlyClear => tr("Mostly Clear", "Plutôt dégagé"),
        Sky::PartlyCloudy => tr("Partly Cloudy", "Partiellement nuageux"),
        Sky::Cloudy => tr("Cloudy", "Nuageux"),
        Sky::Fog => tr("Foggy", "Brouillard"),
        Sky::Drizzle => tr("Drizzle", "Bruine"),
        Sky::Rain => tr("Rain", "Pluie"),
        Sky::HeavyRain => tr("Heavy Rain", "Forte pluie"),
        Sky::Snow => tr("Snow", "Neige"),
        Sky::Storm => tr("Thunderstorms", "Orages"),
    }
}

fn deg(v: f32) -> String {
    // Not "-0".
    format!("{:.0}°", v.round() + 0.0)
}

/// Max and min of the day, as the widgets say them.
fn high_low(f: &Forecast) -> String {
    format!("H:{} L:{}", deg(f.high), deg(f.low))
}

/// The weather shown by the gallery (data/weather.ts `SAMPLE_WEATHER`).
fn example() -> Forecast {
    use Sky::*;
    let hours = [
        (23.0, MostlyClear, 0),
        (23.0, PartlyCloudy, 0),
        (21.0, PartlyCloudy, 10),
        (19.0, Clear, 0),
        (17.0, Clear, 0),
        (16.0, MostlyClear, 0),
        (15.0, Cloudy, 20),
        (15.0, Rain, 60),
    ];
    let days = [
        (25.0, 14.0, MostlyClear),
        (22.0, 13.0, PartlyCloudy),
        (18.0, 12.0, Rain),
        (16.0, 11.0, HeavyRain),
        (17.0, 10.0, Cloudy),
        (20.0, 9.0, Clear),
        (19.0, 12.0, Storm),
    ];
    Forecast {
        city: "Paris".into(),
        temp: 23.0,
        feels_like: 24.0,
        sky: MostlyClear,
        day: true,
        humidity: 48,
        wind_kmh: 11.0,
        uv: 5.0,
        high: 25.0,
        low: 14.0,
        now: 16 * 60 + 12,
        sunrise: "07:42".into(),
        sunset: "18:57".into(),
        hourly: (16..)
            .zip(hours)
            .map(|(hour, (temp, sky, rain))| Hour {
                hour,
                temp,
                sky,
                day: hour < 19,
                rain,
            })
            .collect(),
        daily: days
            .into_iter()
            .map(|(high, low, sky)| Day {
                low,
                high,
                sky,
                rain: 0,
            })
            .collect(),
    }
}

/// The weather, or what to show without it.
fn data(f: &Face) -> Result<Arc<Forecast>, AnyElement> {
    if f.sample {
        return Ok(Arc::new(example()));
    }
    if let Some(w) = weather::forecast() {
        return Ok(w);
    }
    let compact = f.small();
    let text = if !weather::configured() {
        if compact {
            tr("Set city", "Choisir une ville")
        } else {
            tr("Choose a city", "Choisissez une ville")
        }
    } else if weather::error().is_some() {
        tr("Offline", "Hors ligne")
    } else {
        "…"
    };
    Err(card(Sky::PartlyCloudy, true)
        .items_center()
        .justify_center()
        .px(zpx(8.0))
        .child(
            div()
                .text_center()
                .text_size(zpx(9.5))
                .line_height(gpui::relative(1.25))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(white(0.9))
                .child(text),
        )
        .into_any_element())
}

fn w(f: &Face, s: impl AsRef<str>, size: f32, weight: f32, em: f32, alpha: f32) -> Canvas<()> {
    f.t(s, size, weight, em, white(alpha))
}

fn rule() -> Hsla {
    white(0.2)
}

pub fn weather(f: &mut Face) -> AnyElement {
    let d = match data(f) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let large = f.size == Size::Large;
    card(d.sky, d.day)
        .justify_between()
        .pt(zpx(8.0))
        .pb(zpx(8.0))
        .pl(zpx(11.0))
        .pr(zpx(10.0))
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(zpx(3.0))
                        .max_w(zpx(if large { 120.0 } else { 80.0 }))
                        .child(f.cut(
                            d.city.clone(),
                            if large { 11.0 } else { 10.0 },
                            600.0,
                            gpui::white(),
                        ))
                        .child(ui::glyph("location", 7.0, gpui::white())),
                )
                .child(w(
                    f,
                    deg(d.temp),
                    if large { 30.0 } else { 27.0 },
                    500.0,
                    -0.04,
                    1.0,
                )),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_end()
                .justify_between()
                .child(ui::picture(
                    d.sky.icon(d.day),
                    if large { 22.0 } else { 19.0 },
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_end()
                        .gap(zpx(2.0))
                        .when(large, |e| {
                            e.child(w(f, label(d.sky, d.day), 9.0, 600.0, 0.0, 1.0))
                        })
                        .child(w(f, high_low(&d), 8.5, 600.0, 0.0, 0.85)),
                ),
        )
        .into_any_element()
}

pub fn weather_details(f: &mut Face) -> AnyElement {
    let d = match data(f) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let wide = f.xlarge();
    let stats = [
        (tr("Feels", "Ressenti"), deg(d.feels_like), ""),
        (
            tr("Humidity", "Humidité"),
            glint_i18n::percent(d.humidity),
            "",
        ),
        (
            tr("Wind", "Vent"),
            num(d.wind_kmh.round().into(), 0),
            "km/h",
        ),
        ("UV", format!("{:.0}", d.uv), ""),
    ];
    let stat = |(name, value, unit): &(&str, String, &str)| {
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(zpx(if wide { 4.0 } else { 2.0 }))
            .child(w(
                f,
                name.to_uppercase(),
                if wide { 8.0 } else { 7.5 },
                600.0,
                0.04,
                0.7,
            ))
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap(zpx(1.0))
                    .child(w(f, value, if wide { 15.0 } else { 12.0 }, 700.0, 0.0, 1.0))
                    .when(!unit.is_empty(), |e| {
                        e.child(div().pb(zpx(1.0)).child(w(f, unit, 7.5, 600.0, 0.0, 0.8)))
                    }),
            )
    };
    let stats_el = if wide {
        div().flex_1().flex().children(stats.iter().map(|s| {
            div()
                .flex_1()
                .min_w_0()
                .pl(zpx(10.0))
                .border_l(zpx(1.0))
                .border_color(white(0.18))
                .child(stat(s))
        }))
    } else {
        div()
            .flex_1()
            .flex()
            .flex_col()
            .gap(zpx(6.0))
            .children(stats.chunks(2).map(|row| {
                div()
                    .flex()
                    .gap(zpx(8.0))
                    .children(row.iter().map(|s| div().flex_1().child(stat(s))))
            }))
    };
    card(d.sky, d.day)
        .items_center()
        .gap(zpx(if wide { 14.0 } else { 10.0 }))
        .pl(zpx(if wide { 14.0 } else { 11.0 }))
        .pr(zpx(if wide { 14.0 } else { 10.0 }))
        .child(
            div()
                .flex_none()
                .when(wide, |e| e.w(zpx(86.0)))
                .flex()
                .flex_col()
                .items_start()
                .gap(zpx(4.0))
                .child(ui::picture(
                    d.sky.icon(d.day),
                    if wide { 24.0 } else { 20.0 },
                ))
                .child(w(f, deg(d.temp), 22.0, 600.0, -0.03, 1.0))
                .when(wide, |e| {
                    e.child(f.cut(label(d.sky, d.day), 8.5, 600.0, white(0.85)))
                }),
        )
        .child(stats_el)
        .into_any_element()
}

pub fn weather_hourly(f: &mut Face) -> AnyElement {
    let d = match data(f) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let n = if f.xlarge() { 7 } else { 4 };
    card(d.sky, d.day)
        .items_center()
        .justify_between()
        .px(zpx(if f.xlarge() { 16.0 } else { 12.0 }))
        .children(d.hourly.iter().take(n).enumerate().map(|(i, h)| {
            let time = if i == 0 {
                tr("Now", "Maint.").to_string()
            } else {
                format!("{:02}", h.hour)
            };
            let rain = (h.rain as f32 / 10.0).round() as u32 * 10;
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(zpx(3.0))
                .child(w(f, time, 8.5, 600.0, 0.0, 0.85))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(zpx(1.0))
                        .child(ui::picture(h.sky.icon(h.day), 18.0))
                        .child(f.t(
                            format!("{rain}%"),
                            6.5,
                            700.0,
                            0.0,
                            if h.rain >= 20 {
                                hex(0x9ee3ff)
                            } else {
                                gpui::transparent_black()
                            },
                        )),
                )
                .child(w(
                    f,
                    deg(if i == 0 { d.temp } else { h.temp }),
                    11.0,
                    700.0,
                    0.0,
                    1.0,
                ))
        }))
        .into_any_element()
}

pub fn weather_status(f: &mut Face) -> AnyElement {
    let d = match data(f) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let small = f.small();
    card(d.sky, d.day)
        .items_center()
        .when(small, |e| e.flex_col().justify_center().gap(zpx(3.0)))
        .when(!small, |e| e.gap(zpx(9.0)).px(zpx(12.0)))
        .child(ui::picture(
            d.sky.icon(d.day),
            if small { 26.0 } else { 30.0 },
        ))
        .child(if small {
            div().child(w(f, deg(d.temp), 15.0, 700.0, -0.02, 1.0))
        } else {
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(zpx(3.0))
                .child(w(f, deg(d.temp), 23.0, 600.0, -0.02, 1.0))
                .child(f.cut(label(d.sky, d.day), 9.0, 600.0, white(0.85)))
        })
        .into_any_element()
}

pub fn weather_today_forecast(f: &mut Face) -> AnyElement {
    let d = match data(f) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let wide = f.xlarge();
    let today = if f.sample { 3 } else { local_now().3 as usize };
    let days = d.daily.iter().enumerate().skip(1);
    card(d.sky, d.day)
        .items_center()
        .py(zpx(8.0))
        .pl(zpx(if wide { 13.0 } else { 10.0 }))
        .pr(zpx(if wide { 14.0 } else { 10.0 }))
        .gap(zpx(if wide { 14.0 } else { 10.0 }))
        .child(
            div()
                .flex_none()
                .h_full()
                .when(wide, |e| e.w(zpx(104.0)))
                .pr(zpx(if wide { 14.0 } else { 10.0 }))
                .border_r(zpx(1.0))
                .border_color(rule())
                .flex()
                .flex_col()
                .justify_center()
                .gap(zpx(3.0))
                .when(wide, |e| {
                    e.child(f.cut(d.city.clone(), 9.5, 600.0, gpui::white()))
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(zpx(5.0))
                        .child(w(
                            f,
                            deg(d.temp),
                            if wide { 26.0 } else { 22.0 },
                            600.0,
                            -0.03,
                            1.0,
                        ))
                        .child(ui::picture(
                            d.sky.icon(d.day),
                            if wide { 20.0 } else { 18.0 },
                        )),
                )
                .child(w(f, high_low(&d), 8.5, 600.0, 0.0, 0.85)),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_between()
                .children(days.take(if wide { 5 } else { 3 }).map(|(i, day)| {
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(zpx(4.0))
                        .child(w(
                            f,
                            t().common.weekdays[(today + i) % 7],
                            8.5,
                            600.0,
                            0.0,
                            0.8,
                        ))
                        .child(ui::picture(day.sky.icon(true), 17.0))
                        .child(
                            div()
                                .flex()
                                .gap(zpx(3.0))
                                .child(w(f, deg(day.high), 9.5, 700.0, 0.0, 1.0))
                                .child(w(f, deg(day.low), 9.5, 600.0, 0.0, 0.6)),
                        )
                })),
        )
        .into_any_element()
}

/// Minutes since midnight of "07:59".
fn minutes(s: &str) -> u32 {
    let mut p = s.split(':').map(|v| v.parse::<u32>().unwrap_or(0));
    p.next().unwrap_or(0) * 60 + p.next().unwrap_or(0)
}

pub fn sunrise_sunset(f: &mut Face) -> AnyElement {
    let d = match data(f) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let (rise, set) = (minutes(&d.sunrise), minutes(&d.sunset));
    let now = if f.sample {
        d.now
    } else {
        f.now(crate::face::Now::local()).minutes()
    };
    let length = set.saturating_sub(rise);
    let daylight = format!("{}h {:02}m", length / 60, length % 60);
    let up = (rise..=set).contains(&now);
    if f.size == Size::Medium {
        let row = |icon: &str, time: &str| {
            div()
                .flex()
                .items_center()
                .gap(zpx(6.0))
                .child(ui::picture(icon, 15.0))
                .child(w(f, time, 12.0, 700.0, -0.01, 1.0))
        };
        return card(Sky::Clear, up)
            .flex_col()
            .justify_center()
            .gap(zpx(3.0))
            .px(zpx(11.0))
            .child(row("sun-sunrise", &d.sunrise))
            .child(row("sun-sunset", &d.sunset))
            .child(div().mt(zpx(1.0)).child(w(
                f,
                format!("{daylight} {}", tr("of daylight", "de jour")),
                7.5,
                600.0,
                0.0,
                0.8,
            )))
            .into_any_element();
    }
    let time = (f32::from(now as u16) - rise as f32) / length.max(1) as f32;
    let time = time.clamp(0.0, 1.0);
    let side = |name: &str, at: &str, end: bool| {
        div()
            .flex_none()
            .flex()
            .flex_col()
            .when(end, |e| e.items_end())
            .gap(zpx(3.0))
            .child(w(f, name.to_uppercase(), 7.5, 600.0, 0.05, 0.75))
            .child(w(f, at, 13.0, 700.0, -0.01, 1.0))
    };
    // The French words are wider.
    let (w_, h) = (tr("120", "104").parse().unwrap_or(120.0), 30.0);
    card(Sky::Clear, up)
        .items_center()
        .justify_between()
        .px(zpx(10.0))
        .child(side(tr("Sunrise", "Lever"), &d.sunrise, false))
        .child(
            div()
                .mt(zpx(4.0))
                .flex()
                .flex_col()
                .items_center()
                .child(kit::draw(w_, h + 6.0, move |p| {
                    p.stroke(&[(0.0, h), (w_, h)], 1.0, white(0.35), false, false);
                    // From horizon to horizon, dashed 2 3.
                    let at = |t: f32| {
                        let x = 4.0 + (w_ - 8.0) * t;
                        let y = (1.0 - t).powi(2) * h + 2.0 * (1.0 - t) * t * -22.0 + t * t * h;
                        (x, y)
                    };
                    let n = 200;
                    let mut gone = 0.0;
                    let mut dash: Vec<(f32, f32)> = Vec::new();
                    let mut last = at(0.0);
                    for i in 0..=n {
                        let q = at(i as f32 / n as f32);
                        gone += ((q.0 - last.0).powi(2) + (q.1 - last.1).powi(2)).sqrt();
                        last = q;
                        if gone % 5.0 < 2.0 {
                            dash.push(q);
                        } else if dash.len() > 1 {
                            p.stroke(&dash, 1.4, white(0.45), false, false);
                            dash.clear();
                        }
                    }
                    let sun = at(time);
                    if up {
                        p.disc(sun, 7.0, hex(0xffd60a).opacity(0.25));
                        p.disc(sun, 4.0, hex(0xffd60a));
                    } else {
                        p.disc((sun.0, h), 4.0, white(0.6));
                    }
                }))
                .child(w(f, &daylight, 8.0, 600.0, 0.0, 0.8)),
        )
        .child(side(tr("Sunset", "Coucher"), &d.sunset, true))
        .into_any_element()
}
