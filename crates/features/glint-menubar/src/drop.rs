// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The drop in the middle of the bar: a tab hanging from the screen's top
//! edge with the widgets chosen to be quickly visible, which opens into a
//! panel with the drop's cards under the pointer. Both lists are reordered by
//! dragging; the right click has the rest (`drop/menu.rs`).

mod cards;
mod layout;
pub(crate) mod list;
pub(crate) mod menu;
mod timer;

use std::sync::Arc;
use std::time::Instant;

use glint_controls::radios::{self, Radios};
use glint_controls::{self as controls, Controls, bluetooth};
use glint_geometry::corner;
use glint_i18n::pick;
use glint_media::audio;
use glint_media::playback::{self, NowPlaying};
use glint_online::ai_usage::{self, Usage, Window as Limit};
use glint_online::weather::{self, Forecast};
use glint_platform::time::{local_of, unix_ms};
use glint_settings::{BarTheme, DockSettings, DropWidget};
use glint_system::hardware;
use glint_ui::{self as ui, Theme, motion, zpx};
use gpui::{
    AnyElement, AppContext as _, Context, Div, Hsla, InteractiveElement, IntoElement, MouseButton,
    MouseDownEvent, ParentElement, PathBuilder, Render, Stateful, StatefulInteractiveElement,
    Styled, Window, canvas, div, point, px, rgb,
};

use crate::{HEIGHT, View};

pub(crate) use timer::Timer;

/// A widget's name, as the menus and the gallery say it.
pub fn widget_name(widget: DropWidget) -> &'static str {
    cards::name(widget)
}

/// The curve of the shoulders, where the drop leaves the edge.
pub(crate) const SHOULDER: f32 = 14.0;
/// The room between two lines of the closed drop.
const BETWEEN: f32 = 14.0;
/// The widest the closed drop gets: what does not fit is not shown.
const CLOSED_MAX: f32 = 600.0;
/// The row of "Add widgets", on an empty drop.
const FOOT: f32 = 34.0;
/// Under the cards.
const UNDER: f32 = 12.0;

/// Where a widget is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Zone {
    /// The open drop's cards.
    Panel,
    /// The closed drop's lines.
    Quick,
}

/// A widget being dragged, and from where.
#[derive(Clone, Copy)]
pub(crate) struct Moved {
    pub widget: DropWidget,
    pub from: Zone,
}

/// What follows the pointer while it is dragged.
struct Ghost(DropWidget);

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(10.0))
            .py(px(5.0))
            .rounded_full()
            .bg(gpui::black().opacity(0.8))
            .text_color(gpui::white())
            .text_size(px(12.0))
            .flex()
            .items_center()
            .gap(px(6.0))
            .child(ui::glyph(cards::icon(self.0), 12.0, gpui::white()))
            .child(cards::name(self.0))
    }
}

/// A widget that can be dragged to another place, take one dropped on it, and
/// has its own right-click menu.
fn movable(
    widget: DropWidget,
    zone: Zone,
    child: impl IntoElement,
    cx: &mut Context<View>,
) -> Stateful<Div> {
    let id = match zone {
        Zone::Panel => "drop-card",
        Zone::Quick => "drop-line",
    };
    div()
        .id((id, widget as usize))
        .on_drag(Moved { widget, from: zone }, |moved, _, _, cx| {
            cx.new(|_| Ghost(moved.widget))
        })
        .drag_over::<Moved>(|s, _, _, _| s.opacity(0.55))
        .on_drop(cx.listener(move |bar, moved: &Moved, _, cx| {
            bar.dropped(*moved, Some(widget), zone, cx);
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |bar, e: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                bar.open_context(e.position, Some((widget, zone)), window, cx);
            }),
        )
        .child(child)
}

/// What the chosen widgets have to say, read once for a frame.
pub(crate) struct Data {
    pub usage: Option<Arc<Usage>>,
    pub media: Option<Box<NowPlaying>>,
    pub forecast: Option<Arc<Forecast>>,
    /// A city is chosen for the weather.
    pub weather_placed: bool,
    pub machine: Option<Arc<hardware::Snapshot>>,
    pub controls: Option<Arc<Controls>>,
    pub radios: Option<Arc<Radios>>,
    pub audio: Option<audio::Output>,
    pub bluetooth: Option<Arc<bluetooth::Devices>>,
    pub timer: Timer,
    pub now: Instant,
}

impl Data {
    /// Asking for something keeps its service reading: only what is chosen.
    fn gather(chosen: &[DropWidget], timer: Timer) -> Self {
        let has = |w| chosen.contains(&w);
        let switches = has(DropWidget::Switches);
        let system = has(DropWidget::System);
        let weather = has(DropWidget::Weather);
        Self {
            usage: has(DropWidget::Ai)
                .then(ai_usage::usage)
                .flatten()
                .filter(|u| u.claude.is_some() || u.codex.is_some()),
            media: has(DropWidget::Music)
                .then(playback::media)
                .flatten()
                .and_then(|m| m.playing.clone())
                .map(Box::new),
            forecast: weather.then(weather::forecast).flatten(),
            weather_placed: weather && weather::configured(),
            machine: system.then(hardware::snapshot).flatten(),
            controls: switches.then(controls::controls).flatten(),
            radios: switches.then(radios::state).flatten(),
            audio: switches.then(audio::output).flatten(),
            bluetooth: system.then(bluetooth::devices).flatten(),
            timer,
            now: Instant::now(),
        }
    }
}

/// What the drop shows now.
pub(crate) struct Shows {
    data: Data,
    /// The cards of the open drop, in order.
    widgets: Vec<DropWidget>,
    /// The lines of the closed one, in order.
    quick: Vec<DropWidget>,
    /// The most its panel may take, px; past that, it scrolls.
    room: f32,
}

impl Shows {
    pub fn new(widgets: &[DropWidget], quick: &[DropWidget], timer: Timer, room: f32) -> Self {
        let both: Vec<_> = widgets.iter().chain(quick).copied().collect();
        Self {
            data: Data::gather(&both, timer),
            widgets: widgets.to_vec(),
            quick: quick.to_vec(),
            room,
        }
    }

    /// The closed drop's lines and their widths.
    fn lines(&self) -> Vec<(DropWidget, f32)> {
        let said: Vec<_> = self
            .quick
            .iter()
            .copied()
            .filter(|w| cards::compact_width(*w, &self.data, false).is_some())
            .collect();
        let alone = said.len() == 1;
        // What does not fit across the drop waits for room.
        let mut taken = 0.0;
        said.into_iter()
            .filter_map(|w| Some((w, cards::compact_width(w, &self.data, alone)?)))
            .take_while(|(_, width)| {
                taken += width + BETWEEN;
                taken <= CLOSED_MAX - BETWEEN
            })
            .collect()
    }

    /// The open drop's cards and their heights.
    fn cards(&self) -> Vec<(DropWidget, f32)> {
        self.widgets
            .iter()
            .filter_map(|&w| Some((w, cards::card_height(w, &self.data)?)))
            .collect()
    }

    /// The panel's height, before the room limits it.
    fn panel(&self) -> f32 {
        let cards = self.cards();
        if cards.is_empty() {
            return FOOT;
        }
        layout::arrange(&cards).1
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

/// `glass`: the dock's theme, which the Glass drop wears over the same glass.
pub(crate) fn look(theme: BarTheme, open: f32, glass: &Theme) -> Look {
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
        // Closed, the dock's bar; open, the dock's panels.
        BarTheme::Glass => {
            let panel = if glass.pill.a > 0.9 {
                glass.pill
            } else {
                glass.tint
            };
            let mix = |a: f32, b: f32| a + (b - a) * open;
            Look {
                fill: Hsla {
                    h: panel.h,
                    s: panel.s,
                    l: mix(glass.pill.l, panel.l),
                    a: mix(glass.pill.a, panel.a),
                },
                stroke: glass.stroke,
                fg: glass.fg,
                dim: glass.dim,
                track: glass.strong,
                hover: glass.hover,
            }
        }
        BarTheme::Transparent => Look {
            fill: rgba(0x0b0d12, 0.82 * open),
            stroke: rgba(0xffffff, 0.08 * open),
            ..dark
        },
    }
}

/// What the drop wears: over a glass bar, a transparent drop is of the same
/// glass, as anything else would show a seam at the bar's edge.
pub(crate) fn worn(drop: BarTheme, bar: BarTheme) -> BarTheme {
    match (drop, bar) {
        (BarTheme::Transparent, BarTheme::Glass) => BarTheme::Glass,
        _ => drop,
    }
}

/// The drop's colours over the bar's ground. A transparent drop on a dark or
/// white bar takes its colours, and its ground comes as it opens.
pub(crate) fn drop_look(drop: BarTheme, bar: BarTheme, open: f32, glass: &Theme) -> Look {
    match (worn(drop, bar), bar) {
        (BarTheme::Transparent, BarTheme::Dark | BarTheme::White) => {
            let mut l = look(bar, open, glass);
            l.fill.a *= open;
            l.stroke.a *= open;
            l
        }
        (theme, _) => look(theme, open, glass),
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

/// The bottom corners' radius at `open`, for a `w` x `h` drop.
pub(crate) fn radius(open: f32, w: f32, h: f32) -> f32 {
    corner::radius(16.0 + 6.0 * open, w - 2.0 * SHOULDER, h)
}

/// The drop's outline, the same as the glass under it: quarter circles out of
/// the top edge, continuous corners below.
fn shape(fill: Hsla, stroke: Hsla, r: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, window: &mut Window, _| {
            let (x, y) = (f32::from(b.origin.x), f32::from(b.origin.y));
            let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
            let s = SHOULDER;
            let (left, right, bottom) = (x + s, x + w - s, y + h);
            // A quarter circle as a cubic.
            let k = s * 0.552;
            let at = |x: f32, y: f32| point(px(x), px(y));
            // A corner of the body: from its side (u) round to its bottom (v).
            let draw = |mut p: PathBuilder, color: Hsla, window: &mut Window| {
                p.move_to(at(x, y));
                p.cubic_bezier_to(at(left, y + s), at(x + k, y), at(left, y + s - k));
                let bl = |(u, v): (f32, f32)| at(left + v * r, bottom - u * r);
                p.line_to(bl(corner::CUBICS[0][0]));
                for c in &corner::CUBICS {
                    p.cubic_bezier_to(bl(c[3]), bl(c[1]), bl(c[2]));
                }
                let br = |(u, v): (f32, f32)| at(right - u * r, bottom - v * r);
                p.line_to(br(corner::CUBICS[0][0]));
                for c in &corner::CUBICS {
                    p.cubic_bezier_to(br(c[3]), br(c[1]), br(c[2]));
                }
                p.line_to(at(right, y + s));
                p.cubic_bezier_to(at(x + w, y), at(right, y + s - k), at(x + w - k, y));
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

/// What stands before an app's figures: Claude's logo, Codex's colour.
#[derive(Clone, Copy)]
enum Mark {
    Claude,
    Codex,
}

impl Mark {
    fn color(self) -> Hsla {
        let hex = match self {
            Self::Claude => CLAUDE,
            Self::Codex => CODEX,
        };
        rgba(hex, 1.0)
    }

    /// `dot`: the size of Codex's dot; the logo is drawn a bit larger.
    fn view(self, dot: f32) -> AnyElement {
        match self {
            Self::Claude => ui::glyph("claude", dot + 5.0, self.color()).into_any_element(),
            Self::Codex => div()
                .size(zpx(dot))
                .rounded_full()
                .bg(self.color())
                .into_any_element(),
        }
    }
}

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
    mark: Mark,
    five: Option<Limit>,
    week: Option<Limit>,
    look: &Look,
) -> impl IntoElement {
    let used = five.as_ref().map_or(0.0, |l| l.used.clamp(0.0, 1.0));
    let color = mark.color();
    let resets = |l: Option<&Limit>| {
        l.and_then(|l| l.resets_at).map_or(String::new(), |at| {
            format!("{} {}", pick("Resets", "Remise à zéro"), when(at))
        })
    };
    div()
        .flex()
        .flex_col()
        .gap(zpx(6.0))
        .py(zpx(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(zpx(8.0))
                        .child(mark.view(9.0))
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
                .h(zpx(4.0))
                .w_full()
                .rounded_full()
                .bg(look.track)
                .child(
                    motion::glide((name, 0usize), used, motion::SOFT, move |used| {
                        div()
                            .h_full()
                            .w(zpx((layout::INNER - 16.0) * used))
                            .rounded_full()
                            .bg(color)
                    })
                    .gauge(),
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
    let part = |mark: Mark, limit: Option<Limit>| {
        let used = limit.as_ref().map_or(0.0, |l| l.used);
        div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .child(mark.view(8.0))
            .child(ui::strong(percent(limit.as_ref()), 12.5, look.fg))
            .child({
                let (color, track) = (mark.color(), look.track);
                motion::glide(
                    ("drop-ring", color.h.to_bits() as usize),
                    used,
                    motion::SOFT,
                    move |used| ring(used, color, track),
                )
                .gauge()
            })
    };
    div()
        .flex()
        .items_center()
        .gap(px(14.0))
        .children(u.claude.as_ref().map(|_| part(Mark::Claude, claude(u))))
        .children(u.codex.as_ref().map(|_| part(Mark::Codex, codex(u))))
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
                .pb(zpx(4.0))
                .border_b_1()
                .border_color(look.track)
                .child(ui::strong(pick("AI usage", "Usage IA"), 13.0, look.fg))
                .child(ui::text(updated, 11.0, look.dim)),
        )
        .children(
            u.claude
                .as_ref()
                .map(|_| usage_row("Claude Code", Mark::Claude, claude(u), week, look)),
        )
        .children(
            u.codex
                .as_ref()
                .map(|_| usage_row("Codex", Mark::Codex, codex(u), codex_week(u), look)),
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
        .size(zpx(size))
        .flex_none()
        .rounded(zpx(size / 5.0))
        .bg(look.track)
        .children(
            np.artwork
                .clone()
                .map(|art| ui::photo(ui::Photo::Bytes(art), ui::Fit::Cover, size / 5.0)),
        )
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
        .max_w(zpx(width))
        .whitespace_nowrap()
        .overflow_hidden()
        .text_ellipsis()
}

/// The closed and open sizes of the body (without the shoulders).
fn sizes(shows: &Shows) -> ((f32, f32), (f32, f32)) {
    let lines = shows.lines();
    let closed = if lines.is_empty() {
        44.0
    } else {
        lines.iter().map(|l| l.1).sum::<f32>() + BETWEEN * (lines.len() - 1) as f32 + 28.0
    };
    let open = HEIGHT + 4.0 + shows.panel().min(shows.room) + UNDER;
    // Opening never narrows it.
    ((closed, HEIGHT), (layout::BODY.max(closed), open))
}

/// The drop's size at `open` (0..1), shoulders included.
pub(crate) fn size(shows: &Shows, open: f32) -> (f32, f32) {
    let ((cw, ch), (ow, oh)) = sizes(shows);
    let at = |a: f32, b: f32| a + (b - a) * open;
    (at(cw, ow) + 2.0 * SHOULDER, at(ch, oh))
}

/// The cards where the layout puts them.
fn panel(shows: &Shows, look: &Look, accent: Hsla, cx: &mut Context<View>) -> AnyElement {
    let wanted = shows.cards();
    if wanted.is_empty() {
        let hover = look.hover;
        return div()
            .w(zpx(layout::INNER))
            .h(zpx(FOOT))
            .flex()
            .justify_center()
            .items_center()
            .child(
                div()
                    .id("drop-add-widget")
                    .h(zpx(26.0))
                    .px(zpx(12.0))
                    .flex()
                    .items_center()
                    .gap(zpx(6.0))
                    .rounded_full()
                    .border(px(1.0))
                    .border_color(look.track)
                    .child(ui::glyph("plus", 11.0, look.fg))
                    .child(ui::strong(
                        pick("Add widgets…", "Ajouter des widgets…"),
                        11.5,
                        look.fg,
                    ))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(|bar, _, _, cx| bar.open_gallery(cx))),
            )
            .into_any_element();
    }
    let (placed, height) = layout::arrange(&wanted);
    let act = Some(cx.weak_entity());
    let cards: Vec<_> = placed
        .into_iter()
        .map(|at| {
            let card = cards::card(at.widget, at.h, &shows.data, look, accent, &act);
            movable(at.widget, Zone::Panel, card, cx)
                .absolute()
                .left(zpx(at.x))
                .top(zpx(at.y))
        })
        .collect();
    div()
        .relative()
        .w(zpx(layout::INNER))
        .h(zpx(height))
        .children(cards)
        .into_any_element()
}

/// A widget's card as it would show now, on the drop's colours: for a
/// gallery, where it only shows.
pub(crate) fn preview(widget: DropWidget, v: &DockSettings) -> AnyElement {
    let theme = Theme::new(v, false);
    let look = drop_look(v.menu_bar_theme, v.menu_bar_background, 1.0, &theme);
    let data = Data::gather(&[widget], Timer::Idle);
    let content = match cards::card_height(widget, &data) {
        Some(h) => cards::card(widget, h, &data, &look, theme.accent, &None),
        None => cards::placeholder(widget, &look),
    };
    div()
        .p(px(layout::GAP))
        // Concentric with the card's corner.
        .rounded(px(2.0 * layout::GAP + 2.0))
        .bg(look.fill)
        .text_color(look.fg)
        .child(content)
        .into_any_element()
}

impl View {
    /// The drop, `open` of the way to its panel, in the middle of a screen
    /// `width` wide.
    pub(crate) fn drop_view(
        &self,
        shows: &Shows,
        theme: BarTheme,
        bar: BarTheme,
        glass: &Theme,
        open: f32,
        width: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (w, h) = size(shows, open);
        let look = drop_look(theme, bar, open, glass);
        // The panel's content is there as the drop opens, at the drop's scale.
        let content = (open * 4.0).clamp(0.0, 1.0);
        let ((closed, _), (full, _)) = sizes(shows);
        let k = ((closed + (full - closed) * open) / full).clamp(0.4, 1.0);
        let lines = shows.lines();
        let alone = lines.len() == 1;
        let act = Some(cx.weak_entity());
        let head: Vec<AnyElement> = if lines.is_empty() {
            vec![ui::glyph("plus", 12.0, look.dim).into_any_element()]
        } else {
            lines
                .into_iter()
                .map(|(widget, _)| {
                    let line =
                        cards::compact(widget, &shows.data, alone, &look, glass.accent, &act);
                    movable(widget, Zone::Quick, line, cx).into_any_element()
                })
                .collect()
        };
        let body = (content > 0.0).then(|| {
            ui::zoom(k, || {
                div()
                    .id("drop-body")
                    .absolute()
                    .top(px(HEIGHT + 4.0 * k))
                    .left(px(w / 2.0) - zpx(layout::INNER / 2.0))
                    .w(zpx(layout::INNER))
                    .h(zpx(shows.panel().min(shows.room)))
                    .overflow_y_scroll()
                    .opacity(content)
                    // A line dragged down here joins the cards.
                    .on_drop(cx.listener(|bar, moved: &Moved, _, cx| {
                        bar.dropped(*moved, None, Zone::Panel, cx);
                    }))
                    .child(panel(shows, &look, glass.accent, cx))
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
            .child(shape(look.fill, look.stroke, radius(open, w, h)))
            .child(
                div()
                    .id("drop-head")
                    .w_full()
                    .h(px(HEIGHT))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(BETWEEN))
                    // A card dragged up here becomes quickly visible.
                    .on_drop(cx.listener(|bar, moved: &Moved, _, cx| {
                        bar.dropped(*moved, None, Zone::Quick, cx);
                    }))
                    .children(head),
            )
            .children(body)
            .on_mouse_move(cx.listener(|bar, _, window, cx| bar.hover_drop(window, cx)))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|bar, e: &MouseDownEvent, window, cx| {
                    bar.open_context(e.position, None, window, cx);
                }),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_transparent_drop_goes_with_the_bar() {
        let th = Theme::new(&Default::default(), false);
        assert_eq!(
            worn(BarTheme::Transparent, BarTheme::Glass),
            BarTheme::Glass
        );
        // On a white bar: no ground closed, and text one can read.
        let l = drop_look(BarTheme::Transparent, BarTheme::White, 0.0, &th);
        assert_eq!(l.fill.a, 0.0);
        assert_eq!(l.fg, look(BarTheme::White, 0.0, &th).fg);
        // A drop with a theme of its own keeps it.
        let dark = drop_look(BarTheme::Dark, BarTheme::White, 0.0, &th);
        assert_eq!(dark.fg, look(BarTheme::Dark, 0.0, &th).fg);
    }
}
