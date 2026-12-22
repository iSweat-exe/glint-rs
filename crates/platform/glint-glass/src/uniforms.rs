// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The constant buffer of the glass shader (`cbuffer U` in `glass.hlsl`).

use glint_geometry::motion::Shape;
use windows::Win32::Foundation::RECT;

use crate::scene::{Look, Scene, Shadow};

/// 24 floats of fields (6 rows of float4), then 128 profile floats: 608 bytes.
const FIELDS: usize = 24;
const PROFILE: usize = 128;
pub(crate) type Uniforms = [f32; FIELDS + PROFILE];

/// The uniforms of one surface, laid out as the HLSL `cbuffer U`. The swap
/// chain covers the window's client area (`target` px, at 0, 0); the desktop
/// texture (`tex` px) starts at `tex_origin` in it.
pub(crate) fn uniforms(
    s: &Shape,
    shoulder: f32,
    shadow: &Shadow,
    scene: &Scene,
    look: &Look,
    target: (u32, u32),
    tex: (u32, u32),
    tex_origin: (f32, f32),
) -> Option<(Uniforms, RECT)> {
    let dpr = scene.dpr;
    let (x, y, w, h) = (s.x * dpr, s.y * dpr, s.w * dpr, s.h * dpr);
    if w < 1.0 || h < 1.0 || s.opacity <= 0.0 {
        return None;
    }
    // Pixels the surface and its shadow touch, clipped to the swap chain.
    let pad = shadow.reach() * dpr;
    let clip = RECT {
        left: ((x - pad).floor() as i32).max(0),
        top: ((y - pad).floor() as i32).max(0),
        right: ((x + w + pad).ceil() as i32).min(target.0 as i32),
        bottom: ((y + h + pad).ceil() as i32).min(target.1 as i32),
    };
    if clip.right <= clip.left || clip.bottom <= clip.top {
        return None;
    }
    let mut u: Uniforms = [0.0; FIELDS + PROFILE];
    u[0] = x;
    u[1] = y;
    u[2] = w;
    u[3] = h;
    u[4] = tex.0 as f32;
    u[5] = tex.1 as f32;
    u[6] = s.r * dpr;
    u[7] = look.bezel * dpr;
    // feDisplacementMap moves by scale x (channel - 0.5): half the profile (as gpu.ts).
    u[8] = look.refraction * 0.5 * dpr;
    u[9] = look.dispersion;
    u[10] = look.blur * 2.0 * dpr;
    u[11] = look.specular_opacity;
    u[12] = look.specular_saturation;
    u[13] = dpr;
    u[14] = look.light_angle.cos();
    u[15] = look.light_angle.sin();
    u[16] = s.opacity.min(1.0);
    u[17] = tex_origin.0;
    u[18] = tex_origin.1;
    u[19] = shadow.alpha;
    u[20] = shadow.blur * dpr;
    u[21] = shadow.y * dpr;
    u[22] = shoulder * dpr;
    for (dst, src) in u[FIELDS..].iter_mut().zip(look.profile.iter()) {
        *dst = *src;
    }
    Some((u, clip))
}

#[cfg(test)]
mod tests {
    use glint_geometry::motion::Slide;

    use super::*;

    fn look() -> Look {
        Look {
            bezel: 10.0,
            refraction: 1.0,
            dispersion: 0.06,
            blur: 0.0,
            specular_opacity: 0.5,
            specular_saturation: 4.0,
            light_angle: 0.0,
            profile: vec![1.0; 128],
        }
    }

    #[test]
    fn uniforms_place_surfaces_in_swap_chain_pixels() {
        let scene = Scene {
            surfaces: vec![],
            dpr: 1.5,
            look: None,
            slide: Slide::still(0.0),
            version: 0,
        };
        let s = Shape {
            x: 100.0,
            y: 20.0,
            w: 200.0,
            h: 60.0,
            r: 16.0,
            opacity: 1.0,
        };
        let (u, clip) = uniforms(
            &s,
            0.0,
            &Shadow::NONE,
            &scene,
            &look(),
            (1920, 1040),
            (800, 200),
            (120.0, 10.0),
        )
        .unwrap();
        // Surfaces in client px; the texture's place goes to the shader.
        assert_eq!((u[0], u[1], u[2], u[3]), (150.0, 30.0, 300.0, 90.0));
        assert_eq!((u[4], u[5]), (800.0, 200.0));
        assert_eq!(u[6], 24.0);
        assert_eq!((u[17], u[18]), (120.0, 10.0));
        assert_eq!(
            (clip.left, clip.top, clip.right, clip.bottom),
            (150, 30, 450, 120)
        );
        assert_eq!(u[FIELDS], 1.0);
    }

    #[test]
    fn surfaces_outside_or_invisible_are_skipped() {
        let scene = Scene {
            surfaces: vec![],
            dpr: 1.0,
            look: None,
            slide: Slide::still(0.0),
            version: 0,
        };
        let off = Shape {
            x: 900.0,
            y: 0.0,
            w: 50.0,
            h: 50.0,
            r: 8.0,
            opacity: 1.0,
        };
        assert!(
            uniforms(
                &off,
                0.0,
                &Shadow::NONE,
                &scene,
                &look(),
                (800, 200),
                (800, 200),
                (0.0, 0.0)
            )
            .is_none()
        );
        let faded = Shape {
            opacity: 0.0,
            x: 0.0,
            ..off
        };
        assert!(
            uniforms(
                &faded,
                0.0,
                &Shadow::NONE,
                &scene,
                &look(),
                (800, 200),
                (800, 200),
                (0.0, 0.0)
            )
            .is_none()
        );
    }

    #[test]
    fn uniforms_match_the_hlsl_cbuffer_size() {
        // cbuffer U: 6 float4 rows of fields + 32 float4 of profile.
        assert_eq!(size_of::<Uniforms>(), (6 + 32) * 16);
    }
}
