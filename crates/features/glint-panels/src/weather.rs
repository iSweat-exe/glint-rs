// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Weather panel (WeatherPanel.tsx): now, the next hours, the next days; the
//! place, chosen by its name or by Windows' location.

use std::time::Duration;

use gpui::{
    AppContext as _, Context, Div, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Subscription, Task, Window, div, px,
};

use crate::{frame, kit};
use glint_host::{Ctx, PanelKind};
use glint_i18n::{fmt, system_is_french, t};
use glint_online::weather::{self, City, Forecast};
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
            _typed: typed,
        }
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
            Language::Fr => "fr",
            Language::System if system_is_french() => "fr",
            _ => "en",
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

    fn picker(&self, th: &Theme, cx: &mut Context<Self>) -> Div {
        let x = &t().x;
        let this = cx.entity().downgrade();
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(ui::empty(x.weather_title, x.weather_why, th))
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
            .child(div().flex().justify_center().child(ui::button(
                "weather-mine",
                x.weather_mine,
                Btn::Secondary,
                th,
                move |_, cx| {
                    this.update(cx, |p, cx| p.locate(cx)).ok();
                },
            )))
    }
}

fn body(f: &Forecast, th: &Theme) -> Vec<gpui::AnyElement> {
    let p = &t().p;
    let c = &t().common;
    let (_, _, _, wd, _, _) = local_now();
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
                    .child(ui::text(
                        fmt(p.feels_like, &[&format!("{:.0}°", f.feels_like)]),
                        11.5,
                        th.dim,
                    ))
                    .child(ui::text(
                        format!("{} {} %", p.humidity, f.humidity),
                        11.5,
                        th.dim,
                    ))
                    .child(ui::text(
                        format!("{} {:.0} km/h", p.wind, f.wind_kmh),
                        11.5,
                        th.dim,
                    )),
            )
            .into_any_element(),
        ui::text(p.hourly, 12.0, th.dim).into_any_element(),
        div()
            .flex()
            .gap(px(6.0))
            .children(f.hourly.iter().skip(1).take(6).map(|h| {
                div()
                    .flex_1()
                    .py(px(8.0))
                    .rounded(px(10.0))
                    .bg(th.fill)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.0))
                    .child(ui::text(format!("{}h", h.hour), 11.0, th.dim))
                    .child(ui::picture(h.sky.icon(h.day), 18.0))
                    .child(ui::text(format!("{:.0}°", h.temp), 12.0, th.fg))
            }))
            .into_any_element(),
        ui::text(p.next_days, 12.0, th.dim).into_any_element(),
        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .children(f.daily.iter().take(5).enumerate().map(|(i, d)| {
                let (lo, hi) = (d.low, d.high);
                let name = if i == 0 {
                    c.today.to_string()
                } else {
                    c.weekdays[(wd as usize + i) % 7].to_string()
                };
                div()
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(ui::text(name, 12.5, th.fg).w(px(84.0)))
                    .child(ui::picture(d.sky.icon(true), 16.0))
                    .child(ui::text(format!("{lo:.0}°"), 12.0, th.dim).w(px(30.0)))
                    .child(
                        div()
                            .flex_1()
                            .child(ui::progress((hi - lo) / 15.0, th.accent, th)),
                    )
                    .child(ui::text(format!("{hi:.0}°"), 12.0, th.fg).w(px(30.0)))
            }))
            .into_any_element(),
    ]
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = &self.ctx.theme(cx);
        let x = &t().x;
        let f = frame(PanelKind::Weather, th)
            .id("weather")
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
