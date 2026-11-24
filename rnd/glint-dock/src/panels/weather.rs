//! Weather panel (WeatherPanel.tsx): now, the next hours, the next days.

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use super::{Ctx, PanelKind, frame, local_now};
use crate::backend::weather;
use crate::strings::{fmt, t};
use crate::ui;

pub struct Panel {
    ctx: Ctx,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self { ctx }
    }
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let location = self.ctx.settings.read(cx).v.weather_location.clone();
        let f = weather::forecast(location.as_deref());
        let p = &t().p;
        let c = &t().common;
        let (_, _, _, wd, _, _) = local_now();
        frame(PanelKind::Weather, &th)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.0))
                    .child(ui::picture(f.sky.icon(), 44.0))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .child(ui::text(f.city, 13.0, th.dim))
                            .child(ui::strong(format!("{:.0}°", f.temp), 38.0, th.fg)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .gap(px(2.0))
                            .child(ui::text(fmt(p.feels_like, &[&format!("{:.0}°", f.feels_like)]), 11.5, th.dim))
                            .child(ui::text(format!("{} {} %", p.humidity, f.humidity), 11.5, th.dim))
                            .child(ui::text(format!("{} {:.0} km/h", p.wind, f.wind_kmh), 11.5, th.dim)),
                    ),
            )
            .child(ui::text(p.hourly, 12.0, th.dim))
            .child(
                div().flex().gap(px(6.0)).children(f.hourly.iter().map(|(h, temp, sky)| {
                    div()
                        .flex_1()
                        .py(px(8.0))
                        .rounded(px(10.0))
                        .bg(th.fill)
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(4.0))
                        .child(ui::text(format!("{h}h"), 11.0, th.dim))
                        .child(ui::picture(sky.icon(), 18.0))
                        .child(ui::text(format!("{temp:.0}°"), 12.0, th.fg))
                })),
            )
            .child(ui::text(p.next_days, 12.0, th.dim))
            .child(div().flex().flex_col().gap(px(2.0)).children(f.daily.iter().map(|(d, lo, hi, sky)| {
                let name = if *d == 0 {
                    c.today.to_string()
                } else {
                    c.weekdays[((wd as i32 + d) % 7) as usize].to_string()
                };
                div()
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(ui::text(name, 12.5, th.fg).w(px(84.0)))
                    .child(ui::picture(sky.icon(), 16.0))
                    .child(ui::text(format!("{lo:.0}°"), 12.0, th.dim).w(px(30.0)))
                    .child(div().flex_1().child(ui::progress((hi - lo) / 15.0, th.accent, &th)))
                    .child(ui::text(format!("{hi:.0}°"), 12.0, th.fg).w(px(30.0)))
            })))
    }
}
