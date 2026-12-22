// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What the widgets share: tiles, rings,
//! sparklines, bars, buttons, cards.

use std::f32::consts::TAU;

use glint_ui::{self as ui, Theme, motion, zpx};
use gpui::{
    AnyElement, App, Background, Bounds, Canvas, Div, ElementId, Hsla, InteractiveElement,
    IntoElement, ParentElement, PathBuilder, PathStyle, Pixels, Point, Stateful,
    StatefulInteractiveElement, StrokeOptions, Styled, Window, canvas, div, fill,
    linear_color_stop, linear_gradient, point, prelude::FluentBuilder as _, px, relative, rgb,
    size,
};

use crate::face::{Face, claim_press};
use crate::faces::surface;
use crate::metrics::ITEM_R;

/// A widget's tile (`.surface`), its content centred vertically.
pub fn tile(th: &Theme) -> Div {
    div()
        .relative()
        .size_full()
        .flex()
        .items_center()
        .child(surface(th))
}

/// Draws with the coordinates of an SVG of `w` by `h`.
pub struct Pen<'a> {
    o: Point<Pixels>,
    k: f32,
    window: &'a mut Window,
}

impl Pen<'_> {
    fn at(&self, p: (f32, f32)) -> Point<Pixels> {
        point(self.o.x + px(p.0 * self.k), self.o.y + px(p.1 * self.k))
    }

    /// A line through points, with round caps and joins.
    pub fn line(&mut self, points: &[(f32, f32)], width: f32, color: Hsla) {
        self.stroke(points, width, color, true, false);
    }

    pub fn stroke(
        &mut self,
        points: &[(f32, f32)],
        width: f32,
        color: Hsla,
        round: bool,
        closed: bool,
    ) {
        let [first, rest @ ..] = points else { return };
        let cap = if round {
            gpui::LineCap::Round
        } else {
            gpui::LineCap::Butt
        };
        let mut b =
            PathBuilder::stroke(px(width * self.k)).with_style(PathStyle::Stroke(StrokeOptions {
                line_width: width * self.k,
                line_cap: cap,
                line_join: gpui::LineJoin::Round,
                ..StrokeOptions::default()
            }));
        b.move_to(self.at(*first));
        for p in rest {
            b.line_to(self.at(*p));
        }
        if closed {
            b.close();
        }
        self.paint(b, color);
    }

    /// A filled polygon.
    pub fn fill(&mut self, points: &[(f32, f32)], color: impl Into<Background>) {
        let [first, rest @ ..] = points else { return };
        let mut b = PathBuilder::fill();
        b.move_to(self.at(*first));
        for p in rest {
            b.line_to(self.at(*p));
        }
        b.close();
        self.paint(b, color);
    }

    fn paint(&mut self, b: PathBuilder, color: impl Into<Background>) {
        match b.build() {
            Ok(path) => self.window.paint_path(path, color),
            Err(e) => log::debug!("widget: path: {e}"),
        }
    }

    /// A disc.
    pub fn disc(&mut self, (x, y): (f32, f32), r: f32, color: impl Into<Background>) {
        self.rect((x - r, y - r, 2.0 * r, 2.0 * r), r, color);
    }

    /// A rectangle (x, y, width, height) with round corners.
    pub fn rect(
        &mut self,
        (x, y, w, h): (f32, f32, f32, f32),
        r: f32,
        color: impl Into<Background>,
    ) {
        let bounds = Bounds::new(self.at((x, y)), size(px(w * self.k), px(h * self.k)));
        self.window
            .paint_quad(fill(bounds, color).corner_radii(px(r * self.k)));
    }

    /// An arc, from `a0` to `a1` (radians, clockwise from the top).
    pub fn arc(
        &mut self,
        (x, y): (f32, f32),
        r: f32,
        (a0, a1): (f32, f32),
        width: f32,
        color: Hsla,
    ) {
        if a1 <= a0 {
            return;
        }
        let whole = a1 - a0 >= TAU - 1e-3;
        let n = ((a1 - a0) * (r * self.k).max(8.0) / 1.5).ceil().max(2.0) as usize;
        let points: Vec<(f32, f32)> = (0..=n)
            .map(|i| {
                let a = a0 + (a1 - a0) * i as f32 / n as f32;
                (x + r * a.sin(), y - r * a.cos())
            })
            .collect();
        let points = if whole { &points[..n] } else { &points[..] };
        self.stroke(points, width, color, true, whole);
    }
}

/// A drawing of `w` by `h`.
pub fn draw(w: f32, h: f32, f: impl FnOnce(&mut Pen) + 'static) -> Canvas<()> {
    let k = ui::zoomed(1.0);
    canvas(
        |_, _, _| {},
        move |b: Bounds<Pixels>, _, window: &mut Window, _: &mut App| {
            f(&mut Pen {
                o: b.origin,
                k,
                window,
            })
        },
    )
    .flex_none()
    .w(zpx(w))
    .h(zpx(h))
}

/// A drawing over the whole of its parent, given its width and height.
pub fn draw_over(f: impl FnOnce(&mut Pen, f32, f32) + 'static) -> Canvas<()> {
    let k = ui::zoomed(1.0);
    canvas(
        |_, _, _| {},
        move |b: Bounds<Pixels>, _, window: &mut Window, _: &mut App| {
            let (w, h) = (f32::from(b.size.width) / k, f32::from(b.size.height) / k);
            let mut pen = Pen {
                o: b.origin,
                k,
                window,
            };
            f(&mut pen, w, h)
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// A gauge at `frac`, which glides to it in a widget of the dock.
fn gliding<E: IntoElement>(frac: f32, draw: impl FnOnce(f32) -> E + 'static) -> AnyElement {
    match motion::next_id() {
        Some(id) => motion::glide(id, frac, motion::SOFT, draw)
            .gauge()
            .into_any_element(),
        None => draw(frac).into_any_element(),
    }
}

/// A progress ring (Ring.tsx), `frac` 0..1, round caps, its content inside.
pub fn ring(frac: f32, side: f32, stroke: f32, track: Hsla, color: Hsla) -> Div {
    let frac = frac.clamp(0.0, 1.0);
    div()
        .relative()
        .size(zpx(side))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .child(gliding(frac, move |frac| {
            draw(side, side, move |p| {
                let c = (side / 2.0, side / 2.0);
                let r = (side - stroke) / 2.0;
                p.arc(c, r, (0.0, TAU), stroke, track);
                if frac > 0.0 {
                    p.arc(c, r, (0.0, TAU * frac), stroke, color);
                }
            })
            .absolute()
            .top_0()
            .left_0()
        }))
}

/// The line through values (Sparkline.tsx), and the area under it.
pub fn sparkline(values: &[f32], w: f32, h: f32, max: f32, color: Hsla, bare: bool) -> Canvas<()> {
    sparkline_at(values, w, h, max, color, bare, None)
}

/// A sparkline with a marker where the pointer reads it: `hot` is its place
/// across (0..1) and the colour of the marker's ring. The marker slides along
/// the line between samples.
pub fn sparkline_at(
    values: &[f32],
    w: f32,
    h: f32,
    max: f32,
    color: Hsla,
    bare: bool,
    hot: Option<(f32, Hsla)>,
) -> Canvas<()> {
    let values = values.to_vec();
    draw(w, h, move |p| {
        if values.len() < 2 {
            return;
        }
        let step = w / (values.len() - 1) as f32;
        let points: Vec<(f32, f32)> = values
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let y = h - (v.min(max) / max.max(1e-6)) * (h - 2.0) - 1.0;
                (i as f32 * step, y)
            })
            .collect();
        if !bare {
            let mut area = points.clone();
            area.extend([(w, h), (0.0, h)]);
            p.fill(&area, color.opacity(0.14));
        }
        p.line(&points, 1.6, color);
        if let Some((t, ring)) = hot {
            let pos = crate::probe::sample_pos(t, points.len());
            let lo = (pos.floor() as usize).min(points.len() - 2);
            let f = pos - lo as f32;
            let at = (
                points[lo].0 + (points[lo + 1].0 - points[lo].0) * f,
                points[lo].1 + (points[lo + 1].1 - points[lo].1) * f,
            );
            p.stroke(
                &[(at.0, 0.0), (at.0, h)],
                1.0,
                color.opacity(0.35),
                false,
                false,
            );
            p.disc(at, 4.5, ring);
            p.disc(at, 3.0, color);
        }
    })
}

/// A bar filled to `frac` (0..1).
pub fn bar(frac: f32, height: f32, track: Hsla, color: impl Into<Background>) -> Div {
    div()
        .w_full()
        .h(zpx(height))
        .rounded(zpx(height / 2.0))
        .bg(track)
        .overflow_hidden()
        .child(gliding(frac.clamp(0.0, 1.0), {
            let color = color.into();
            move |v| {
                div()
                    .h_full()
                    .w(relative(v))
                    .rounded(zpx(height / 2.0))
                    .bg(color)
            }
        }))
}

/// A gradient down (180deg).
pub fn down(top: impl Into<Hsla>, bottom: impl Into<Hsla>) -> Background {
    linear_gradient(
        180.0,
        linear_color_stop(top, 0.0),
        linear_color_stop(bottom, 1.0),
    )
}

/// A gradient to the right (90deg).
pub fn across(left: impl Into<Hsla>, right: impl Into<Hsla>) -> Background {
    linear_gradient(
        90.0,
        linear_color_stop(left, 0.0),
        linear_color_stop(right, 1.0),
    )
}

pub fn hex(c: u32) -> Hsla {
    rgb(c).into()
}

pub fn white(a: f32) -> Hsla {
    gpui::hsla(0.0, 0.0, 1.0, a)
}

/// A button of a widget: does nothing in the gallery and in the edit mode
/// (a click resizes there).
pub fn press(
    f: &Face,
    id: impl Into<ElementId>,
    el: Div,
    run: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let el = el.id(id);
    if !f.live {
        return el;
    }
    el.active(|s| s.opacity(0.7))
        .on_mouse_down(gpui::MouseButton::Left, |_, _, _| claim_press())
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            run(window, cx);
        })
}

/// A whole tile that is a button.
pub fn press_tile(
    f: &Face,
    el: Div,
    run: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    press(f, "tile", el, run)
}

/// Square widget (IconTile): a round button in the middle of the tile. Wider,
/// the name and a status beside it.
#[allow(clippy::too_many_arguments)]
pub fn icon_tile(
    f: &Face,
    icon: AnyElement,
    label: &str,
    status: Option<String>,
    on: Option<Hsla>,
    run: Option<Box<dyn Fn(&mut Window, &mut App)>>,
) -> AnyElement {
    let th = f.th;
    let strong = th.strong;
    let disc = div()
        .size(zpx(42.0))
        .flex_none()
        .rounded_full()
        .bg(on.unwrap_or(th.hover))
        .flex()
        .items_center()
        .justify_center()
        .child(icon);
    let disc = match run {
        Some(run) => press(f, "disc", disc, run)
            .when(on.is_none() && f.live, |d| d.hover(move |s| s.bg(strong))),
        None => disc.id("disc"),
    };
    let small = f.small();
    tile(th)
        .gap(zpx(10.0))
        .when(small, |d| d.justify_center())
        .when(!small, |d| d.px(zpx(12.0)))
        .child(disc)
        .when(!small, |d| {
            d.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(zpx(3.0))
                    .child(f.cut(label.to_string(), 12.0, 700.0, th.fg))
                    .when_some(status, |d, s| d.child(f.cut(s, 10.0, 500.0, th.dim))),
            )
        })
        .into_any_element()
}

/// The color of an icon on a disc.
pub fn on_disc(on: bool, th: &Theme) -> Hsla {
    if on { gpui::white() } else { th.fg }
}

/// Rounded logo square (LogoSquare).
pub fn logo_at(background: impl Into<Background>, glyph: AnyElement, side: f32, r: f32) -> Div {
    div()
        .size(zpx(side))
        .flex_none()
        .rounded(zpx(r))
        .bg(background.into())
        .flex()
        .items_center()
        .justify_center()
        .child(glyph)
}

/// ▲ 19% in green, ▼ in red (Delta).
pub fn delta(f: &Face, value: f64, size: f32, gap: bool) -> Canvas<()> {
    let up = value >= 0.0;
    let s = format!(
        "{}{}{:.0}%",
        if up { "▲" } else { "▼" },
        if gap { " " } else { "" },
        value.abs()
    );
    f.t(s, size, 700.0, 0.0, if up { f.th.green } else { f.th.red })
}

/// Logo, a big number and a line under it (StatCard).
pub struct Stat<'a> {
    pub logo: Div,
    pub value: String,
    pub delta: Option<f64>,
    pub sub: String,
    pub spark: &'a [f32],
    pub big: bool,
}

pub fn stat(f: &Face, s: Stat) -> AnyElement {
    let th = f.th;
    let (value, sub) = if s.big { (23.0, 11.0) } else { (18.0, 8.5) };
    let max = s.spark.iter().copied().fold(0.0, f32::max) * 1.05;
    tile(th)
        .gap(zpx(9.0))
        .px(zpx(10.0))
        .child(s.logo)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(zpx(3.0))
                .child(
                    div()
                        .flex()
                        .items_end()
                        .gap(zpx(4.0))
                        .child(f.fg(s.value, value, 700.0, -0.02))
                        .when_some(s.delta.filter(|_| !s.big), |d, v| {
                            d.child(div().pb(zpx(1.5)).child(delta(f, v, 8.5, false)))
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(zpx(6.0))
                        .child(f.cut(s.sub, sub, 600.0, th.dim))
                        .when_some(s.delta.filter(|_| s.big), |d, v| {
                            d.child(delta(f, v, sub, true))
                        }),
                ),
        )
        .when(s.spark.len() > 1, |d| {
            d.child(sparkline(s.spark, 44.0, 18.0, max, th.green, true))
        })
        .into_any_element()
}

/// A widget that needs an account or a key first (SetupTile).
pub fn setup(f: &Face, logo: Div, title: &str, hint: &str) -> AnyElement {
    tile(f.th)
        .gap(zpx(9.0))
        .px(zpx(10.0))
        .child(logo)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(zpx(3.0))
                .child(f.cut(title.to_string(), 13.0, 700.0, f.th.fg))
                .child(
                    ui::text(hint.to_string(), 8.5, f.th.dim)
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .line_height(relative(1.25))
                        .text_ellipsis()
                        .line_clamp(2),
                ),
        )
        .into_any_element()
}

/// Dots filling left to right, row by row; under them a label and a
/// percentage (DotGrid).
#[allow(clippy::too_many_arguments)]
pub fn dot_grid(
    f: &Face,
    total: u32,
    lit: u32,
    cols: u32,
    dot: f32,
    gap: f32,
    label: String,
    frac: f64,
) -> AnyElement {
    let th = f.th;
    let rows = total.div_ceil(cols);
    let w = cols as f32 * dot + (cols - 1) as f32 * gap;
    let h = rows as f32 * dot + (rows - 1) as f32 * gap;
    let (off, on) = (th.strong, th.fg);
    tile(th)
        .flex_col()
        .justify_center()
        .gap(zpx(6.0))
        .px(zpx(12.0))
        .child(draw(w, h, move |p| {
            for i in 0..total {
                let x = (i % cols) as f32 * (dot + gap);
                let y = (i / cols) as f32 * (dot + gap);
                let color = if i < lit { on } else { off };
                p.rect((x, y, dot, dot), dot / 2.0, color);
            }
        }))
        .child(
            div()
                .w_full()
                .px(zpx(2.0))
                .flex()
                .items_end()
                .justify_between()
                .child(f.dim(label, 9.0, 600.0))
                .child(f.fg(format!("{:.0}%", (frac * 100.0).floor()), 10.5, 700.0, 0.0)),
        )
        .into_any_element()
}

/// Icon, name, percentage, and a pill slider under them (SliderCard).
pub fn slider_card(
    f: &Face,
    icon: AnyElement,
    title: &str,
    value: Option<f32>,
    color: Hsla,
    set: impl Fn(f32, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let th = f.th;
    let v = value.unwrap_or(0.0).clamp(0.0, 1.0);
    let live = f.live && value.is_some();
    tile(th)
        .flex_col()
        .justify_center()
        .items_start()
        .gap(zpx(7.0))
        .px(zpx(12.0))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap(zpx(6.0))
                .child(icon)
                .child(f.cut(title.to_string(), 12.0, 700.0, th.fg).flex_1())
                .child(f.dim(
                    value.map_or("—".into(), |v| format!("{:.0}%", v * 100.0)),
                    11.0,
                    600.0,
                )),
        )
        .child(slide(
            "slide",
            live,
            div()
                .w_full()
                .h(zpx(17.0))
                .rounded(zpx(9.0))
                .bg(th.strong)
                .overflow_hidden()
                .child(gliding(v, move |v| {
                    div()
                        .h_full()
                        .w(relative(v))
                        .rounded_l(zpx(9.0))
                        .when(v > 0.95, |d| d.rounded(zpx(9.0)))
                        .bg(color)
                })),
            set,
        ))
        .into_any_element()
}

/// Drags over a track: where the cursor is, 0..1.
pub fn slide(
    id: &'static str,
    live: bool,
    track: Div,
    set: impl Fn(f32, &mut Window, &mut App) + 'static,
) -> AnyElement {
    use std::cell::Cell;
    use std::rc::Rc;
    if !live {
        return track.into_any_element();
    }
    let set = Rc::new(set);
    let place = Rc::new(Cell::new(Bounds::<Pixels>::default()));
    let at = {
        let place = place.clone();
        move |x: Pixels| {
            let b = place.get();
            ((x - b.origin.x) / b.size.width.max(px(1.0))).clamp(0.0, 1.0)
        }
    };
    let (down, held) = (set.clone(), at.clone());
    track
        .id(id)
        .relative()
        .child(
            canvas(move |b, _, _| place.set(b), |_, _, _, _| {})
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
        )
        .on_mouse_down(gpui::MouseButton::Left, move |e, window, cx| {
            cx.stop_propagation();
            down(held(e.position.x), window, cx);
        })
        .on_mouse_move(move |e, window, cx| {
            if e.dragging() {
                set(at(e.position.x), window, cx);
            }
        })
        .on_click(|_, _, cx| cx.stop_propagation())
        .into_any_element()
}

/// The sky all weather widgets sit on, white text.
pub fn rounded_card(background: impl Into<Background>) -> Div {
    div()
        .relative()
        .size_full()
        .flex()
        .overflow_hidden()
        .rounded(zpx(ITEM_R))
        .bg(background.into())
}
