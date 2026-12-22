// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The genie's triangles for one frame.

use glint_geometry::genie::{Edges, Genie, Strip, mouth};

/// Horizontal strips the window is cut into.
pub(crate) const STRIPS: usize = 160;
pub(crate) const VERTICES: usize = STRIPS * 6;

/// Position in clip space, then in the texture.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Vertex {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
}

/// One animation, in screen px.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Scene {
    pub window: Edges,
    pub slot: Edges,
    /// The part of the screen drawn on.
    pub area: Edges,
    /// The slot is above the window: the genie runs upwards.
    pub top: bool,
    pub uv: (f32, f32),
}

/// Upside down within the area (its own inverse).
fn mirror(e: Edges, area: Edges) -> Edges {
    let at = |y: f32| area.top + area.bottom - y;
    Edges {
        top: at(e.bottom),
        bottom: at(e.top),
        ..e
    }
}

/// The triangles at `t` (0: the window as it is, 1: all in the slot).
pub(crate) fn build(scene: &Scene, t: f32, out: &mut Vec<Vertex>) {
    let slot = mouth(scene.slot, scene.top);
    let (window, slot) = if scene.top {
        (mirror(scene.window, scene.area), mirror(slot, scene.area))
    } else {
        (scene.window, slot)
    };
    let mut strips = [Strip {
        source_top: 0.0,
        source_bottom: 0.0,
        target: None,
    }; STRIPS];
    Genie { window, slot }.frame(t, &mut strips);

    let area = scene.area;
    let (width, height) = (
        (area.right - area.left).max(1.0),
        (area.bottom - area.top).max(1.0),
    );
    let vertex = |x: f32, y: f32, u: f32, v: f32| {
        let y = if scene.top {
            area.top + area.bottom - y
        } else {
            y
        };
        let v = if scene.top { 1.0 - v } else { v };
        Vertex {
            pos: [
                (x - area.left) / width * 2.0 - 1.0,
                1.0 - (y - area.top) / height * 2.0,
            ],
            uv: [u * scene.uv.0, v * scene.uv.1],
        }
    };

    out.clear();
    for (i, strip) in strips.iter().enumerate() {
        let Some(e) = strip.target else { continue };
        // Edges shared with the neighbours, so that the sides are not stairs.
        let above = i.checked_sub(1).and_then(|i| strips[i].target).unwrap_or(e);
        let below = strips.get(i + 1).and_then(|s| s.target).unwrap_or(e);
        let top = ((above.left + e.left) / 2.0, (above.right + e.right) / 2.0);
        let bottom = ((e.left + below.left) / 2.0, (e.right + below.right) / 2.0);
        let (v0, v1) = (strip.source_top, strip.source_bottom);
        let tl = vertex(top.0, e.top, 0.0, v0);
        let tr = vertex(top.1, e.top, 1.0, v0);
        let bl = vertex(bottom.0, e.bottom, 0.0, v1);
        let br = vertex(bottom.1, e.bottom, 1.0, v1);
        out.extend([tl, tr, bl, bl, tr, br]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: f32, top: f32, right: f32, bottom: f32) -> Edges {
        Edges {
            left,
            top,
            right,
            bottom,
        }
    }

    fn scene(window: Edges, slot: Edges, top: bool) -> Scene {
        Scene {
            window,
            slot,
            area: rect(0.0, 0.0, 1000.0, 1000.0),
            top,
            uv: (1.0, 1.0),
        }
    }

    fn below() -> Scene {
        scene(
            rect(0.0, 0.0, 500.0, 500.0),
            rect(480.0, 940.0, 520.0, 980.0),
            false,
        )
    }

    #[test]
    fn at_the_start_the_window_is_where_it_was() {
        let mut mesh = Vec::new();
        build(&below(), 0.0, &mut mesh);
        assert_eq!(mesh.len(), VERTICES);
        // Its top left corner: clip (-1, 1), texture (0, 0).
        assert_eq!(mesh[0].pos, [-1.0, 1.0]);
        assert_eq!(mesh[0].uv, [0.0, 0.0]);
    }

    #[test]
    fn a_dock_at_the_top_mirrors_the_way() {
        let down = scene(
            rect(100.0, 200.0, 600.0, 500.0),
            rect(480.0, 940.0, 520.0, 980.0),
            false,
        );
        let up = scene(
            rect(100.0, 500.0, 600.0, 800.0),
            rect(480.0, 20.0, 520.0, 60.0),
            true,
        );
        let (mut a, mut b) = (Vec::new(), Vec::new());
        build(&down, 0.5, &mut a);
        build(&up, 0.5, &mut b);
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(&b) {
            assert!((a.pos[0] - b.pos[0]).abs() < 1e-4);
            assert!((a.pos[1] + b.pos[1]).abs() < 1e-4);
            assert!((a.uv[1] - (1.0 - b.uv[1])).abs() < 1e-4);
        }
    }

    #[test]
    fn at_the_end_nothing_is_left() {
        let mut mesh = Vec::new();
        build(&below(), 1.0, &mut mesh);
        assert!(mesh.is_empty());
    }
}
