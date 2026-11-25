// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Apple's continuous corners: the curvature eases in along each edge
//! instead of jumping from a straight line to a quarter circle (iOS 7+,
//! `RoundedRectangle(style: .continuous)`, `CALayer.cornerCurve = .continuous`).
//!
//! The corner is the three cubic Béziers UIKit draws for
//! `UIBezierPath(roundedRect:cornerRadius:)` (as measured and published by
//! the community since iOS 7): for a radius r, the curve leaves each edge
//! 1.528665 r from the corner, and at 45° sits about where a quarter circle
//! of radius r would. One corner, with r = 1, in `(u, v)`: `u` measured from
//! the corner along the edge the outline comes from, `v` along the edge it
//! goes on to.
//!
//! Everything round in the dock uses it: the glass (its SDF, from a polyline
//! of the curve, `hlsl_polyline`), the tint and stroke GPUI paints
//! (`outline`), and the window regions (`polygon`).

/// How far from the corner the curve starts, in radii.
pub const K: f32 = 1.528_664_8;

type P = (f32, f32);

/// The three cubics of one corner (start, control, control, end), r = 1.
pub const CUBICS: [[P; 4]; 3] = [
    [
        (1.528_664_8, 0.0),
        (1.088_493, 0.0),
        (0.868_406_9, 0.0),
        (0.631_494, 0.074_911),
    ],
    [
        (0.631_494, 0.074_911),
        (0.372_823_9, 0.169_059),
        (0.169_059, 0.372_823_9),
        (0.074_911, 0.631_494),
    ],
    [
        (0.074_911, 0.631_494),
        (0.0, 0.868_406_9),
        (0.0, 1.088_493),
        (0.0, 1.528_664_8),
    ],
];

/// The radius a `w` x `h` shape can take with corners of `r`: the curves of
/// two corners meet at most half way along a side (a pill: `h / 2 / K`).
pub fn radius(r: f32, w: f32, h: f32) -> f32 {
    r.min(w.min(h) / 2.0 / K).max(0.0)
}

fn cubic(c: &[P; 4], t: f32) -> P {
    let u = 1.0 - t;
    let (a, b, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t);
    let e = t * t * t;
    (
        a * c[0].0 + b * c[1].0 + d * c[2].0 + e * c[3].0,
        a * c[0].1 + b * c[1].1 + d * c[2].1 + e * c[3].1,
    )
}

/// The corner as a polyline, `per_cubic` segments per cubic, from (K, 0) to (0, K).
pub fn polyline(per_cubic: usize) -> Vec<P> {
    let mut out = vec![CUBICS[0][0]];
    for c in &CUBICS {
        for i in 1..=per_cubic {
            out.push(cubic(c, i as f32 / per_cubic as f32));
        }
    }
    out
}

/// The corner polyline as HLSL: `CORNER_N` points `CORNER[i]` (r = 1).
pub fn hlsl_polyline() -> String {
    let pts = polyline(12);
    let list: Vec<String> = pts
        .iter()
        .map(|(u, v)| format!("float2({u:.7}, {v:.7})"))
        .collect();
    format!(
        "#define CORNER_K {K:.7}\n#define CORNER_N {}\nstatic const float2 CORNER[CORNER_N] = {{ {} }};\n",
        pts.len(),
        list.join(", ")
    )
}

/// One step of an outline, absolute coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    Move(P),
    Line(P),
    /// Control, control, end.
    Cubic(P, P, P),
    Close,
}

/// The four corners clockwise from the top-right: (corner, back along the
/// incoming edge, on along the outgoing edge).
fn corners(x: f32, y: f32, w: f32, h: f32) -> [(P, P, P); 4] {
    [
        ((x + w, y), (-1.0, 0.0), (0.0, 1.0)),
        ((x + w, y + h), (0.0, -1.0), (-1.0, 0.0)),
        ((x, y + h), (1.0, 0.0), (0.0, -1.0)),
        ((x, y), (0.0, 1.0), (1.0, 0.0)),
    ]
}

fn at(corner: (P, P, P), r: f32, (u, v): P) -> P {
    let ((cx, cy), (ax, ay), (bx, by)) = corner;
    (cx + (u * ax + v * bx) * r, cy + (u * ay + v * by) * r)
}

/// The outline of a `w` x `h` shape at (`x`, `y`) with continuous corners
/// of radius `r` (clamped by `radius`), clockwise, closed.
pub fn outline(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<Cmd> {
    let r = radius(r, w, h);
    let cs = corners(x, y, w, h);
    let mut out = vec![Cmd::Move(at(cs[3], r, CUBICS[2][3]))];
    for c in cs {
        out.push(Cmd::Line(at(c, r, CUBICS[0][0])));
        for k in &CUBICS {
            out.push(Cmd::Cubic(at(c, r, k[1]), at(c, r, k[2]), at(c, r, k[3])));
        }
    }
    out.push(Cmd::Close);
    out
}

/// The same outline as a polygon (window regions).
pub fn polygon(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<P> {
    let r = radius(r, w, h);
    let line = polyline(6);
    corners(x, y, w, h)
        .into_iter()
        .flat_map(|c| line.iter().map(move |&p| at(c, r, p)).collect::<Vec<_>>())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: P, b: P) -> bool {
        (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4
    }

    #[test]
    fn the_corner_is_symmetric_and_joins_its_edges() {
        let line = polyline(12);
        assert!(close(line[0], (K, 0.0)));
        assert!(close(*line.last().unwrap(), (0.0, K)));
        for (a, b) in line.iter().zip(line.iter().rev()) {
            assert!(close(*a, (b.1, b.0)), "{a:?} vs {b:?}");
        }
        // Tangent to the edges at both ends: the first control points lie on them.
        assert_eq!(CUBICS[0][1].1, 0.0);
        assert_eq!(CUBICS[2][2].0, 0.0);
    }

    #[test]
    fn at_45_degrees_it_is_about_where_a_quarter_circle_is() {
        let line = polyline(12);
        let mid = line[line.len() / 2];
        assert!((mid.0 - mid.1).abs() < 1e-4);
        let circle = 1.0 - std::f32::consts::FRAC_1_SQRT_2; // 0.2929
        assert!((mid.0 - circle).abs() < 0.01, "{mid:?}");
    }

    #[test]
    fn the_curve_moves_steadily_from_one_edge_to_the_other() {
        let line = polyline(12);
        for w in line.windows(2) {
            assert!(w[1].0 <= w[0].0 + 1e-6 && w[1].1 >= w[0].1 - 1e-6);
        }
    }

    #[test]
    fn radius_is_clamped_for_small_shapes() {
        assert_eq!(radius(12.0, 200.0, 100.0), 12.0);
        // A pill: the curves meet half way up the sides.
        assert!((radius(28.0, 268.0, 56.0) * K - 28.0).abs() < 1e-4);
    }

    #[test]
    fn outline_and_polygon_stay_in_the_box() {
        let (x, y, w, h) = (10.0, 20.0, 200.0, 80.0);
        for p in polygon(x, y, w, h, 20.0) {
            assert!(
                p.0 >= x - 1e-3 && p.0 <= x + w + 1e-3 && p.1 >= y - 1e-3 && p.1 <= y + h + 1e-3
            );
        }
        let o = outline(x, y, w, h, 20.0);
        assert!(matches!(o[0], Cmd::Move(_)) && o.last() == Some(&Cmd::Close));
        // Move, then per corner a line and three cubics, then close.
        assert_eq!(o.len(), 1 + 4 * 4 + 1);
        // The top edge's straight part starts K r from the left.
        assert_eq!(o[0], Cmd::Move((x + K * 20.0, y)));
    }
}
