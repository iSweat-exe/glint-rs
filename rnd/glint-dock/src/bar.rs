//! What the bar shows, left to right: the wallpaper, the apps, a separator,
//! widgets, and the tray chevron. Widgets are mocks of the Tauri ones at
//! their default size (their CSS, sample data from the backend); each opens
//! its panel. The dock (dock.rs) places the bar, highlights and clicks.
//!
//! Metrics (tokens.ts): a widget is N units of 64 px with 8 px between
//! (`N*64 + (N-1)*8`) on a `surface` tile (radius 18); apps sit in 52 px
//! slots with 46 px icons; the separator slot is 8 px; the bar is 80 px tall
//! with 26 px corners.

use std::f32::consts::PI;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Bounds, Entity, FontWeight, IntoElement, ParentElement, PathBuilder, Pixels,
    Styled, canvas, div, linear_color_stop, linear_gradient, point, px, relative, rgb,
};

use crate::backend::{ai_usage, apps, audio, media, screen_time, wallpaper};
use crate::panels::PanelKind;
use crate::strings::t;
use crate::ui::{self, Theme};
use crate::widgets::clock::Clock;
use crate::{paint, panels};

pub const UNIT: f32 = 64.0;
pub const GAP: f32 = 8.0;
pub const PAD: f32 = 8.0;
pub const APP_SLOT: f32 = 52.0;
pub const APP_ICON: f32 = 46.0;
pub const HEIGHT: f32 = 80.0;
pub const RADIUS: f32 = 26.0;
/// A widget's tile (`--r-item`).
pub const ITEM_R: f32 = 18.0;
/// DockItemView.tsx `SEPARATOR_WIDTH`.
const SEPARATOR: f32 = 8.0;
/// The Claude app, whose icon the usage widget shows (AiLogo.tsx).
pub const CLAUDE_APP: &str = "shell:AppsFolder\\Claude_pzs8sxrjxfjjc!Claude";

/// The bar's widgets, at their manifest's default size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Widget {
    /// claude-usage (large): the 5-hour session.
    Session,
    /// claude-cost (small): today's cost.
    Cost,
    /// screen-time "App Usage" (large).
    Usage,
    /// today (large): the date, the time, the weather.
    Today,
    /// audio-output (small): the volume ring.
    Audio,
    /// now-playing (extra large).
    Media,
}

impl Widget {
    pub const BAR: [Widget; 6] = [
        Widget::Session,
        Widget::Cost,
        Widget::Usage,
        Widget::Today,
        Widget::Audio,
        Widget::Media,
    ];

    fn units(self) -> u32 {
        match self {
            Widget::Cost | Widget::Audio => 1,
            Widget::Session | Widget::Usage | Widget::Today => 3,
            Widget::Media => 5,
        }
    }

    pub fn width(self) -> f32 {
        width(self.units())
    }

    pub fn panel(self) -> PanelKind {
        match self {
            Widget::Session | Widget::Cost => PanelKind::Ai,
            Widget::Usage => PanelKind::ScreenTime,
            Widget::Today => PanelKind::Clock,
            Widget::Audio => PanelKind::Audio,
            Widget::Media => PanelKind::Media,
        }
    }

    /// Widgets with settings show the gear in the edit mode.
    pub fn has_settings(self) -> bool {
        matches!(self, Widget::Today | Widget::Session | Widget::Media)
    }
}

/// `widthForUnits`.
pub fn width(units: u32) -> f32 {
    let n = units as f32;
    n * UNIT + (n - 1.0) * GAP
}

/// Something of the bar that opens or does something (its anchor and hover).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Item {
    Wallpaper,
    App(usize),
    Widget(Widget),
    Tray,
}

/// The apps in the bar: pinned, then running ones not pinned.
pub fn bar_apps() -> Vec<apps::App> {
    let mut v = apps::pinned();
    v.extend(apps::running_unpinned());
    v
}

pub fn separator_width() -> f32 {
    SEPARATOR
}

pub fn tray_width() -> f32 {
    UNIT
}

/// The `surface` class: tile, 0.5 px stroke (global.css).
pub fn surface(th: &Theme) -> impl IntoElement {
    paint::continuous(ITEM_R, th.surface, Some(th.surface_stroke))
}

/// The wallpaper widget: the picture in use, edge to edge in its tile.
pub fn wallpaper() -> AnyElement {
    let pics = wallpaper::gallery();
    let current = wallpaper::current();
    let (a, b) = pics
        .iter()
        .find(|p| p.index == current)
        .map_or((0x444444, 0x888888), |p| p.colors);
    div()
        .size(px(UNIT))
        .rounded(px(ITEM_R))
        .bg(linear_gradient(
            150.0,
            linear_color_stop(rgb(a), 0.0),
            linear_color_stop(rgb(b), 1.0),
        ))
        .into_any_element()
}

/// An app's slot (AppIcon.module.css): the 46 px lens 4 px above the
/// bottom of the 64 px item, the running dot (4 px) 1 px from the bottom.
pub fn app(a: &apps::App, th: &Theme) -> AnyElement {
    div()
        .relative()
        .w(px(APP_SLOT))
        .h(px(UNIT))
        .flex()
        .items_end()
        .justify_center()
        .pb(px(9.0))
        .child(ui::app_tile(&a.path, &a.name, APP_ICON))
        .child(
            div()
                .absolute()
                .bottom(px(1.0))
                .left(px(APP_SLOT / 2.0 - 2.0))
                .size(px(4.0))
                .rounded_full()
                .bg(if a.running { th.dot } else { gpui::transparent_black() }),
        )
        .into_any_element()
}

/// The separator item: 1.5 px, 56 % of the item's height.
pub fn separator(th: &Theme) -> AnyElement {
    div()
        .w(px(SEPARATOR))
        .h(px(UNIT))
        .flex()
        .items_center()
        .justify_center()
        .child(div().w(px(1.5)).h(px(UNIT * 0.56)).rounded(px(1.0)).bg(th.line))
        .into_any_element()
}

/// The tray widget: its chevron (20 px, stroke 2), secondary, on its tile.
pub fn chevron(th: &Theme) -> AnyElement {
    div()
        .relative()
        .size(px(UNIT))
        .flex()
        .items_center()
        .justify_center()
        .child(surface(th))
        .child(ui::glyph("tray-chevron", 20.0, th.dim))
        .into_any_element()
}

/// A widget's face in the bar, over its `surface` tile.
pub fn widget(w: Widget, th: &Theme, clock: &Entity<Clock>) -> AnyElement {
    let base = div()
        .relative()
        .w(px(w.width()))
        .h(px(UNIT))
        .flex()
        .items_center()
        .overflow_hidden()
        .child(surface(th));
    match w {
        // usage.module.css, compact: logo 46, label 11/700, detail 9/500,
        // value 15.5/750, bar 6 px.
        Widget::Session => {
            let u = ai_usage::claude();
            let bar = if u.five_hour >= 0.9 {
                th.red
            } else if u.five_hour >= 0.75 {
                th.orange
            } else {
                th.green
            };
            base.pl(px(9.0))
                .pr(px(13.0))
                .gap(px(12.0))
                .child(
                    div()
                        .rounded(px(12.0))
                        .overflow_hidden()
                        .child(ui::app_tile(CLAUDE_APP, "Claude", APP_ICON)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(3.0))
                        .child(
                            div()
                                .flex()
                                .items_baseline()
                                .justify_between()
                                .child(ui::text("Session", 11.0, th.fg).font_weight(FontWeight::BOLD))
                                .child(
                                    ui::text(panels::duration(u.five_hour_resets_min), 9.0, th.dim)
                                        .font_weight(FontWeight::MEDIUM),
                                ),
                        )
                        .child(
                            ui::text(format!("{:.0}%", u.five_hour * 100.0), 15.5, th.fg)
                                .font_weight(FontWeight(750.0)),
                        )
                        .child(
                            div().h(px(6.0)).rounded(px(3.0)).bg(th.strong).child(
                                div()
                                    .h_full()
                                    .w(relative(u.five_hour.clamp(0.0, 1.0)))
                                    .rounded(px(3.0))
                                    .bg(bar),
                            ),
                        ),
                )
                .into_any_element()
        }
        // claude-cost, small: label, value 15/800, the month.
        Widget::Cost => {
            let u = ai_usage::claude();
            base.flex_col()
                .justify_center()
                .gap(px(3.0))
                .child(ui::text(t().common.today, 10.0, th.dim).font_weight(FontWeight::SEMIBOLD))
                .child(
                    ui::text(format!("${:.2}", u.cost_today_usd), 15.0, th.fg)
                        .font_weight(FontWeight::EXTRA_BOLD),
                )
                .child(ui::text(format!("${:.0} mo", u.cost_today_usd * 31.0), 10.0, th.dim))
                .into_any_element()
        }
        // screen-time: watch 24x34, label 12/700, value 23/700, chart.
        Widget::Usage => {
            let day = screen_time::today();
            let max = (*day.hours.iter().max().unwrap_or(&1)).max(1) as f32;
            let accent = th.accent;
            base.pl(px(13.0))
                .pr(px(12.0))
                .gap(px(11.0))
                .child(
                    gpui::img(gpui::SharedString::from("icons/watch.svg"))
                        .w(px(24.0))
                        .h(px(34.0))
                        .flex_none(),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(ui::text(t().app_usage, 12.0, th.dim).font_weight(FontWeight::BOLD))
                        .child(
                            ui::text(panels::duration(day.total_min), 23.0, th.fg)
                                .font_weight(FontWeight::BOLD)
                                .line_height(relative(1.05)),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(40.0))
                        .h(px(30.0))
                        .relative()
                        .flex()
                        .items_end()
                        .gap(px(1.0))
                        .child(div().absolute().bottom_0().left_0().w_full().h(px(1.0)).bg(th.strong))
                        .children(day.hours.iter().map(move |m| {
                            div()
                                .w(px(2.0))
                                .h(relative((*m as f32 / max).max(0.08)))
                                .rounded(px(1.0))
                                .bg(if *m > 0 { accent } else { gpui::transparent_black() })
                        })),
                )
                .into_any_element()
        }
        Widget::Today => base.child(clock.clone()).into_any_element(),
        // audio-output, small: a 44 px ring (stroke 4, sys blue) around the speaker.
        Widget::Audio => base
            .justify_center()
            .child(
                div()
                    .relative()
                    .size(px(44.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(ring(audio::master(), 4.0, th.strong, th.blue))
                    .child(ui::glyph("speaker", 16.0, th.fg)),
            )
            .into_any_element(),
        // now-playing, extra large: art 48 (radius 11), title 12.5/650,
        // subtitle 10.5/500, progress 3 px, the soft play button (32 px).
        Widget::Media => {
            let np = media::now_playing();
            let (title, artist, art, frac, playing) = match &np {
                Some(n) => (
                    n.title.to_string(),
                    n.artist.to_string(),
                    Some(n.artwork),
                    n.position_s as f32 / n.duration_s.max(1) as f32,
                    n.playing,
                ),
                None => (t().p.nothing_playing.to_string(), String::new(), None, 0.0, false),
            };
            base.pl(px(8.0))
                .pr(px(10.0))
                .gap(px(10.0))
                .child(
                    div()
                        .size(px(48.0))
                        .flex_none()
                        .rounded(px(11.0))
                        .map(|d| match art {
                            Some(c) => d.bg(linear_gradient(
                                135.0,
                                linear_color_stop(rgb(c), 0.0),
                                linear_color_stop(gpui::hsla(0.0, 0.0, 0.0, 0.6), 1.0),
                            )),
                            None => d.bg(th.strong),
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            ui::text(title, 12.5, th.fg)
                                .font_weight(FontWeight(650.0))
                                .line_height(relative(1.15))
                                .truncate(),
                        )
                        .child(
                            ui::text(artist, 10.5, th.dim)
                                .font_weight(FontWeight::MEDIUM)
                                .line_height(relative(1.15))
                                .truncate(),
                        )
                        .child(
                            div()
                                .mt(px(5.0))
                                .h(px(3.0))
                                .rounded(px(2.0))
                                .bg(th.strong)
                                .child(div().h_full().w(relative(frac)).rounded(px(2.0)).bg(th.fg)),
                        ),
                )
                .child(
                    div()
                        .size(px(32.0))
                        .flex_none()
                        .rounded_full()
                        .bg(th.hover)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(ui::glyph(if playing { "pause" } else { "play" }, 15.0, th.fg)),
                )
                .into_any_element()
        }
    }
}

/// A progress ring (Ring.tsx): the track, then `frac` of it from the top,
/// clockwise.
fn ring(frac: f32, stroke: f32, track: gpui::Hsla, color: gpui::Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b: Bounds<Pixels>, _, window, _| {
            let c = b.center();
            let r = f32::from(b.size.width.min(b.size.height)) / 2.0 - stroke / 2.0;
            let at = |a: f32| point(c.x + px(r * a.sin()), c.y - px(r * a.cos()));
            let mut arc = |to: f32, color: gpui::Hsla| {
                let mut p = PathBuilder::stroke(px(stroke));
                p.move_to(at(0.0));
                // In halves at most: an arc of 360° is not drawable at once.
                let mut from = 0.0;
                while from < to - 1e-4 {
                    let step = (to - from).min(PI);
                    p.arc_to(point(px(r), px(r)), px(0.0), false, true, at(from + step));
                    from += step;
                }
                if let Ok(path) = p.build() {
                    window.paint_path(path, color);
                }
            };
            arc(2.0 * PI - 1e-3, track);
            if frac > 0.0 {
                arc(2.0 * PI * frac.min(0.9999), color);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
