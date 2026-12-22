// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What the glass draws: the surfaces, their look and their motion, handed
//! over by the dock and read by the render thread.

use glint_geometry::motion::{Grow, Shape, Slide};
use parking_lot::Mutex;

use crate::windows_pair::{DOCK, PANES, pane};

/// One glass surface: a shape of the dock (logical px of the dock window)
/// at rest, and how it moves. The motion is evaluated here, at render time,
/// for the next vblank: the UI evaluates the same for the same vblank.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    pub shape: Shape,
    /// Opening / closing (menus, panels).
    pub grow: Option<Grow>,
    /// Moves with the dock's slide (the pill does; nothing else is open then).
    pub slides: bool,
    /// Changing from one frame to the next, driven by the UI.
    pub live: bool,
    /// Left and right of what to capture for it, when more than the shape: a
    /// shape that widens keeps one capture area.
    pub reach: Option<(f32, f32)>,
    /// Drawn around the surface, outside it only (never under the glass).
    pub shadow: Shadow,
    /// Above 0: a drop hanging from the top edge, not a rounded rectangle:
    /// its body is this far in from the shape's sides, which curves join at
    /// the top, and only its bottom corners are round (logical px).
    pub shoulder: f32,
}

/// A drop shadow, as CSS `box-shadow: 0 y blur rgba(0, 0, 0, alpha)`, logical px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub y: f32,
    pub blur: f32,
    pub alpha: f32,
}

impl Shadow {
    pub const NONE: Shadow = Shadow {
        y: 0.0,
        blur: 0.0,
        alpha: 0.0,
    };

    /// How far it reaches past the shape (logical px).
    pub fn reach(&self) -> f32 {
        if self.alpha <= 0.0 {
            0.0
        } else {
            1.5 * self.blur + self.y.abs()
        }
    }
}

impl Surface {
    /// Where the surface is at `t`, the dock sliding by `dy`.
    pub fn at(&self, t: std::time::Instant, dy: f32) -> Shape {
        let mut s = self.grow.map_or(self.shape, |g| g.apply(self.shape, t));
        if self.slides {
            s.y += dy;
        }
        s
    }
}

/// The glass look, the uniforms `gpu.ts` computes from `GlassLook` (see `optics.rs`).
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub bezel: f32,
    pub refraction: f32,
    pub dispersion: f32,
    pub blur: f32,
    pub specular_opacity: f32,
    pub specular_saturation: f32,
    pub light_angle: f32,
    /// 128 samples of the displacement across the bezel (CSS px), `displacementProfile`.
    pub profile: Vec<f32>,
}

#[derive(Clone)]
pub(crate) struct Scene {
    pub(crate) surfaces: Vec<Surface>,
    pub(crate) dpr: f32,
    pub(crate) look: Option<Look>,
    /// Vertical offset of every surface over time (the dock sliding away).
    pub(crate) slide: Slide,
    /// Bumped on every change: the renderer redraws when it moved.
    pub(crate) version: u64,
}

const EMPTY: Scene = Scene {
    surfaces: Vec::new(),
    dpr: 1.0,
    look: None,
    slide: Slide::still(0.0),
    version: 0,
};
static SCENES: [Mutex<Scene>; PANES] = [Mutex::new(EMPTY), Mutex::new(EMPTY)];

/// The scene of the pane this thread draws.
pub(crate) fn current() -> &'static Mutex<Scene> {
    &SCENES[pane()]
}

pub fn set_surfaces(surfaces: Vec<Surface>, dpr: f32) {
    set_surfaces_of(DOCK, surfaces, dpr);
}

pub(crate) fn set_surfaces_of(pane: usize, surfaces: Vec<Surface>, dpr: f32) {
    let mut s = SCENES[pane].lock();
    if s.surfaces == surfaces && s.dpr == dpr {
        return;
    }
    if s.surfaces.len() != surfaces.len() {
        log::debug!(
            "glass: native surfaces {} -> {}",
            s.surfaces.len(),
            surfaces.len()
        );
    }
    s.surfaces = surfaces;
    s.dpr = if dpr.is_finite() && dpr > 0.0 {
        dpr
    } else {
        1.0
    };
    s.version += 1;
    drop(s);
    crate::pacing::poke();
}

/// Every pane has the same glass.
pub fn set_look(look: Look) {
    for scene in &SCENES {
        let mut s = scene.lock();
        if s.look.as_ref() != Some(&look) {
            s.look = Some(look.clone());
            s.version += 1;
        }
    }
    crate::pacing::poke();
}

/// The dock starts sliding (or stops): same `Slide` as the UI's.
pub fn set_slide(slide: Slide) {
    let mut s = SCENES[DOCK].lock();
    if s.slide == slide {
        return;
    }
    s.slide = slide;
    s.version += 1;
    drop(s);
    crate::pacing::poke();
}

/// A slide or a grow is under way: the worker renders every vblank until it ends.
pub fn animating(at: std::time::Instant) -> bool {
    let s = current().lock();
    !s.slide.done(at)
        || s.surfaces
            .iter()
            .any(|f| f.live || f.grow.is_some_and(|g| !g.done(at)))
}

/// What the capture must cover: every surface at rest (and the room a grow
/// nudges it by), logical px of the dock window; `None` with no surface.
/// Surfaces that slide reach down to the window's bottom: the caller extends.
/// What `bounds` returns: the box (left, top, right, bottom), whether
/// anything in it slides, and the scale the box is in.
pub type Bounds = ((f32, f32, f32, f32), bool, f32);

pub fn bounds() -> Option<Bounds> {
    let s = current().lock();
    let mut out: Option<(f32, f32, f32, f32)> = None;
    let mut slides = false;
    for f in &s.surfaces {
        let nudge = f.grow.map_or(0.0, |g| g.nudge.max(0.0));
        let (left, right) = f.reach.unwrap_or((f.shape.x, f.shape.x + f.shape.w));
        let (l, t, r, b) = (left, f.shape.y, right, f.shape.y + f.shape.h + nudge);
        out = Some(out.map_or((l, t, r, b), |o| {
            (o.0.min(l), o.1.min(t), o.2.max(r), o.3.max(b))
        }));
        slides |= f.slides;
    }
    out.map(|o| (o, slides, s.dpr))
}

pub fn surface_count() -> usize {
    current().lock().surfaces.len()
}

pub fn scene_version() -> u64 {
    current().lock().version
}
