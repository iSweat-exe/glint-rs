// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! A progress ring.

use std::f32::consts::PI;

use gpui::{Bounds, IntoElement, PathBuilder, Pixels, Styled, canvas, point, px};

/// A progress ring (Ring.tsx): the track, then `frac` of it from the top,
/// clockwise.
pub(super) fn ring(
    frac: f32,
    stroke: f32,
    track: gpui::Hsla,
    color: gpui::Hsla,
) -> impl IntoElement {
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
