// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Calendar panel (CalendarPanel.tsx): the month, and the next events.

use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Window, div, prelude::FluentBuilder as _, px, rgb,
};

use crate::frame;
use glint_host::{Ctx, PanelKind};
use glint_i18n::t;
use glint_online::calendar;
use glint_platform::time::local_now;
use glint_ui as ui;

pub struct Panel {
    ctx: Ctx,
    /// Months from the current one.
    offset: i32,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self { ctx, offset: 0 }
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
                            .child(ui::text(day.to_string(), 12.0, th.fg)),
                    )
                    .into_any_element(),
            );
        }

        let events = calendar::events();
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
            .child(ui::text(t().p.upcoming, 12.0, th.dim))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .children(events.into_iter().take(4).map(|e| {
                        let when = match e.day {
                            0 => c.today.to_string(),
                            1 => c.tomorrow.to_string(),
                            d => format!("+{d}"),
                        };
                        let time = e.start_min.map_or(t().p.all_day.to_string(), |m| {
                            format!("{:02}:{:02}", m / 60, m % 60)
                        });
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .child(div().w(px(3.0)).h(px(26.0)).rounded_full().bg(rgb(e.color)))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .child(ui::text(e.title, 12.5, th.fg))
                                    .child(ui::text(format!("{when} · {time}"), 11.0, th.dim)),
                            )
                    })),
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
