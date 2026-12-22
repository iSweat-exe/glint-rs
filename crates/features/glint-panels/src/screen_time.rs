// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! App usage panel (ScreenTimePanel.tsx): the day hour by hour or the week
//! day by day, stacked by app, and every app with its time. A click on an app
//! shows only its time in the chart.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Context, Div, Hsla, InteractiveElement, IntoElement, MouseMoveEvent, ParentElement, Pixels,
    Point, Render, ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder as _, px, relative,
};

use crate::kit;
use crate::scrollbar;
use glint_host::Ctx;
use glint_i18n::{duration, fmt, percent, t};
use glint_platform::time;
use glint_system::screen_time::{self, AppInfo, AppTime, Day, History};
use glint_ui::{self as ui, Theme, Type, line, tracked};

pub struct Panel {
    ctx: Ctx,
    /// The apps and the days, as they are now.
    apps: Vec<AppInfo>,
    days: Vec<Day>,
    week: bool,
    /// The day shown.
    at: usize,
    /// The only app shown in the chart (its exe).
    only_exe: Option<String>,
    only: Option<usize>,
    /// The bar under the pointer.
    hover: Option<(usize, Point<Pixels>)>,
    scroll: ScrollHandle,
    /// Where the scrollbar's thumb was grabbed.
    grab: Rc<Cell<Option<f32>>>,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        let mut panel = Self {
            ctx,
            at: usize::MAX,
            apps: Vec::new(),
            days: Vec::new(),
            week: false,
            only_exe: None,
            only: None,
            hover: None,
            scroll: ScrollHandle::new(),
            grab: Rc::default(),
        };
        panel.refresh();
        panel
    }

    /// Takes what was measured since.
    fn refresh(&mut self) {
        let Some(history) = screen_time::days() else {
            return;
        };
        let History { apps, days } = (*history).clone();
        self.at = self.at.min(days.len().saturating_sub(1));
        self.only = self
            .only_exe
            .as_ref()
            .and_then(|e| apps.iter().position(|a| a.exe == *e));
        self.apps = apps;
        self.days = days;
    }

    fn name(&self, app: usize) -> String {
        self.apps.get(app).map_or(String::new(), |a| a.name.clone())
    }

    fn choose(&mut self, app: Option<usize>) {
        self.only = app;
        self.only_exe = app.and_then(|a| self.apps.get(a)).map(|a| a.exe.clone());
    }

    /// The weekday of a day (0 = Monday).
    fn weekday(&self, day: usize) -> usize {
        let today = time::local_now().3 as usize;
        let back = self.days.len() - 1 - day;
        (today + 7 * back.div_ceil(7) - back) % 7
    }

    /// "Today", "Yesterday", "Monday".
    fn day_label(&self, day: usize) -> String {
        let c = &t().common;
        match self.days.len() - 1 - day {
            0 => c.today.into(),
            1 => c.yesterday.into(),
            _ => c.weekdays_long[self.weekday(day)].into(),
        }
    }
}

fn hm(seconds: u32) -> String {
    duration(seconds / 60)
}

/// One bar: the three biggest apps (bottom first), then the rest (`None`).
struct Bar {
    total: u32,
    segments: Vec<(Option<usize>, u32)>,
}

fn stack(parts: &[AppTime], top: &[usize], only: Option<usize>) -> Bar {
    let of = |app: usize| -> u32 { parts.iter().filter(|p| p.0 == app).map(|p| p.1).sum() };
    if let Some(app) = only {
        let s = of(app);
        return Bar {
            total: s,
            segments: if s > 0 {
                vec![(Some(app), s)]
            } else {
                Vec::new()
            },
        };
    }
    let total = parts.iter().map(|p| p.1).sum::<u32>();
    let mut segments: Vec<_> = top
        .iter()
        .map(|a| (Some(*a), of(*a)))
        .filter(|s| s.1 > 0)
        .collect();
    let rest = total - segments.iter().map(|s| s.1).sum::<u32>();
    if rest > 0 {
        segments.push((None, rest));
    }
    Bar { total, segments }
}

fn first_max(values: &[u32]) -> Option<usize> {
    let max = *values.iter().max()?;
    (max > 0).then(|| values.iter().position(|v| *v == max))?
}

struct View {
    apps: Vec<AppTime>,
    top: Vec<usize>,
    total: u32,
    avg: u32,
    bars: Vec<Bar>,
    /// What the chart's height stands for.
    max: u32,
}

impl Panel {
    fn data(&self) -> View {
        let day = &self.days[self.at];
        let apps = if self.week {
            screen_time::sum(self.days.iter().flat_map(|d| d.hours.iter().flatten()))
        } else {
            day.apps()
        };
        let top: Vec<usize> = apps.iter().take(3).map(|a| a.0).collect();
        let used: Vec<u32> = self
            .days
            .iter()
            .map(Day::seconds)
            .filter(|s| *s > 0)
            .collect();
        let avg = used.iter().sum::<u32>() / used.len().max(1) as u32;
        let bars: Vec<Bar> = if self.week {
            self.days
                .iter()
                .map(|d| stack(&d.apps(), &top, self.only))
                .collect()
        } else {
            day.hours
                .iter()
                .map(|h| stack(h, &top, self.only))
                .collect()
        };
        let peak = bars.iter().map(|b| b.total).max().unwrap_or(0);
        let max = if self.week && self.only.is_none() {
            peak.max(avg)
        } else {
            peak
        };
        View {
            total: apps.iter().map(|a| a.1).sum(),
            apps,
            top,
            avg,
            bars,
            max: max.max(1),
        }
    }

    /// The colours of the three biggest apps, then everything else's.
    fn color(app: Option<usize>, v: &View, th: &Theme) -> Hsla {
        let rank = app.and_then(|a| v.top.iter().position(|t| *t == a));
        match rank {
            Some(0) => th.blue,
            Some(1) => th.teal,
            Some(2) => th.orange,
            _ => th.strong,
        }
    }

    fn head(&self, th: &Theme, window: &Window, cx: &mut Context<Self>) -> Div {
        let u = &t().usage;
        let when = if self.week {
            u.last7.to_string()
        } else {
            self.day_label(self.at)
        };
        let hover = th.hover;
        let step = |id: &'static str, icon, to: Option<usize>, cx: &mut Context<Self>| {
            div()
                .id(id)
                .size(px(32.0))
                .flex_none()
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .child(ui::glyph(icon, 14.0, th.dim))
                .map(|d| match to {
                    None => d.opacity(0.3),
                    Some(i) => {
                        d.cursor_pointer()
                            .hover(move |s| s.bg(hover))
                            .on_click(cx.listener(move |p, _, _, cx| {
                                p.at = i;
                                p.hover = None;
                                cx.notify();
                            }))
                    }
                })
        };
        let segment = |i: usize, label: &'static str, cx: &mut Context<Self>| {
            let on = self.week == (i == 1);
            div()
                .id(("usage-period", i))
                .h(px(28.0))
                // 14, less the fraction GPUI rounds the label's width up by.
                .px(px(13.5))
                .rounded_full()
                .flex()
                .items_center()
                .cursor_pointer()
                .when(on, |d| {
                    d.bg(if th.light {
                        gpui::white().opacity(0.9)
                    } else {
                        gpui::white().opacity(0.05)
                    })
                })
                .child(line(label, 13.0, 600.0, if on { th.fg } else { th.dim }))
                .on_click(cx.listener(move |p, _, _, cx| {
                    p.week = i == 1;
                    p.hover = None;
                    cx.notify();
                }))
        };
        let last = self.days.len() - 1;
        div()
            .flex_none()
            .h(px(32.0))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .gap(px(10.0))
                    .child(tracked(
                        u.title,
                        Type::new(26.0, 700.0, -0.02),
                        th.fg,
                        window,
                    ))
                    .child(
                        line(when, 15.0, 600.0, th.dim)
                            .mt(px(ui::baseline(26.0) - ui::baseline(15.0))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .when(!self.week, |d| {
                        d.child(step(
                            "usage-prev",
                            "chevron-left",
                            self.at.checked_sub(1),
                            cx,
                        ))
                        .child(step(
                            "usage-next",
                            "chevron-right",
                            (self.at < last).then_some(self.at + 1),
                            cx,
                        ))
                    })
                    .child(
                        div()
                            .ml(px(6.0))
                            .p(px(2.0))
                            .flex()
                            .rounded_full()
                            .bg(th.hover)
                            .child(segment(0, u.day, cx))
                            .child(segment(1, u.week, cx)),
                    ),
            )
    }

    fn total(&self, v: &View, th: &Theme, window: &Window) -> Div {
        let u = &t().usage;
        let shown = match self.only {
            Some(app) => v.apps.iter().find(|a| a.0 == app).map_or(0, |a| a.1),
            None => v.total,
        };
        let text = |s: String| line(s, 13.0, 500.0, th.dim);
        let compare = div().flex().gap(px(3.0));
        let compare = if let Some(app) = self.only {
            let share = percent((shown as f32 / v.total.max(1) as f32 * 100.0).round());
            let of = if self.week { u.share_week } else { u.share_day };
            compare.child(text(format!("{}{}", self.name(app), fmt(of, &[&share]))))
        } else if self.week {
            compare.child(text(fmt(u.daily_avg, &[&hm(v.avg)])))
        } else {
            let diff = (v.total as f32 / v.avg.max(1) as f32 - 1.0) * 100.0;
            let (arrow, color) = if diff > 0.0 {
                ("▲", th.orange)
            } else {
                ("▼", th.green)
            };
            compare
                .child(line(
                    format!("{arrow} {}", percent(diff.abs().round())),
                    13.0,
                    700.0,
                    color,
                ))
                .child(text(fmt(u.vs_avg, &[&hm(v.avg)])))
        };
        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(tracked(
                &hm(shown),
                Type::new(34.0, 700.0, -0.03).leading(1.0),
                th.fg,
                window,
            ))
            .child(compare)
    }

    fn bar(&self, b: &Bar, v: &View, th: &Theme) -> Div {
        let n = b.segments.len();
        let r = if self.week { 5.0 } else { 3.0 };
        div()
            .w_full()
            .when(self.week, |d| d.max_w(px(34.0)))
            .h(relative(b.total as f32 / v.max as f32))
            .flex()
            .flex_col()
            // Top segment first.
            .children(b.segments.iter().enumerate().rev().map(|(i, (app, s))| {
                let color = if self.only.is_some() {
                    th.blue
                } else {
                    Self::color(*app, v, th)
                };
                div()
                    .w_full()
                    .h(relative(*s as f32 / b.total.max(1) as f32))
                    .min_h(px(1.0))
                    .bg(color)
                    .when(i + 1 == n, |d| d.rounded_t(px(r)))
                    .when(i == 0, |d| d.rounded_b(px(1.0)))
            }))
    }

    fn chart(&self, v: &View, th: &Theme, cx: &mut Context<Self>) -> Div {
        let u = &t().usage;
        let cols = v.bars.iter().enumerate().map(|(i, b)| {
            div()
                .id(("usage-bar", i))
                .flex_1()
                .h_full()
                .flex()
                .items_end()
                .justify_center()
                .child(self.bar(b, v, th))
                .on_mouse_move(cx.listener(move |p, e: &MouseMoveEvent, _, cx| {
                    p.hover = Some((i, e.position));
                    cx.notify();
                }))
                .on_hover(cx.listener(move |p, over: &bool, _, cx| {
                    if !over && p.hover.is_some_and(|h| h.0 == i) {
                        p.hover = None;
                        cx.notify();
                    }
                }))
                .when(self.week, |d| {
                    let hover = th.card;
                    d.rounded_t(px(6.0))
                        .cursor_pointer()
                        .when(i == self.at, |d| d.bg(th.card_hover))
                        .hover(move |s| s.bg(hover))
                        .on_click(cx.listener(move |p, _, _, cx| {
                            p.at = i;
                            p.week = false;
                            p.hover = None;
                            cx.notify();
                        }))
                })
        });
        div()
            .relative()
            .mt(px(6.0))
            .h(px(150.0))
            .border_b_1()
            .border_color(th.line)
            // Half of the height.
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(73.0))
                    .h(px(1.0))
                    .bg(th.line),
            )
            .child(
                div()
                    .size_full()
                    .flex()
                    .items_end()
                    .gap(px(if self.week { 14.0 } else { 3.0 }))
                    .children(cols),
            )
            .when(self.week && self.only.is_none() && v.avg > 0, |d| {
                d.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom(relative(v.avg as f32 / v.max as f32))
                        .h(px(1.5))
                        .border_t(px(1.5))
                        .border_dashed()
                        .border_color(th.green)
                        .child(
                            line(u.avg, 10.0, 700.0, th.green)
                                .absolute()
                                .right_0()
                                .top(px(-15.0)),
                        ),
                )
            })
    }

    fn axis(&self, th: &Theme) -> Div {
        let label = |s: String, c: Hsla| line(s, 11.0, 600.0, c).flex_1();
        let d = div().mt(px(-4.0)).flex();
        if self.week {
            let last = self.days.len() - 1;
            d.gap(px(14.0)).children((0..=last).map(|i| {
                let color = if i == last { th.fg } else { th.dim };
                label(t().common.weekdays[self.weekday(i)].into(), color).text_center()
            }))
        } else {
            d.children([0, 6, 12, 18].map(|h| label((t().common.hour)(h), th.dim)))
        }
    }

    fn legend(&self, v: &View, th: &Theme) -> Div {
        let item = |app: Option<usize>, name: String| {
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .size(px(8.0))
                        .flex_none()
                        .rounded_full()
                        .bg(Self::color(app, v, th)),
                )
                .child(line(name, 12.0, 600.0, th.dim))
        };
        div()
            .flex()
            .flex_wrap()
            .gap_x(px(14.0))
            .gap_y(px(4.0))
            .children(v.top.iter().map(|a| item(Some(*a), self.name(*a))))
            .when(v.apps.len() > 3, |d| {
                d.child(item(None, t().usage.other.into()))
            })
    }

    fn stats(&self, v: &View, th: &Theme) -> Div {
        let (u, c) = (&t().usage, &t().common);
        let dash = || "—".to_string();
        let facts = if self.week {
            let seconds: Vec<u32> = self.days.iter().map(Day::seconds).collect();
            let used = seconds.iter().filter(|s| **s > 0).count();
            [
                (u.daily_average, hm(v.avg)),
                (
                    u.busiest_day,
                    first_max(&seconds).map_or_else(dash, |d| c.weekdays[self.weekday(d)].into()),
                ),
                (u.days_used, fmt(u.days_of, &[&used, &self.days.len()])),
                (u.apps_used, v.apps.len().to_string()),
            ]
        } else {
            let hours = self.days[self.at].hour_seconds();
            let label = |h: Option<usize>| h.map_or_else(dash, |h| (c.hour)(h as u32));
            [
                (u.first_use, label(hours.iter().position(|s| *s > 0))),
                (u.last_use, label(hours.iter().rposition(|s| *s > 0))),
                (u.busiest_hour, label(first_max(&hours))),
                (u.apps_used, v.apps.len().to_string()),
            ]
        };
        div()
            .mt(px(4.0))
            .flex()
            .gap(px(8.0))
            .children(facts.map(|(k, val)| kit::fact(k, val, None, th)))
    }

    /// What the bar under the pointer holds.
    fn tip(&self, v: &View, th: &Theme, window: &Window) -> Option<impl IntoElement + use<>> {
        let (i, at) = self.hover?;
        let b = v.bars.get(i)?;
        let u = &t().usage;
        let title = if self.week {
            self.day_label(i)
        } else {
            (t().common.hour)(i as u32)
        };
        let total = if b.total > 0 {
            hm(b.total)
        } else {
            u.no_activity.into()
        };
        let parts: Vec<_> = b.segments.iter().filter(|s| s.1 >= 30).take(4).collect();
        let content = div()
            .min_w(px(150.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .child(line(title, 11.0, 500.0, th.dim))
                    .child(tracked(
                        &total,
                        Type::new(20.0, 700.0, -0.03).leading(1.1),
                        th.fg,
                        window,
                    )),
            )
            .when(!parts.is_empty(), |d| {
                d.child(
                    div()
                        .pt(px(8.0))
                        .border_t_1()
                        .border_color(th.fg.opacity(0.14))
                        .flex()
                        .flex_col()
                        .gap(px(5.0))
                        .children(parts.into_iter().map(|(app, s)| {
                            let color = if self.only.is_some() {
                                th.blue
                            } else {
                                Self::color(*app, v, th)
                            };
                            div()
                                .flex()
                                .items_center()
                                .gap(px(7.0))
                                .child(div().size(px(8.0)).rounded_full().bg(color))
                                .child(
                                    line(
                                        app.map_or(u.other.to_string(), |a| self.name(a)),
                                        12.0,
                                        400.0,
                                        th.fg,
                                    )
                                    .flex_1()
                                    .pr(px(14.0)),
                                )
                                .child(line(hm(*s), 12.0, 400.0, th.dim))
                        })),
                )
            });
        Some(kit::tip(at, content, th, window))
    }

    fn row(
        &self,
        (app, seconds): AppTime,
        v: &View,
        th: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let info = self.apps[app].clone();
        let on = self.only == Some(app);
        let share = seconds as f32 / v.total.max(1) as f32 * 100.0;
        let share = if share < 1.0 {
            percent("<1")
        } else {
            percent(share.round())
        };
        let biggest = v.apps.first().map_or(1, |a| a.1.max(1)) as f32;
        let color = if v.top.contains(&app) {
            Self::color(Some(app), v, th)
        } else {
            th.faint
        };
        let path = glint_apps::icon_path(&info.exe, &info.path);
        let hover = th.card;
        div()
            .id(("usage-app", app))
            .flex_none()
            .w_full()
            .flex()
            .items_center()
            .gap(px(10.0))
            .p(px(6.0))
            .rounded(px(10.0))
            .when(on, |d| d.bg(th.card_hover))
            .when(self.only.is_some() && !on, |d| d.opacity(0.5))
            .hover(move |s| s.bg(hover))
            .child(ui::app_tile(&path, &info.name, 28.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .child(line(info.name.clone(), 13.0, 600.0, th.fg).truncate())
                    .child(kit::bar(
                        SharedString::from(format!("time-{}", info.exe)),
                        seconds as f32 / biggest,
                        4.0,
                        color,
                        th,
                    )),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .items_end()
                    .gap(px(3.0))
                    .child(line(hm(seconds), 13.0, 700.0, th.fg).line_height(px(13.0)))
                    .child(line(share, 11.0, 600.0, th.dim).line_height(px(11.0))),
            )
            .on_click(cx.listener(move |p, _, _, cx| {
                p.choose((p.only != Some(app)).then_some(app));
                cx.notify();
            }))
    }

    fn side(&self, v: &View, th: &Theme, cx: &mut Context<Self>) -> Div {
        let u = &t().usage;
        let n = v.apps.len();
        let rows: Vec<_> = v.apps.iter().map(|a| self.row(*a, v, th, cx)).collect();
        // A row is 40 px high, the list 318 px.
        let scrolls = n as f32 * 40.0 > LIST_H;
        div()
            .w(px(300.0))
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .flex_none()
                    .h(px(22.0))
                    .px(px(6.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(line(u.most_used, 12.0, 700.0, th.dim))
                    .map(|d| {
                        if self.only.is_some() {
                            d.child(kit::link("usage-all", u.show_all, th.blue, th, {
                                let this = cx.entity().downgrade();
                                move |_, cx| {
                                    this.update(cx, |p, cx| {
                                        p.choose(None);
                                        cx.notify();
                                    })
                                    .ok();
                                }
                            }))
                        } else {
                            let text = if n == 1 { u.app } else { u.apps };
                            d.child(line(fmt(text, &[&n]), 12.0, 700.0, th.dim))
                        }
                    }),
            )
            .child(
                div()
                    .h(px(LIST_H))
                    .flex()
                    .child(
                        div()
                            .id("usage-apps")
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .flex()
                            .flex_col()
                            .children(rows),
                    )
                    .when(scrolls, |d| {
                        d.child(scrollbar::thin(
                            self.scroll.clone(),
                            n as f32 * 40.0,
                            self.grab.clone(),
                            th,
                        ))
                    }),
            )
    }
}

const LIST_H: f32 = 318.0;

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = &self.ctx.theme(cx);
        self.refresh();
        if self.days.iter().all(|d| d.seconds() == 0) {
            let x = &t().x;
            return kit::panel(th)
                .flex()
                .items_center()
                .justify_center()
                .child(ui::empty(x.usage_none, x.usage_none_why, th));
        }
        let v = &self.data();
        let head = self.head(th, window, cx);
        let chart = self.chart(v, th, cx);
        let side = self.side(v, th, cx);
        kit::panel(th)
            .pl(px(24.0))
            .pr(px(20.0))
            .py(px(20.0))
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(head)
            .child(
                div()
                    .flex()
                    .gap(px(24.0))
                    .child(
                        div()
                            .w(px(440.0))
                            .flex_none()
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(self.total(v, th, window))
                            .child(chart)
                            .child(self.axis(th))
                            .when(self.only.is_none() && !v.top.is_empty(), |d| {
                                d.child(self.legend(v, th))
                            })
                            .child(self.stats(v, th)),
                    )
                    .child(side),
            )
            .children(self.tip(v, th, window))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bars_hold_the_top_apps_then_the_rest() {
        let b = stack(&[(4, 10), (0, 30), (7, 5)], &[0, 1], None);
        assert_eq!(b.total, 45);
        assert_eq!(b.segments, [(Some(0), 30), (None, 15)]);
    }

    #[test]
    fn one_app_alone() {
        let b = stack(&[(4, 10), (0, 30)], &[0], Some(4));
        assert_eq!((b.total, b.segments.len()), (10, 1));
    }
}
