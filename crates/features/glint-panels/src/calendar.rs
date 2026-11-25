// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Calendar panel (CalendarPanel.tsx): the month, and the next events.

use gpui::{
    AppContext as _, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px, rgb,
};

use crate::{frame, kit};
use glint_host::{Ctx, PanelKind};
use glint_i18n::t;
use glint_online::calendar;
use glint_platform::time::local_now;
use glint_ui::{self as ui, Btn, Field, Theme};

pub struct Panel {
    ctx: Ctx,
    /// Months from the current one.
    offset: i32,
    field: Entity<Field>,
    /// The calendars' links are shown.
    managing: bool,
    error: Option<&'static str>,
}

impl Panel {
    pub fn new(ctx: Ctx, cx: &mut Context<Self>) -> Self {
        Self {
            ctx,
            offset: 0,
            field: cx.new(|cx| Field::new(t().x.cal_link, cx).secret()),
            managing: false,
            error: None,
        }
    }

    fn add(&mut self, cx: &mut Context<Self>) {
        let link = self.field.read(cx).text().to_string();
        match calendar::add(&link) {
            Ok(()) => {
                self.error = None;
                self.field.update(cx, |f, cx| f.set_text("", cx));
            }
            Err(_) => self.error = Some(t().x.cal_bad),
        }
        cx.notify();
    }

    /// The calendars followed, and adding one.
    fn links(&self, calendars: &[String], th: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let x = &t().x;
        let this = cx.entity().downgrade();
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .when(calendars.is_empty(), |d| {
                d.child(ui::empty(x.cal_title, x.cal_why, th))
            })
            .children(calendars.iter().enumerate().map(|(i, host)| {
                let this = this.clone();
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(ui::text(host.clone(), 12.0, th.fg).truncate())
                    .child(ui::icon_button(
                        ("cal-remove", i),
                        "\u{E74D}",
                        24.0,
                        th,
                        move |_, cx| {
                            if let Err(e) = calendar::remove(i) {
                                log::warn!("calendar: {e}");
                            }
                            this.update(cx, |_, cx| cx.notify()).ok();
                        },
                    ))
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Field::boxed(&self.field, th, cx)),
                    )
                    .child(ui::button(
                        "cal-add",
                        t().common.add,
                        Btn::Primary,
                        th,
                        move |_, cx| {
                            this.update(cx, |p, cx| p.add(cx)).ok();
                        },
                    )),
            )
            .children(self.error.map(|e| ui::text(e, 11.5, th.red)))
    }
}

fn days_in(year: i32, month: u32) -> u32 {
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Weekday of the 1st, 0 = Monday (Zeller-like, Gregorian).
fn first_weekday(year: i32, month: u32) -> u32 {
    let (y, m) = if month < 3 {
        (year - 1, month + 12)
    } else {
        (year, month)
    };
    let h = (1 + (13 * (m as i32 + 1)) / 5 + y + y / 4 - y / 100 + y / 400) % 7;
    // h: 0 = Saturday.
    ((h + 5) % 7) as u32
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.ctx.theme(cx);
        let c = &t().common;
        let (y, mo, today, _, _, _) = local_now();
        let total = y as i32 * 12 + mo as i32 - 1 + self.offset;
        let (year, month) = (total.div_euclid(12), total.rem_euclid(12) as u32 + 1);
        let first = first_weekday(year, month);
        let n = days_in(year, month);
        let is_now = self.offset == 0;
        let events = calendar::events();
        // The days of this month something starts.
        let busy: Vec<u32> = events
            .iter()
            .flat_map(|e| e.iter())
            .map(|e| e.date())
            .filter(|(y, m, _)| (*y, *m) == (i64::from(year), i64::from(month)))
            .map(|(_, _, d)| d as u32)
            .collect();

        let mut cells = Vec::new();
        for wd in c.weekdays {
            cells.push(
                div()
                    .h(px(20.0))
                    .flex()
                    .justify_center()
                    .child(ui::text(wd, 10.5, th.dim))
                    .into_any_element(),
            );
        }
        for _ in 0..first {
            cells.push(div().into_any_element());
        }
        for day in 1..=n {
            let on = is_now && day == today as u32;
            cells.push(
                div()
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .size(px(26.0))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(on, |d| d.bg(th.accent))
                            .relative()
                            .when(busy.contains(&day), |d| {
                                d.child(
                                    div()
                                        .absolute()
                                        .bottom(px(2.0))
                                        .left(px(11.0))
                                        .size(px(4.0))
                                        .rounded_full()
                                        .bg(if on { gpui::white() } else { th.accent }),
                                )
                            })
                            .child(ui::text(day.to_string(), 12.0, th.fg)),
                    )
                    .into_any_element(),
            );
        }

        let calendars = calendar::calendars();
        let managing = self.managing || calendars.is_empty();
        let links = managing.then(|| self.links(&calendars, &th, cx));
        let x = &t().x;
        let nothing = match &events {
            Some(e) if e.is_empty() => Some(x.cal_none),
            Some(_) => None,
            None if calendar::error().is_some() => Some(x.failed),
            None => Some(x.loading),
        };
        let manage = {
            let this = cx.entity().downgrade();
            kit::link("cal-manage", x.cal_manage, th.accent, &th, move |_, cx| {
                this.update(cx, |p, cx| {
                    p.managing = !p.managing;
                    cx.notify();
                })
                .ok();
            })
        };
        let list = div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .children(nothing.map(|n| ui::hint(n, &th)))
            .children(events.iter().flat_map(|e| e.iter()).take(12).map(|e| {
                let when = match e.day() {
                    ..=0 => c.today.to_string(),
                    1 => c.tomorrow.to_string(),
                    _ => {
                        let (_, m, d) = e.date();
                        format!("{d} {}", c.months[(m - 1) as usize])
                    }
                };
                let time = e.time().map_or(t().p.all_day.to_string(), |(h, mi)| {
                    format!("{h:02}:{mi:02}")
                });
                let title = if e.title.is_empty() {
                    x.cal_busy.to_string()
                } else {
                    e.title.clone()
                };
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .w(px(3.0))
                            .h(px(26.0))
                            .flex_none()
                            .rounded_full()
                            .bg(rgb(e.color)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(ui::text(title, 12.5, th.fg).truncate())
                            .child(ui::text(format!("{when} · {time}"), 11.0, th.dim)),
                    )
            }));
        frame(PanelKind::Calendar, &th)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(ui::strong(
                        format!("{} {year}", c.months[month as usize - 1]),
                        14.0,
                        th.fg,
                    ))
                    .child(
                        div()
                            .flex()
                            .gap(px(2.0))
                            .child(ui::icon_button("cal-prev", "\u{E76B}", 24.0, &th, {
                                let this = cx.entity().downgrade();
                                move |_, cx| {
                                    this.update(cx, |p, cx| {
                                        p.offset -= 1;
                                        cx.notify()
                                    })
                                    .ok();
                                }
                            }))
                            .child(
                                div()
                                    .id("cal-today")
                                    .px(px(8.0))
                                    .h(px(24.0))
                                    .rounded(px(7.0))
                                    .flex()
                                    .items_center()
                                    .cursor_pointer()
                                    .child(ui::text(c.today, 11.5, th.fg))
                                    .on_click(cx.listener(|p, _, _, cx| {
                                        p.offset = 0;
                                        cx.notify()
                                    })),
                            )
                            .child(ui::icon_button("cal-next", "\u{E76C}", 24.0, &th, {
                                let this = cx.entity().downgrade();
                                move |_, cx| {
                                    this.update(cx, |p, cx| {
                                        p.offset += 1;
                                        cx.notify()
                                    })
                                    .ok();
                                }
                            })),
                    ),
            )
            .child(div().grid().grid_cols(7).children(cells))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(ui::text(t().p.upcoming, 12.0, th.dim))
                    .when(!calendars.is_empty(), |d| d.child(manage)),
            )
            .child(
                div()
                    .id("cal-events")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(match links {
                        Some(l) => l,
                        None => list,
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_weekdays() {
        // 1 November 2026 is a Sunday; 1 January 2024 a Monday.
        assert_eq!(first_weekday(2026, 11), 6);
        assert_eq!(first_weekday(2024, 1), 0);
        assert_eq!(days_in(2024, 2), 29);
    }
}
