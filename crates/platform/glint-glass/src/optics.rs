// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Clear Glass optics: the displacement profile across the bezel, ported
//! from OLD/src/glass/liquid.ts (`displacementProfile`), and the designed look
//! (`clearGlass` in OLD/src/styles/tokens.ts with the default settings).

/// The `convexSquircle` surface: glass height across the bezel, 0 at the
/// outer edge, 1 where the flat top starts.
pub fn convex_squircle(x: f64) -> f64 {
    (1.0 - (1.0 - x).powi(4)).max(0.0).powf(0.25)
}

/// Displacement (px) of a ray at each of `samples` distances across the
/// bezel, from the outer edge inwards (Snell's law, air 1 -> glass `ior`).
/// `floor` is glass below the curve, `height` the curve's own height, CSS px.
pub fn displacement_profile(
    floor: f64,
    height: f64,
    surface: fn(f64) -> f64,
    ior: f64,
    samples: usize,
) -> Vec<f32> {
    let eta = 1.0 / ior;
    let refract = |nx: f64, ny: f64| -> Option<(f64, f64)> {
        let cos = ny;
        let k = 1.0 - eta * eta * (1.0 - cos * cos);
        if k < 0.0 {
            return None; // total internal reflection
        }
        let s = k.sqrt();
        Some((-(eta * cos + s) * nx, eta - (eta * cos + s) * ny))
    };
    (0..samples)
        .map(|i| {
            let x = i as f64 / samples as f64;
            let y = surface(x);
            let dx = if x < 1.0 { 1e-4 } else { -1e-4 };
            let derivative = (surface(x + dx) - y) / dx;
            let len = (derivative * derivative + 1.0).sqrt();
            match refract(-derivative / len, -1.0 / len) {
                Some((rx, ry)) => (rx * ((y * height + floor) / ry)) as f32,
                None => 0.0,
            }
        })
        .collect()
}

/// The designed glass (tokens.ts `clearGlass`). What the settings' sliders
/// change (dispersion, blur, rim light) starts from `settings::Glass`'s
/// defaults (settings.ts `GLASS_DEFAULTS`); refraction scales this one.
pub struct Design {
    pub bezel: f32,
    pub refraction: f32,
    pub specular_saturation: f32,
    pub light_angle: f32,
    pub profile: Vec<f32>,
}

pub fn clear_glass() -> Design {
    Design {
        bezel: 20.0,
        refraction: 1.0,
        specular_saturation: 7.0,
        light_angle: std::f32::consts::PI / 3.0,
        profile: displacement_profile(14.0, 70.0, convex_squircle, 1.5, 128),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reference values from liquid.ts (bun, same arguments as `clear_glass`).
    #[test]
    fn profile_matches_the_typescript() {
        let p = displacement_profile(14.0, 70.0, convex_squircle, 1.5, 128);
        assert_eq!(p.len(), 128);
        let want = [
            (0, 15.630225773062339),
            (1, 41.860241741861884),
            (32, 14.048884359682193),
            (64, 3.616528104716626),
            (127, 0.00001309725660241686),
        ];
        for (i, v) in want {
            assert!(
                (p[i] as f64 - v).abs() < 1e-3,
                "sample {i}: {} vs {v}",
                p[i]
            );
        }
    }
}
