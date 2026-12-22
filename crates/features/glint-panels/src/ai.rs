// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! AI usage panel (AiPanel.tsx): Claude's limits, tokens and estimated cost,
//! Codex's limit.

use gpui::{
    Bounds, Context, Div, Hsla, InteractiveElement, IntoElement, MouseMoveEvent, ParentElement,
    PathBuilder, Pixels, Point, Render, SharedString, StatefulInteractiveElement, Styled, Window,
    canvas, div, fill, linear_color_stop, linear_gradient, point, prelude::FluentBuilder as _, px,
    rgb, size,
};
use std::cell::Cell;
use std::rc::Rc;

use crate::kit;
use glint_host::Ctx;
use glint_i18n::{duration, fmt, percent, pick, t};
use glint_online::ai_usage::{self, Claude, Codex, Source};
use glint_ui::{self as ui, Theme, Type, line, tracked};

pub struct Panel {
    ctx: Ctx,
    /// The pointer over the curve.
    pointer: Option<Point<Pixels>>,
    /// Where the curve is.
    curve: Rc<Cell<Bounds<Pixels>>>,
}

impl Panel {
    pub fn new(ctx: Ctx, _: &mut Context<Self>) -> Self {
        Self {
            ctx,
            pointer: None,
            curve: Rc::default(),
        }
    }
}

/// "$0.42", "$12.30", "$1,234", "$12.4K".
fn usd(v: f32) -> String {
    if v >= 10_000.0 {
        return format!("${:.1}K", v / 1000.0);
    }
    if v < 100.0 {
        return format!("${v:.2}");
    }
    let n = v.round() as u32;
    if n >= 1000 {
        format!("${},{:03}", n / 1000, n % 1000)
    } else {
        format!("${n}")
    }
}

/// "0", "149M", "1.6B".
fn tokens(n: u64) -> String {
    let short = |v: f64, unit: &str| {
        let s = if v >= 10.0 {
            format!("{v:.0}")
        } else {
            format!("{v:.1}")
        };
        format!("{}{unit}", s.strip_suffix(".0").unwrap_or(&s))
    };
    match n {
        1_000_000_000.. => short(n as f64 / 1e9, "B"),
        1_000_000.. => short(n as f64 / 1e6, "M"),
        1_000.. => short(n as f64 / 1e3, "K"),
        _ => n.to_string(),
    }
}

fn tone(v: Option<f32>, th: &Theme) -> Hsla {
    match v {
        None => th.faint,
        Some(v) if v >= 0.9 => th.red,
        Some(v) if v >= 0.7 => th.orange,
        Some(_) => th.green,
    }
}

fn limit(
    id: String,
    label: &str,
    v: Option<f32>,
    resets: Option<String>,
    th: &Theme,
    window: &Window,
) -> Div {
    let color = tone(v, th);
    let text = v.map_or("—".into(), |v| percent((v * 100.0).round()));
    let resets = resets.map_or("—".into(), |r| fmt(t().ai.resets_in, &[&r]));
    kit::card(label, kit::value(&text, color, window), th)
        .max_w(px(CARD_W))
        .child(kit::bar(
            SharedString::from(id),
            v.unwrap_or(0.0),
            4.0,
            color,
            th,
        ))
        .child(line(resets, 11.0, 600.0, th.dim))
}

fn card(label: &str, v: &str, sub: Option<String>, th: &Theme, window: &Window) -> Div {
    kit::card(label, kit::value(v, th.fg, window), th)
        // The grid's rows share the height its tallest card leaves.
        .when(sub.is_some(), |d| d.gap(px(4.0 + 8.0 / 3.0)))
        .when_some(sub, |d, s| d.child(line(s, 11.0, 600.0, th.dim)))
}

/// An app's logo (AiLogo.tsx, mini); ChatGPT's, white, sits on black.
fn logo(exe: &str, name: &str, on_black: bool) -> Div {
    let path = glint_apps::path_of(exe).unwrap_or_default();
    let d = div()
        .size(px(18.0))
        .flex_none()
        .rounded(px(5.0))
        .overflow_hidden()
        .flex()
        .items_center()
        .justify_center();
    if on_black {
        d.bg(linear_gradient(
            160.0,
            linear_color_stop(rgb(0x2a2a2d), 0.0),
            linear_color_stop(rgb(0x0e0e10), 1.0),
        ))
        .border(px(0.5))
        .border_color(gpui::white().opacity(0.16))
        .child(ui::app_tile(&path, name, 18.0 * 0.64))
    } else {
        d.child(ui::app_tile(&path, name, 18.0))
    }
}

fn block(th: &Theme) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .pt(px(12.0))
        .border_t_1()
        .border_color(th.line)
}

/// A block's title, and what follows it.
fn block_head(icon: Option<Div>, title: &str, sub: String, th: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .children(icon)
        .child(line(title.to_string(), 13.0, 700.0, th.fg))
        .child(line(sub, 12.0, 500.0, th.dim))
}

fn cards() -> Div {
    div().flex().gap(px(8.0))
}

/// A card's width: a quarter of the row.
const CARD_W: f32 = (700.0 - 2.0 * 22.0 - 3.0 * 8.0) / 4.0;

/// The curve's room (Sparkline.tsx, 640x70 in the middle of the panel).
const CURVE: (f32, f32) = (640.0, 70.0);

/// Where each day is on the curve.
fn points(days: &[f32]) -> Vec<(f32, f32)> {
    let max = days.iter().copied().fold(0.01, f32::max) * 1.15;
    let step = CURVE.0 / (days.len() - 1) as f32;
    days.iter()
        .enumerate()
        .map(|(i, v)| (i as f32 * step, CURVE.1 - v / max * (CURVE.1 - 2.0) - 1.0))
        .collect()
}

fn curve(
    pts: Vec<(f32, f32)>,
    hot: Option<f32>,
    place: Rc<Cell<Bounds<Pixels>>>,
    th: &Theme,
) -> impl IntoElement + use<> {
    let (color, knob) = (th.orange, th.popover);
    canvas(
        |_, _, _| {},
        move |b, _, window, _| {
            place.set(b);
            let at = |(x, y): (f32, f32)| b.origin + point(px(x), px(y));
            let mut area = PathBuilder::fill();
            let mut stroke = PathBuilder::stroke(px(1.6));
            area.move_to(at((0.0, CURVE.1)));
            for (i, p) in pts.iter().enumerate() {
                area.line_to(at(*p));
                if i == 0 {
                    stroke.move_to(at(*p));
                } else {
                    stroke.line_to(at(*p));
                }
            }
            area.line_to(at(CURVE));
            area.close();
            if let Ok(p) = area.build() {
                window.paint_path(p, color.opacity(0.14));
            }
            if let Ok(p) = stroke.build() {
                window.paint_path(p, color);
            }
            if let Some(pos) = hot {
                let i = (pos as usize).min(pts.len() - 2);
                let f = pos - i as f32;
                let (a, z) = (pts[i], pts[i + 1]);
                let p = at((a.0 + (z.0 - a.0) * f, a.1 + (z.1 - a.1) * f));
                let guide = Bounds::new(point(p.x - px(0.5), b.top()), size(px(1.0), px(CURVE.1)));
                window.paint_quad(fill(guide, color.opacity(0.35)));
                for (r, c) in [(3.75, knob), (2.25, color)] {
                    let dot = Bounds::new(p - point(px(r), px(r)), size(px(2.0 * r), px(2.0 * r)));
                    window.paint_quad(fill(dot, c).corner_radii(px(r)));
                }
            }
        },
    )
    .w(px(CURVE.0))
    .h(px(CURVE.1))
}

impl Panel {
    /// Where the pointer is among the days (0..29).
    fn hot(&self, days: usize) -> Option<f32> {
        let b = self.curve.get();
        let x = f32::from(self.pointer?.x - b.left()) / f32::from(b.size.width).max(1.0);
        Some((x * (days - 1) as f32).clamp(0.0, (days - 1) as f32))
    }

    fn chart(
        &self,
        cost: &ai_usage::Cost,
        th: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (c, a) = (&t().common, &t().ai);
        let days = &cost.days;
        let hot = self.hot(days.len());
        let peak = days.iter().copied().fold(0.0, f32::max);
        let axis = |s: String| line(s, 10.0, 600.0, th.dim);
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("ai-curve")
                    .h(px(CURVE.1))
                    .flex()
                    .justify_center()
                    .on_mouse_move(cx.listener(|p, e: &MouseMoveEvent, _, cx| {
                        p.pointer = Some(e.position);
                        cx.notify();
                    }))
                    .on_hover(cx.listener(|p, over: &bool, _, cx| {
                        if !over {
                            p.pointer = None;
                            cx.notify();
                        }
                    }))
                    .child(curve(points(days), hot, self.curve.clone(), th)),
            )
            .child(
                div()
                    .mt(px(4.0))
                    .flex()
                    .justify_between()
                    .child(axis(a.days_ago_30.into()))
                    .child(axis(fmt(a.peak_day, &[&usd(peak)])))
                    .child(axis(c.today.into())),
            )
            .when_some(hot.zip(self.pointer), |d, (pos, at)| {
                let i = (pos as usize).min(days.len() - 2);
                let v = days[i] + (days[i + 1] - days[i]) * (pos - i as f32);
                let back = days.len() - 1 - pos.round() as usize;
                let title = if back == 0 {
                    c.today.to_string()
                } else {
                    fmt(t().usage.days_back, &[&back])
                };
                let text = kit::tip_text(title, &usd(v), th, window);
                d.child(kit::tip(at, text, th, window))
            })
    }
}

/// "Weekly limit", "Limit over 30 days".
fn window_name(minutes: i64) -> String {
    let (a, x) = (&t().ai, &t().x);
    match minutes {
        10_080 => a.weekly.into(),
        300 => a.five_hour.into(),
        1440.. => fmt(x.ai_days, &[&((minutes + 720) / 1440)]),
        _ => fmt(x.ai_hours, &[&((minutes + 30) / 60)]),
    }
}

impl Panel {
    fn claude(&self, u: &Claude, th: &Theme, window: &Window) -> Div {
        let a = &t().ai;
        let five = u.limits.as_ref().map(|l| &l.five_hour);
        let week = u.limits.as_ref().and_then(|l| l.seven_day.as_ref());
        let resets = |w: Option<&ai_usage::Window>| w.and_then(|w| w.resets_min()).map(duration);
        block(th)
            .child(block_head(
                Some(logo("claude.exe", "Claude", false)),
                "Claude",
                u.top_model
                    .as_ref()
                    .map_or(String::new(), |m| fmt(a.mostly, &[&m.0])),
                th,
            ))
            .child(
                cards()
                    .child(limit(
                        "claude-five".into(),
                        a.five_hour,
                        five.map(|w| w.used),
                        resets(five),
                        th,
                        window,
                    ))
                    .child(limit(
                        "claude-week".into(),
                        a.weekly,
                        week.map(|w| w.used),
                        resets(week),
                        th,
                        window,
                    ))
                    .child(card(
                        a.session,
                        &tokens(u.session),
                        (u.session_peak > 0).then(|| fmt(a.peak, &[&tokens(u.session_peak)])),
                        th,
                        window,
                    ))
                    .child(card(
                        a.week,
                        &tokens(u.week),
                        (u.last_week > 0).then(|| fmt(a.last_week, &[&tokens(u.last_week)])),
                        th,
                        window,
                    )),
            )
            .children(
                u.live_error
                    .clone()
                    .map(|e| line(e, 11.0, 500.0, th.orange)),
            )
    }

    fn cost(
        &self,
        cost: &ai_usage::Cost,
        th: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let (c, a) = (&t().common, &t().ai);
        let top = cost.models.first().map_or(0.01, |m| m.1).max(0.01);
        block(th)
            .child(block_head(None, a.cost, a.cost_note.into(), th))
            .child(
                cards()
                    .child(card(c.today, &usd(cost.today), None, th, window))
                    .child(card(a.week, &usd(cost.week), None, th, window))
                    .child(card(a.month, &usd(cost.month), None, th, window))
                    .child(card(a.all_time, &usd(cost.all), None, th, window)),
            )
            .child(self.chart(cost, th, window, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .children(cost.models.iter().take(5).map(|(name, usd_)| {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                line(name.clone(), 13.0, 400.0, th.fg)
                                    .w(px(120.0))
                                    .flex_none()
                                    .truncate(),
                            )
                            .child(
                                kit::bar(
                                    SharedString::from(format!("model-{name}")),
                                    usd_ / top,
                                    5.0,
                                    th.orange,
                                    th,
                                )
                                .flex_1(),
                            )
                            .child(
                                div()
                                    .w(px(64.0))
                                    .flex_none()
                                    .flex()
                                    .justify_end()
                                    .child(line(usd(*usd_), 13.0, 700.0, th.fg)),
                            )
                    })),
            )
    }

    fn codex(&self, u: &Codex, th: &Theme, window: &Window) -> Div {
        block(th)
            .child(block_head(
                Some(logo("codex.exe", "G", true)),
                "Codex",
                u.plan.clone().unwrap_or_default(),
                th,
            ))
            .child(cards().children(u.limits.iter().enumerate().map(|(i, l)| {
                let w = ai_usage::Window {
                    used: l.used,
                    resets_at: l.resets_at,
                };
                limit(
                    format!("codex-{i}"),
                    &window_name(l.window_minutes),
                    Some(l.used),
                    w.resets_min().map(duration),
                    th,
                    window,
                )
            })))
            .when(u.limits.is_empty(), |d| {
                d.child(line(
                    pick(
                        "No limits reported yet.",
                        "Aucune limite signalée pour l'instant.",
                    )
                    .to_string(),
                    11.0,
                    600.0,
                    th.dim,
                ))
            })
    }
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = &self.ctx.theme(cx);
        let (a, x) = (&t().ai, &t().x);
        let panel = kit::panel(th)
            .id("ai-panel")
            .overflow_y_scroll()
            .px(px(22.0))
            .py(px(20.0))
            .flex()
            .flex_col()
            .gap(px(16.0));
        let Some(u) = ai_usage::usage() else {
            return panel.child(ui::hint(x.ai_reading, th));
        };
        if u.claude.is_none() && u.codex.is_none() {
            return panel.child(ui::empty(x.ai_none, x.ai_none_why, th));
        }
        let source = u
            .claude
            .as_ref()
            .and_then(|c| c.limits.as_ref())
            .map(|l| match l.source {
                Source::Anthropic => "Anthropic",
                Source::ClaudeCode => "Claude Code",
                Source::ClaudeDesktop => "Claude Desktop",
            });
        let cost = u
            .claude
            .as_ref()
            .filter(|c| c.cost.all > 0.0)
            .map(|c| self.cost(&c.cost, th, window, cx));
        panel
            .child(
                div()
                    .flex_none()
                    .flex()
                    .gap(px(10.0))
                    .child(tracked(
                        a.title,
                        Type::new(22.0, 700.0, -0.02),
                        th.fg,
                        window,
                    ))
                    .children(source.map(|s| {
                        line(fmt(a.limits_from, &[&s]), 12.0, 500.0, th.dim)
                            .mt(px(ui::baseline(22.0) - ui::baseline(12.0)))
                    })),
            )
            .children(u.claude.as_ref().map(|c| self.claude(c, th, window)))
            .children(cost)
            .children(u.codex.as_ref().map(|c| self.codex(c, th, window)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_is_short() {
        for (v, s) in [
            (2.25, "$2.25"),
            (706.0, "$706"),
            (1324.0, "$1,324"),
            (12_400.0, "$12.4K"),
        ] {
            assert_eq!(usd(v), s);
        }
    }

    #[test]
    fn tokens_are_short() {
        for (n, s) in [
            (0, "0"),
            (149_000_000, "149M"),
            (1_600_000_000, "1.6B"),
            (2_000, "2K"),
        ] {
            assert_eq!(tokens(n), s);
        }
    }
}
