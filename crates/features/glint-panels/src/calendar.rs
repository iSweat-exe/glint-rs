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
use glint_i18n::{fmt, t};
use glint_online::calendar;
use glint_platform::time::{days_from_civil, local_now};
use glint_ui::{self as ui, Btn, Field, Theme};

pub struct Panel {
    ctx: Ctx,
    /// Months from the current one.
    offset: i32,
    field: Entity<Field>,
    /// The day shown (year, month, day); none follows today.
    selected: Option<(i64, i64, i64)>,
    /// The title and the time of an event of this PC being added.
    title: Entity<Field>,
    time: Entity<Field>,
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
            selected: None,
            title: cx.new(|cx| Field::new(glint_i18n::pick("New event", "Nouvel événement"), cx)),
            time: cx.new(|cx| {
                let mut f = Field::new("HH:MM", cx);
                f.set_text(&next_quarter(), cx);
                f
            }),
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

/// "9", "9:30", "09:30" as an hour and minute.
fn parse_time(text: &str) -> Option<(i64, i64)> {
    let text = text.trim();
    let (h, m) = text.split_once(':').unwrap_or((text, "0"));
    let (h, m) = (h.trim().parse::<i64>().ok()?, m.trim().parse::<i64>().ok()?);
    ((0..24).contains(&h) && (0..60).contains(&m)).then_some((h, m))
}

/// The next quarter of an hour, "16:15", for the quick-add field.
fn next_quarter() -> String {
    let (_, _, _, _, h, m) = local_now();
    let total = (h as u32 * 60 + m as u32) / 15 * 15 + 15;
    format!("{:02}:{:02}", (total / 60) % 24, total % 60)
}

impl Panel {
    fn add_event(&mut self, day: (i64, i64, i64), cx: &mut Context<Self>) {
        let title = self.title.read(cx).text().to_string();
        if title.trim().is_empty() {
            return;
        }
        let at = parse_time(self.time.read(cx).text());
        calendar::add_local(&title, day, at);
        self.title.update(cx, |f, cx| f.set_text("", cx));
        cx.notify();
    }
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
        let events = calendar::events();
        let day_no = |y: i64, m: i64, d: i64| days_from_civil(y, m, d);
        let now_day = day_no(i64::from(y), i64::from(mo), i64::from(today));
        let selected = self
            .selected
            .unwrap_or((i64::from(y), i64::from(mo), i64::from(today)));
        let selected_no = day_no(selected.0, selected.1, selected.2);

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
            let no = day_no(i64::from(year), i64::from(month), i64::from(day));
            let on = no == now_day;
            let chosen = no == selected_no;
            let past = no < now_day;
            let busy = events.iter().flat_map(|e| e.iter()).any(|e| e.covers(no));
            let date = (i64::from(year), i64::from(month), i64::from(day));
            let hover = th.hover;
            cells.push(
                div()
                    .id(("cal-day", day))
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_click(cx.listener(move |p, _, _, cx| {
                        p.selected = Some(date);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .size(px(26.0))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(on, |d| d.bg(th.accent))
                            .when(chosen && !on, |d| d.border_1().border_color(th.accent))
                            .when(!chosen && !on, |d| d.hover(move |s| s.bg(hover)))
                            .relative()
                            .when(busy, |d| {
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
                            .child(ui::text(
                                day.to_string(),
                                12.0,
                                if past { th.dim } else { th.fg },
                            )),
                    )
                    .into_any_element(),
            );
        }

        let calendars = calendar::calendars();
        let managing = self.managing;
        let links = managing.then(|| self.links(&calendars, &th, cx));
        let x = &t().x;

        // The selected day.
        let weekday = ((first_weekday(selected.0 as i32, selected.1 as u32) + selected.2 as u32
            - 1)
            % 7) as usize;
        let heading = if selected_no == now_day {
            c.today.to_string()
        } else if selected_no == now_day + 1 {
            c.tomorrow.to_string()
        } else {
            (c.long_date)(
                c.weekdays_long[weekday],
                selected.2 as u16,
                c.months[(selected.1 - 1) as usize],
                selected.0 as u16,
            )
        };
        let mut agenda: Vec<_> = events
            .iter()
            .flat_map(|e| e.iter())
            .filter(|e| e.covers(selected_no))
            .cloned()
            .collect();
        agenda.sort_by_key(|e| (!e.all_day, e.start));
        let loading = match &events {
            Some(_) => None,
            None if calendar::error().is_some() => Some(x.failed),
            None if calendars.is_empty() => None,
            None => Some(x.loading),
        };
        let failed = events.is_none() && calendar::error().is_some();
        let rows = agenda.iter().enumerate().map(|(i, e)| {
            let time = e.time().map_or(t().p.all_day.to_string(), |(h, mi)| {
                format!("{h:02}:{mi:02}")
            });
            let mut line = time;
            if !e.location.is_empty() {
                line = format!("{line} · {}", e.location);
            }
            if !e.source.is_empty() {
                line = format!("{line} · {}", e.source);
            }
            let title = if e.title.is_empty() {
                x.cal_busy.to_string()
            } else {
                e.title.clone()
            };
            let own = e.local;
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .w(px(3.0))
                        .h(px(28.0))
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
                        .child(ui::text(line, 11.0, th.dim).truncate()),
                )
                .children(own.map(|id| {
                    let this = cx.entity().downgrade();
                    ui::icon_button(("cal-delete", i), "\u{E711}", 22.0, &th, move |_, cx| {
                        calendar::remove_local(id);
                        this.update(cx, |_, cx| cx.notify()).ok();
                    })
                }))
        });
        let day_list = div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .children(loading.map(|n| ui::hint(n, &th)))
            .children(failed.then(|| {
                kit::link(
                    "cal-retry",
                    glint_i18n::pick("Try again", "Réessayer"),
                    th.accent,
                    &th,
                    |_, _| calendar::retry(),
                )
            }))
            .when(agenda.is_empty() && events.is_some(), |d| {
                d.child(ui::hint(
                    fmt(
                        glint_i18n::pick("Nothing on {}", "Rien le {}"),
                        &[&heading.to_lowercase()],
                    ),
                    &th,
                ))
            })
            .children(rows);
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
        let add_bar = {
            let this = cx.entity().downgrade();
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(Field::boxed(&self.title, &th, cx)),
                )
                .child(div().w(px(70.0)).child(Field::boxed(&self.time, &th, cx)))
                .child(ui::button(
                    "cal-add-event",
                    "+",
                    Btn::Primary,
                    &th,
                    move |_, cx| {
                        this.update(cx, |p, cx| p.add_event(selected, cx)).ok();
                    },
                ))
        };
        frame(PanelKind::Calendar, &th)
            .on_key_down(cx.listener(move |p, e: &gpui::KeyDownEvent, _, cx| {
                if e.keystroke.key == "enter" && !p.managing {
                    p.add_event(selected, cx);
                    cx.stop_propagation();
                }
            }))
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
                                        p.selected = None;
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
                    .child(ui::text(
                        if managing {
                            x.cal_manage.to_string()
                        } else {
                            format!("{heading} · {}", agenda.len())
                        },
                        12.0,
                        th.dim,
                    ))
                    .child(manage),
            )
            .child(
                div()
                    .id("cal-events")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(match links {
                        Some(l) => l,
                        None => day_list,
                    }),
            )
            .when(!managing, |d| d.child(add_bar))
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
