// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The bar's own ground, across the screen: dark, white, glass or none.

use glint_geometry::corner;
use gpui::{
    AnyElement, Hsla, IntoElement, PathBuilder, Styled, Window, canvas, fill, point, px, size,
};

use crate::HEIGHT;
use crate::drop::SHOULDER;

/// The drop's shape, cut out of the ground: left of its window, its size and
/// the radius of its bottom corners.
#[derive(Clone, Copy)]
pub(crate) struct Hole {
    pub x: f32,
    pub w: f32,
    pub h: f32,
    pub r: f32,
}

/// The ground in `color`, with a line under it in `line`. `hole`: where a
/// see-through drop hangs, which is not to be tinted twice.
pub(crate) fn ground(color: Hsla, line: Hsla, hole: Option<Hole>) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |b, _, window: &mut Window, _| {
            let (x, y) = (f32::from(b.origin.x), f32::from(b.origin.y));
            let width = f32::from(b.size.width);
            let at = |px_x: f32, px_y: f32| point(px(x + px_x), px(y + px_y));
            let rule = |from: f32, to: f32, window: &mut Window| {
                if line.a > 0.0 && to > from {
                    let area =
                        gpui::Bounds::new(at(from, HEIGHT - 1.0), size(px(to - from), px(1.0)));
                    window.paint_quad(fill(area, line));
                }
            };
            let Some(hole) = hole else {
                window.paint_quad(fill(b, color));
                rule(0.0, width, window);
                return;
            };
            // Left of the drop, then right of it, each along its side.
            for left in [true, false] {
                // `u` runs from the screen's edge on that side.
                let edge = |u: f32, v: f32| at(if left { u } else { width - u }, v);
                let start = if left {
                    hole.x
                } else {
                    width - hole.x - hole.w
                };
                let s = SHOULDER;
                let k = s * 0.552;
                let side = start + s;
                let mut p = PathBuilder::fill();
                p.move_to(edge(0.0, 0.0));
                p.line_to(edge(start, 0.0));
                p.cubic_bezier_to(edge(side, s), edge(start + k, 0.0), edge(side, s - k));
                if hole.h <= HEIGHT + 0.5 {
                    // The closed drop ends inside the bar: round its corner.
                    let corner = |(u, v): (f32, f32)| edge(side + v * hole.r, hole.h - u * hole.r);
                    p.line_to(corner(corner::CUBICS[0][0]));
                    for c in &corner::CUBICS {
                        p.cubic_bezier_to(corner(c[3]), corner(c[1]), corner(c[2]));
                    }
                } else {
                    p.line_to(edge(side, HEIGHT));
                }
                p.line_to(edge(0.0, HEIGHT));
                p.close();
                if let Ok(path) = p.build() {
                    window.paint_path(path, color);
                }
            }
            rule(0.0, hole.x + SHOULDER, window);
            rule(hole.x + hole.w - SHOULDER, width, window);
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .w_full()
    .h(px(HEIGHT))
    .into_any_element()
}
