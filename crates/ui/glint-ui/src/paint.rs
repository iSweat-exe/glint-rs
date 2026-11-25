// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Continuous-corner shapes for GPUI: its `rounded` corners are quarter
//! circles, so the dock paints its tints, strokes and highlights as paths
//! from `corner::outline` instead (the same curve the glass uses).

use gpui::{
    App, Bounds, Hsla, IntoElement, PathBuilder, Pixels, Styled, Window, canvas, point, px,
};

use glint_geometry::corner::{self, Cmd};

/// Fills its parent (absolute, full size) with a continuous-corner shape of
/// radius `r`: `fill`, then a 1 px `stroke` inside the edge (a CSS border).
/// Put it first in the parent, so the content draws over it.
pub fn continuous(r: f32, fill: Hsla, stroke: Option<Hsla>) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b: Bounds<Pixels>, _, window: &mut Window, _: &mut App| {
            let (x, y) = (f32::from(b.origin.x), f32::from(b.origin.y));
            let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
            if fill.a > 0.0 {
                paint(window, PathBuilder::fill(), (x, y, w, h, r), fill);
            }
            if let Some(stroke) = stroke
                && w > 1.0
                && h > 1.0
            {
                let inset = (x + 0.5, y + 0.5, w - 1.0, h - 1.0, (r - 0.5).max(0.0));
                paint(window, PathBuilder::stroke(px(1.0)), inset, stroke);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

fn paint(
    window: &mut Window,
    mut b: PathBuilder,
    (x, y, w, h, r): (f32, f32, f32, f32, f32),
    color: Hsla,
) {
    let pt = |(px_, py_): (f32, f32)| point(px(px_), px(py_));
    for c in corner::outline(x, y, w, h, r) {
        match c {
            Cmd::Move(p) => b.move_to(pt(p)),
            Cmd::Line(p) => b.line_to(pt(p)),
            Cmd::Cubic(c1, c2, to) => b.cubic_bezier_to(pt(to), pt(c1), pt(c2)),
            Cmd::Close => b.close(),
        }
    }
    match b.build() {
        Ok(path) => window.paint_path(path, color),
        Err(e) => log::debug!("paint: path: {e}"),
    }
}
