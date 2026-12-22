// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The drop in the middle of the bar: a tab hanging from the screen's top
//! edge with AI usage, or what is playing, which opens into a panel under the
//! pointer.

use std::sync::Arc;

use glint_i18n::pick;
use glint_media::playback::{self, Control, NowPlaying};
use glint_online::ai_usage::{self, Usage, Window as Limit};
use glint_platform::time::{local_of, unix_ms};
use glint_settings::BarTheme;
use glint_ui as ui;
use gpui::{
    AnyElement, Context, Hsla, InteractiveElement, IntoElement, ParentElement, PathBuilder,
    StatefulInteractiveElement, Styled, Window, canvas, div, point, px, rgb,
};

use crate::{HEIGHT, View};

/// The curve of the shoulders, where the drop leaves the edge.
pub(crate) const SHOULDER: f32 = 14.0;
const OPEN_WIDTH: f32 = 348.0;

/// What the drop shows.
pub(crate) enum Shows {
    Usage(Arc<Usage>),
    Playing(Box<NowPlaying>),
}

/// Music while it plays; the AI limits otherwise, or as soon as one is nearly
/// used up; what is paused when there is nothing else.
pub(crate) fn shows() -> Option<Shows> {
    let usage = ai_usage::usage().filter(|u| u.claude.is_some() || u.codex.is_some());
    let media = playback::media().and_then(|m| m.playing.clone());
    let urgent = usage
        .as_ref()
        .is_some_and(|u| claude(u).is_some_and(|l| l.used >= 0.9));
    match (media, usage) {
        (Some(m), Some(u)) if !m.playing || urgent => Some(Shows::Usage(u)),
        (Some(m), _) => Some(Shows::Playing(Box::new(m))),
        (None, usage) => usage.map(Shows::Usage),
    }
}

/// Claude's 5-hour limit.
fn claude(u: &Usage) -> Option<Limit> {
    Some(u.claude.as_ref()?.limits.as_ref()?.five_hour.clone())
}

/// Codex's 5-hour limit, else its first one.
fn codex(u: &Usage) -> Option<Limit> {
    let limits = &u.codex.as_ref()?.limits;
    let l = limits
        .iter()
        .find(|l| l.window_minutes <= 600)
        .or_else(|| limits.first())?;
    Some(Limit {
        used: l.used,
        resets_at: l.resets_at,
    })
}

/// Codex's weekly limit.
fn codex_week(u: &Usage) -> Option<Limit> {
    let l = u
        .codex
        .as_ref()?
        .limits
        .iter()
        .find(|l| l.window_minutes > 600)?;
    Some(Limit {
        used: l.used,
        resets_at: l.resets_at,
    })
}

/// The colours of a theme. `open`: how far the panel is open, which a
/// transparent drop needs a ground for.
pub(crate) struct Look {
    pub fill: Hsla,
    pub stroke: Hsla,
    pub fg: Hsla,
    pub dim: Hsla,
    pub track: Hsla,
    pub hover: Hsla,
}

fn rgba(hex: u32, a: f32) -> Hsla {
    Hsla {
        a,
        ..rgb(hex).into()
    }
}

pub(crate) fn look(theme: BarTheme, open: f32) -> Look {
    let dark = Look {
        fill: rgba(0x0b0d12, 1.0),
        stroke: rgba(0xffffff, 0.08),
        fg: rgba(0xf2f4f8, 1.0),
        dim: rgba(0xf2f4f8, 0.6),
        track: rgba(0xffffff, 0.16),
        hover: rgba(0xffffff, 0.10),
    };
    match theme {
        BarTheme::Dark => dark,
        BarTheme::White => Look {
            fill: rgba(0xf7f7f9, 1.0),
            stroke: rgba(0x000000, 0.10),
            fg: rgba(0x14161c, 1.0),
            dim: rgba(0x14161c, 0.6),
            track: rgba(0x000000, 0.12),
            hover: rgba(0x000000, 0.07),
        },
        // A tinted pane with a light edge; denser open, for its text.
        BarTheme::Glass => Look {
            fill: rgba(0x2a3550, 0.42 + 0.34 * open),
            stroke: rgba(0xffffff, 0.40),
            dim: rgba(0xf2f4f8, 0.75),
            ..dark
        },
        BarTheme::Transparent => Look {
            fill: rgba(0x0b0d12, 0.82 * open),
            stroke: rgba(0xffffff, 0.08 * open),
            ..dark
        },
    }
}

/// White text on the wallpaper, readable on a light one too.
pub(crate) fn floating(content: impl Fn(Hsla) -> AnyElement) -> AnyElement {
    div()
        .relative()
        .child(
            div()
                .absolute()
                .left(px(0.0))
                .top(px(1.0))
                .child(content(rgba(0x000000, 0.55))),
        )
        .child(content(rgba(0xffffff, 1.0)))
        .into_any_element()
}

/// The drop's outline: shoulders curving out of the top edge, round corners
/// below.
fn shape(fill: Hsla, stroke: Hsla, radius: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, window: &mut Window, _| {
            let (x, y) = (f32::from(b.origin.x), f32::from(b.origin.y));
            let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
            // The body, between the shoulders.
            let (l, r, bottom) = (x + SHOULDER, x + w - SHOULDER, y + h);
            let (s, c) = (SHOULDER, radius.min(h - SHOULDER));
            let at = |x: f32, y: f32| point(px(x), px(y));
            let draw = |mut p: PathBuilder, color: Hsla, window: &mut Window| {
                p.move_to(at(l - s, y));
                p.cubic_bezier_to(at(l, y + s), at(l - s * 0.4, y), at(l, y + s * 0.4));
                p.line_to(at(l, bottom - c));
                p.cubic_bezier_to(
                    at(l + c, bottom),
                    at(l, bottom - c * 0.35),
                    at(l + c * 0.35, bottom),
                );
                p.line_to(at(r - c, bottom));
                p.cubic_bezier_to(
                    at(r, bottom - c),
                    at(r - c * 0.35, bottom),
                    at(r, bottom - c * 0.35),
                );
                p.line_to(at(r, y + s));
                p.cubic_bezier_to(at(r + s, y), at(r, y + s * 0.4), at(r + s * 0.4, y));
                if let Ok(path) = p.build() {
                    window.paint_path(path, color);
                }
            };
            if fill.a > 0.0 {
                draw(PathBuilder::fill(), fill, window);
            }
            if stroke.a > 0.0 {
                draw(PathBuilder::stroke(px(1.0)), stroke, window);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// A small ring filled up to `used`.
fn ring(used: f32, color: Hsla, track: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, window: &mut Window, _| {
            let r = f32::from(b.size.width) / 2.0 - 1.5;
            let (cx, cy) = (
                f32::from(b.origin.x) + f32::from(b.size.width) / 2.0,
                f32::from(b.origin.y) + f32::from(b.size.height) / 2.0,
            );
            let mut arc = |to: f32, color: Hsla| {
                if to <= 0.0 {
                    return;
                }
                let mut p = PathBuilder::stroke(px(2.6));
                let steps = (48.0 * to).ceil() as u32;
                for i in 0..=steps {
                    let a = std::f32::consts::TAU * to * i as f32 / steps as f32;
                    let at = point(px(cx + r * a.sin()), px(cy - r * a.cos()));
                    if i == 0 {
                        p.move_to(at);
                    } else {
                        p.line_to(at);
                    }
                }
                if let Ok(path) = p.build() {
                    window.paint_path(path, color);
                }
            };
            arc(1.0, track);
            arc(used.clamp(0.0, 1.0), color);
        },
    )
    .size(px(13.0))
}

const CLAUDE: u32 = 0xd97757;
const CODEX: u32 = 0x8fc4ff;

fn percent(limit: Option<&Limit>) -> String {
    limit.map_or("—".into(), |l| format!("{:.0}%", l.used * 100.0))
}

/// "21/11 09:00".
fn when(at: i64) -> String {
    let (_, month, day, hour, minute, _) = local_of(at);
    format!("{day:02}/{month:02} {hour:02}:{minute:02}")
}

/// One app's limits in the panel.
fn usage_row(
    name: &'static str,
    color: Hsla,
    five: Option<Limit>,
    week: Option<Limit>,
    look: &Look,
) -> impl IntoElement {
    let used = five.as_ref().map_or(0.0, |l| l.used.clamp(0.0, 1.0));
    let resets = |l: Option<&Limit>| {
        l.and_then(|l| l.resets_at).map_or(String::new(), |at| {
            format!("{} {}", pick("Resets", "Remise à zéro"), when(at))
        })
    };
    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .py(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(div().size(px(9.0)).rounded_full().bg(color))
                        .child(ui::strong(name, 13.0, look.fg)),
                )
                .child(ui::strong(
                    format!("5 h · {}", percent(five.as_ref())),
                    12.0,
                    look.fg,
                )),
        )
        .child(
            div()
                .h(px(4.0))
                .w_full()
                .rounded_full()
                .bg(look.track)
                .child(
                    div()
                        .h_full()
                        .w(px((OPEN_WIDTH - 2.0 * SHOULDER - 8.0) * used))
                        .rounded_full()
                        .bg(color),
                ),
        )
        .child(
            div()
                .flex()
                .justify_between()
                .child(ui::text(
                    week.as_ref().map_or_else(
                        || resets(five.as_ref()),
                        |w| format!("7 d · {:.0}%", w.used * 100.0),
                    ),
                    11.0,
                    look.dim,
                ))
                .child(ui::text(
                    if week.is_some() {
                        resets(five.as_ref())
                    } else {
                        String::new()
                    },
                    11.0,
                    look.dim,
                )),
        )
}

/// The two percentages, in the drop.
fn usage_head(u: &Usage, look: &Look) -> impl IntoElement {
    let part = |color: u32, limit: Option<Limit>| {
        let used = limit.as_ref().map_or(0.0, |l| l.used);
        let color = rgba(color, 1.0);
        div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .child(div().size(px(8.0)).rounded_full().bg(color))
            .child(ui::strong(percent(limit.as_ref()), 12.5, look.fg))
            .child(ring(used, color, look.track))
    };
    div()
        .flex()
        .items_center()
        .gap(px(14.0))
        .children(u.claude.as_ref().map(|_| part(CLAUDE, claude(u))))
        .children(u.codex.as_ref().map(|_| part(CODEX, codex(u))))
}

fn usage_panel(u: &Usage, look: &Look) -> impl IntoElement {
    let updated = u
        .claude
        .as_ref()
        .and_then(|c| c.limits.as_ref())
        .map(|l| {
            let min = (unix_ms() - l.updated).max(0) / 60_000;
            format!("{} {min} min", pick("Updated", "Actualisé il y a"))
        })
        .unwrap_or_default();
    let week = u
        .claude
        .as_ref()
        .and_then(|c| c.limits.as_ref())
        .and_then(|l| l.seven_day.clone());
    let unknown = u.claude.as_ref().is_some_and(|c| c.limits.is_none());
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .justify_between()
                .pb(px(4.0))
                .border_b_1()
                .border_color(look.track)
                .child(ui::strong(pick("AI usage", "Usage IA"), 13.0, look.fg))
                .child(ui::text(updated, 11.0, look.dim)),
        )
        .children(
            u.claude
                .as_ref()
                .map(|_| usage_row("Claude Code", rgba(CLAUDE, 1.0), claude(u), week, look)),
        )
        .children(
            u.codex
                .as_ref()
                .map(|_| usage_row("Codex", rgba(CODEX, 1.0), codex(u), codex_week(u), look)),
        )
        .children(unknown.then(|| {
            ui::text(
                pick(
                    "Connect Claude in the AI widget to see its limits.",
                    "Connecte Claude dans le widget IA pour voir ses limites.",
                ),
                11.0,
                look.dim,
            )
        }))
}

fn cover(np: &NowPlaying, size: f32, look: &Look) -> impl IntoElement {
    div()
        .relative()
        .size(px(size))
        .flex_none()
        .rounded(px(size / 5.0))
        .bg(look.track)
        .children(
            np.artwork
                .clone()
                .map(|art| ui::photo(ui::Photo::Bytes(art), ui::Fit::Cover, size / 5.0)),
        )
}

fn button(
    id: &'static str,
    glyph: &'static str,
    control: Control,
    look: &Look,
) -> impl IntoElement {
    let hover = look.hover;
    div()
        .id(id)
        .size(px(26.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(ui::glyph(glyph, 13.0, look.fg))
        .on_click(move |_, _, _| playback::control(control))
}

fn play_glyph(np: &NowPlaying) -> &'static str {
    if np.playing {
        "media-pause"
    } else {
        "media-play"
    }
}

/// One line of text that ends in "…" rather than widen the drop.
fn clipped(text: String, width: f32, size: f32, color: Hsla) -> impl IntoElement {
    ui::strong(text, size, color)
        .max_w(px(width))
        .whitespace_nowrap()
        .overflow_hidden()
        .text_ellipsis()
}

fn playing_head(np: &NowPlaying, look: &Look) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(cover(np, 20.0, look))
        .child(clipped(np.title.clone(), 210.0, 12.5, look.fg))
        .child(button(
            "drop-play",
            play_glyph(np),
            Control::PlayPause,
            look,
        ))
}

fn playing_panel(np: &NowPlaying, look: &Look) -> impl IntoElement {
    let inner = OPEN_WIDTH - 2.0 * SHOULDER - 8.0;
    let done = if np.duration_s > 0 {
        np.position_s() as f32 / np.duration_s as f32
    } else {
        0.0
    };
    let clock = |s: u32| format!("{}:{:02}", s / 60, s % 60);
    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .gap(px(12.0))
                .child(cover(np, 56.0, look))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .justify_center()
                        .gap(px(2.0))
                        .child(clipped(np.title.clone(), inner - 68.0, 13.0, look.fg))
                        .child(clipped(np.artist.clone(), inner - 68.0, 11.5, look.dim))
                        .child(ui::text(np.app.clone(), 10.5, look.dim)),
                ),
        )
        .child(
            div()
                .h(px(4.0))
                .w_full()
                .rounded_full()
                .bg(look.track)
                .child(
                    div()
                        .h_full()
                        .w(px(inner * done.clamp(0.0, 1.0)))
                        .rounded_full()
                        .bg(look.fg),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(ui::text(clock(np.position_s()), 10.5, look.dim))
                .child(
                    div()
                        .flex()
                        .gap(px(10.0))
                        .child(button(
                            "panel-prev",
                            "media-previous",
                            Control::Previous,
                            look,
                        ))
                        .child(button(
                            "panel-play",
                            play_glyph(np),
                            Control::PlayPause,
                            look,
                        ))
                        .child(button("panel-next", "media-next", Control::Next, look)),
                )
                .child(ui::text(clock(np.duration_s), 10.5, look.dim)),
        )
}

/// The closed and open sizes of the body (without the shoulders).
fn sizes(shows: &Shows) -> ((f32, f32), (f32, f32)) {
    match shows {
        Shows::Usage(u) => {
            let apps = usize::from(u.claude.is_some()) + usize::from(u.codex.is_some());
            let closed = 90.0 * apps as f32 + 50.0;
            let unknown = u.claude.as_ref().is_some_and(|c| c.limits.is_none());
            let open = HEIGHT + 40.0 + 64.0 * apps as f32 + if unknown { 30.0 } else { 0.0 };
            ((closed, HEIGHT), (OPEN_WIDTH - 2.0 * SHOULDER, open))
        }
        Shows::Playing(_) => (
            (300.0, HEIGHT),
            (OPEN_WIDTH - 2.0 * SHOULDER, HEIGHT + 140.0),
        ),
    }
}

/// The drop's size at `open` (0..1), shoulders included.
pub(crate) fn size(shows: &Shows, open: f32) -> (f32, f32) {
    let ((cw, ch), (ow, oh)) = sizes(shows);
    let at = |a: f32, b: f32| a + (b - a) * open;
    (at(cw, ow) + 2.0 * SHOULDER, at(ch, oh))
}

impl View {
    /// The drop, `open` of the way to its panel, in the middle of a screen
    /// `width` wide.
    pub(crate) fn drop_view(
        &self,
        shows: &Shows,
        theme: BarTheme,
        open: f32,
        width: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (w, h) = size(shows, open);
        let look = look(theme, open);
        // The panel's content, once there is room for it.
        let content = ((open - 0.45) / 0.45).clamp(0.0, 1.0);
        let head = match shows {
            Shows::Usage(u) => usage_head(u, &look).into_any_element(),
            Shows::Playing(np) => playing_head(np, &look).into_any_element(),
        };
        let panel = (content > 0.0).then(|| {
            div()
                .absolute()
                .top(px(HEIGHT + 4.0))
                .left(px(SHOULDER + 14.0))
                .w(px(OPEN_WIDTH - 2.0 * SHOULDER - 28.0))
                .opacity(content)
                .child(match shows {
                    Shows::Usage(u) => usage_panel(u, &look).into_any_element(),
                    Shows::Playing(np) => playing_panel(np, &look).into_any_element(),
                })
        });
        div()
            .id("menu-bar-drop")
            .absolute()
            .top_0()
            .left(px((width - w) / 2.0))
            .w(px(w))
            .h(px(h))
            .overflow_hidden()
            .child(shape(look.fill, look.stroke, 16.0 + 6.0 * open))
            .child(
                div()
                    .w_full()
                    .h(px(HEIGHT))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(head),
            )
            .children(panel)
            .on_mouse_move(cx.listener(|bar, _, window, cx| bar.hover_drop(window, cx)))
            .into_any_element()
    }
}
