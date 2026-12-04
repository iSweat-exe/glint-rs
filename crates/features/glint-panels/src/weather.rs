// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Weather panel (WeatherPanel.tsx): now, the next hours, the next days; the
//! place, chosen by its name or by Windows' location.

use std::time::Duration;

use gpui::{
    AppContext as _, Context, Div, Entity, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Render, StatefulInteractiveElement, Styled, Subscription, Task, Window, div,
    prelude::FluentBuilder as _, px, relative,
};

use crate::{frame, kit};
use glint_host::{Ctx, PanelKind};
use glint_i18n::{fmt, pick, t};
use glint_online::weather::{self, City, Forecast, Sky};
use glint_platform::time::local_now;
use glint_settings::{Language, Place};
use glint_ui::{self as ui, Btn, Changed, Field, Theme};

pub struct Panel {
    ctx: Ctx,
    field: Entity<Field>,
    /// Choosing a place.
    choosing: bool,
    found: Vec<City>,
    note: Option<&'static str>,
    search: Option<Task<()>>,
    /// Inside the first-launch tour: only the choice of the place.
    embedded: bool,
    _typed: Subscription,
}

impl Panel {
    pub fn new(ctx: Ctx, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| Field::new(t().x.weather_search, cx));
        let typed = cx.subscribe(&field, |p, _, _: &Changed, cx| p.look_up(cx));
        Self {
            choosing: !weather::configured(),
            ctx,
            field,
            found: Vec::new(),
            note: None,
            search: None,
            embedded: false,
            _typed: typed,
        }
    }

    /// Only the choice of a place, for the welcome tour.
    pub(crate) fn embedded(ctx: Ctx, cx: &mut Context<Self>) -> Self {
        let mut p = Self::new(ctx, cx);
        p.embedded = true;
        p
    }

    /// Searches what was typed, once typing paused.
    fn look_up(&mut self, cx: &mut Context<Self>) {
        let query = self.field.read(cx).text().trim().to_string();
        self.note = None;
        if query.chars().count() < 2 {
            self.found.clear();
            self.search = None;
            return;
        }
        let language = match self.ctx.settings.read(cx).v.language {
            Language::System => glint_i18n::system().code(),
            chosen => chosen.code(),
        };
        self.search = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(250))
                .await;
            let found = cx
                .background_executor()
                .spawn(async move { weather::search(&query, language) })
                .await;
            this.update(cx, |p, cx| {
                match found {
                    Ok(list) => {
                        p.note = list.is_empty().then_some(t().x.weather_no_city);
                        p.found = list;
                    }
                    Err(e) => {
                        log::warn!("weather search: {e}");
                        p.note = Some(t().x.failed);
                    }
                }
                cx.notify();
            })
            .ok();
        }));
    }

    fn choose(&mut self, place: Place, cx: &mut Context<Self>) {
        self.choosing = false;
        self.found.clear();
        self.note = None;
        self.field.update(cx, |f, cx| f.set_text("", cx));
        self.ctx
            .settings
            .update(cx, |s, cx| s.set(cx, |v| v.weather_place = Some(place)));
        cx.notify();
    }

    fn locate(&mut self, cx: &mut Context<Self>) {
        self.note = Some(t().x.weather_locating);
        self.search = Some(cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async { weather::locate() })
                .await;
            this.update(cx, |p, cx| match found {
                Ok((lat, lon)) => p.choose(
                    Place {
                        name: t().x.weather_here.into(),
                        lat,
                        lon,
                    },
                    cx,
                ),
                Err(e) => {
                    log::warn!("location: {e}");
                    p.note = Some(t().x.weather_off);
                    cx.notify();
                }
            })
            .ok();
        }));
        cx.notify();
    }

    /// Enter picks the first city found, Escape gives the choice up.
    fn key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        if !self.choosing && weather::configured() {
            return;
        }
        match e.keystroke.key.as_str() {
            "enter" => {
                if let Some(c) = self.found.first() {
                    let place = Place {
                        name: c.place.name.clone(),
                        lat: c.place.lat,
                        lon: c.place.lon,
                    };
                    self.choose(place, cx);
                    cx.stop_propagation();
                }
            }
            "escape" if self.choosing && weather::configured() && !self.embedded => {
                self.choosing = false;
                cx.stop_propagation();
                cx.notify();
            }
            _ => {}
        }
    }

    fn picker(&self, th: &Theme, cx: &mut Context<Self>) -> Div {
        let x = &t().x;
        let this = cx.entity().downgrade();
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .when(!self.embedded, |d| {
                d.child(ui::empty(x.weather_title, x.weather_why, th))
            })
            .child(Field::boxed(&self.field, th, cx))
            .children(self.found.iter().enumerate().map(|(i, c)| {
                let place = Place {
                    name: c.place.name.clone(),
                    lat: c.place.lat,
                    lon: c.place.lon,
                };
                ui::list_row(("city", i), th)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(ui::text(c.place.name.clone(), 13.0, th.fg).truncate())
                            .child(ui::text(c.region.clone(), 11.0, th.dim).truncate()),
                    )
                    .on_click(cx.listener(move |p, _, _, cx| p.choose(place.clone(), cx)))
            }))
            .children(self.note.map(|n| ui::hint(n, th)))
            .child(
                div()
                    .flex()
                    .justify_center()
                    .gap(px(12.0))
                    .items_center()
                    .child(ui::button(
                        "weather-mine",
                        x.weather_mine,
                        Btn::Secondary,
                        th,
                        move |_, cx| {
                            this.update(cx, |p, cx| p.locate(cx)).ok();
                        },
                    ))
                    .when(weather::configured() && !self.embedded, |d| {
                        let this = cx.entity().downgrade();
                        d.child(kit::link(
                            "weather-cancel",
                            t().common.cancel,
                            th.accent,
                            th,
                            move |_, cx| {
                                this.update(cx, |p, cx| {
                                    p.choosing = false;
                                    cx.notify();
                                })
                                .ok();
                            },
                        ))
                    }),
            )
    }
}

/// What the sky looks like, in words (conditionLabel).
fn condition(sky: Sky, day: bool) -> &'static str {
    match (sky, day) {
        (Sky::Clear, true) => pick("Sunny", "Ensoleillé"),
        (Sky::Clear, false) => pick("Clear", "Dégagé"),
        (Sky::MostlyClear, true) => pick("Mostly Sunny", "Plutôt ensoleillé"),
        (Sky::MostlyClear, false) => pick("Mostly Clear", "Plutôt dégagé"),
        (Sky::PartlyCloudy, _) => pick("Partly Cloudy", "Partiellement nuageux"),
        (Sky::Cloudy, _) => pick("Cloudy", "Nuageux"),
        (Sky::Fog, _) => pick("Foggy", "Brouillard"),
        (Sky::Drizzle, _) => pick("Drizzle", "Bruine"),
        (Sky::Rain, _) => pick("Rain", "Pluie"),
        (Sky::HeavyRain, _) => pick("Heavy Rain", "Forte pluie"),
        (Sky::Snow, _) => pick("Snow", "Neige"),
        (Sky::Storm, _) => pick("Thunderstorms", "Orages"),
    }
}

fn uv_label(uv: f32) -> &'static str {
    match uv {
        v if v < 3.0 => pick("Low", "Faible"),
        v if v < 6.0 => pick("Moderate", "Modéré"),
        v if v < 8.0 => pick("High", "Élevé"),
        v if v < 11.0 => pick("Very high", "Très élevé"),
        _ => pick("Extreme", "Extrême"),
    }
}

/// "07:59" as minutes since midnight.
fn minutes(hhmm: &str) -> Option<f32> {
    let (h, m) = hhmm.split_once(':')?;
    Some(h.parse::<f32>().ok()? * 60.0 + m.parse::<f32>().ok()?)
}

/// A rail with a coloured stretch, from `from` to `to` (0..1).
fn rail(from: f32, to: f32, color: gpui::Hsla, th: &Theme) -> Div {
    div()
        .relative()
        .h(px(6.0))
        .flex_1()
        .rounded_full()
        .bg(th.strong)
        .child(
            div()
                .absolute()
                .top_0()
                .h_full()
                .left(relative(from.clamp(0.0, 1.0)))
                .w(relative((to - from).clamp(0.0, 1.0)))
                .rounded_full()
                .bg(color),
        )
}

/// The chance of rain, when it is worth saying.
fn chance(rain: u32, th: &Theme) -> Div {
    div().w(px(30.0)).flex().justify_center().child(ui::text(
        if rain >= 20 {
            fmt(t().common.percent, &[&rain])
        } else {
            String::new()
        },
        10.0,
        th.accent,
    ))
}

fn fact(label: &'static str, value: String, th: &Theme) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .py(px(8.0))
        .rounded(px(10.0))
        .bg(th.fill)
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.0))
        .child(ui::text(label, 10.0, th.dim).truncate())
        .child(ui::text(value, 12.5, th.fg))
}

fn body(f: &Forecast, th: &Theme) -> Vec<gpui::AnyElement> {
    let p = &t().p;
    let c = &t().common;
    let (_, _, _, wd, _, _) = local_now();
    let now = f.now as f32;
    let up = minutes(&f.sunrise).unwrap_or(0.0);
    let down = minutes(&f.sunset).unwrap_or(0.0);
    let sun = ((now - up) / (down - up).max(1.0)).clamp(0.0, 1.0);
    let days: Vec<_> = f.daily.iter().take(10).collect();
    let lo = days.iter().map(|d| d.low).fold(f32::MAX, f32::min);
    let hi = days.iter().map(|d| d.high).fold(f32::MIN, f32::max);
    let span = (hi - lo).max(1.0);
    vec![
        div()
            .flex()
            .items_center()
            .gap(px(14.0))
            .child(ui::picture(f.sky.icon(f.day), 44.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(ui::text(f.city.clone(), 13.0, th.dim).truncate())
                    .child(ui::strong(format!("{:.0}°", f.temp), 38.0, th.fg)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_end()
                    .gap(px(2.0))
                    .child(ui::text(condition(f.sky, f.day), 12.5, th.fg))
                    .child(ui::text(
                        fmt(
                            pick("H:{} L:{}", "Max. {} Min. {}"),
                            &[&format!("{:.0}°", f.high), &format!("{:.0}°", f.low)],
                        ),
                        11.5,
                        th.dim,
                    )),
            )
            .into_any_element(),
        div()
            .flex()
            .gap(px(6.0))
            .child(fact(
                pick("Feels like", "Ressenti"),
                format!("{:.0}°", f.feels_like),
                th,
            ))
            .child(fact(p.humidity, fmt(c.percent, &[&f.humidity]), th))
            .child(fact(p.wind, format!("{:.0} km/h", f.wind_kmh), th))
            .child(fact(
                pick("UV index", "Indice UV"),
                format!("{:.0} · {}", f.uv, uv_label(f.uv)),
                th,
            ))
            .into_any_element(),
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(ui::text(format!("↑ {}", f.sunrise), 11.0, th.dim))
            .child(rail(0.0, sun, th.accent, th))
            .child(ui::text(format!("↓ {}", f.sunset), 11.0, th.dim))
            .into_any_element(),
        ui::text(pick("Next 24 hours", "Prochaines 24 heures"), 12.0, th.dim).into_any_element(),
        div()
            .id("weather-hours")
            .flex()
            .gap(px(4.0))
            .overflow_x_scroll()
            .children(f.hourly.iter().take(24).enumerate().map(|(i, h)| {
                div()
                    .flex_none()
                    .w(px(44.0))
                    .py(px(8.0))
                    .rounded(px(10.0))
                    .bg(th.fill)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(3.0))
                    .child(ui::text(
                        if i == 0 {
                            pick("Now", "Maint.").to_string()
                        } else {
                            format!("{:02}", h.hour)
                        },
                        11.0,
                        th.dim,
                    ))
                    .child(ui::picture(h.sky.icon(h.day), 20.0))
                    .child(div().h(px(12.0)).child(chance(h.rain, th).w(px(44.0))))
                    .child(ui::text(format!("{:.0}°", h.temp), 12.0, th.fg))
            }))
            .into_any_element(),
        ui::text(
            fmt(
                pick("{}-day forecast", "Prévisions à {} jours"),
                &[&days.len()],
            ),
            12.0,
            th.dim,
        )
        .into_any_element(),
        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .children(days.iter().enumerate().map(|(i, d)| {
                let name = if i == 0 {
                    c.today.to_string()
                } else {
                    c.weekdays[(wd as usize + i) % 7].to_string()
                };
                div()
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(ui::text(name, 12.5, th.fg).w(px(52.0)))
                    .child(ui::picture(d.sky.icon(true), 18.0))
                    .child(chance(d.rain, th))
                    .child(ui::text(format!("{:.0}°", d.low), 12.0, th.dim).w(px(30.0)))
                    .child(rail(
                        (d.low - lo) / span,
                        (d.high - lo) / span,
                        th.accent,
                        th,
                    ))
                    .child(ui::text(format!("{:.0}°", d.high), 12.0, th.fg).w(px(30.0)))
            }))
            .into_any_element(),
    ]
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = &self.ctx.theme(cx);
        let x = &t().x;
        if self.embedded {
            return match (self.choosing, weather::place()) {
                (false, Some(place)) => {
                    let this = cx.entity().downgrade();
                    div()
                        .id("weather-embedded")
                        .on_key_down(cx.listener(|p, e, _, cx| p.key(e, cx)))
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(ui::glyph("check", 13.0, th.accent))
                        .child(ui::text(place.name, 13.0, th.fg))
                        .child(kit::link(
                            "weather-change",
                            x.weather_change,
                            th.accent,
                            th,
                            move |_, cx| {
                                this.update(cx, |p, cx| {
                                    p.choosing = true;
                                    cx.notify();
                                })
                                .ok();
                            },
                        ))
                }
                _ => div()
                    .id("weather-embedded")
                    .on_key_down(cx.listener(|p, e, _, cx| p.key(e, cx)))
                    .child(self.picker(th, cx)),
            };
        }
        let f = frame(PanelKind::Weather, th)
            .id("weather")
            .on_key_down(cx.listener(|p, e, _, cx| p.key(e, cx)))
            .overflow_y_scroll();
        if self.choosing {
            return f.child(self.picker(th, cx));
        }
        let change = {
            let this = cx.entity().downgrade();
            kit::link(
                "weather-change",
                x.weather_change,
                th.accent,
                th,
                move |window, cx| {
                    this.update(cx, |p, cx| {
                        p.choosing = true;
                        let field = p.field.clone();
                        field.update(cx, |f, cx| f.focus(window, cx));
                        cx.notify();
                    })
                    .ok();
                },
            )
        };
        let state = if weather::error().is_some() {
            x.failed
        } else {
            x.loading
        };
        match weather::forecast() {
            Some(w) => f.children(body(&w, th)),
            None => f.child(ui::hint(state, th)),
        }
        .child(div().flex().justify_center().child(change))
    }
}
