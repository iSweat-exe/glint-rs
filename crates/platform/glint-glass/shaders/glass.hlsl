// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

// The Clear Glass surface: refraction, dispersion, rim light and shadow.
// `hlsl_polyline()` (glint-geometry) is put in front at compile time.

cbuffer U : register(b0) {
  float2 surf_origin;   // surface top-left, swap chain (= client area) px
  float2 surf_size;     // surface size, device px
  float2 tex_size;      // desktop texture size
  float radius;         // corner radius, device px
  float bezel;          // curved rim width, device px
  float disp_scale;     // profile (CSS px) -> displacement (device px)
  float dispersion;     // relative spread of red / blue
  float blur;           // frost radius, device px (0 = clear)
  float spec_opacity;
  float spec_saturation;
  float dpr;
  float2 light;         // light direction (cos, sin)
  float opacity;        // the surface's effective CSS opacity
  float2 tex_origin;    // where the desktop texture starts, swap chain px
  float shadow_alpha;   // drop shadow outside the surface
  float shadow_blur;    // its blur, device px
  float shadow_y;       // its offset down, device px
  float shoulder;       // > 0: a drop hanging from the top (see drop_sdf)
  float pad_;
  float4 profile[32];   // 128 samples of the displacement across the bezel
};

Texture2D desktop : register(t0);
// The desktop blurred (blur.hlsl): what the frost shows. The desktop itself when clear.
Texture2D blurred : register(t1);
SamplerState samp : register(s0);

float4 vs(uint i : SV_VertexID) : SV_Position {
  // One triangle covering the target; the scissor keeps it to the surface.
  float2 p = float2((i << 1) & 2, i & 2);
  return float4(p * 2.0 - 1.0, 0.0, 1.0);
}

// Apple's continuous corners (glint-geometry, corner.rs): the corner is a polyline of
// UIKit's curve, `CORNER` (r = 1, from (K, 0) to (0, K)), prepended to this
// source. `uv`: insets from the two edges of the nearest corner, in radii.
float corner_sdf(float2 uv) {
  float best = 1e9;
  float edge_v = 0.0; // the curve's inset from the horizontal edge at uv.x
  [loop] for (uint i = 0; i + 1 < CORNER_N; i++) {
    float2 a = CORNER[i], b = CORNER[i + 1];
    float2 ab = b - a;
    float t = saturate(dot(uv - a, ab) / dot(ab, ab));
    best = min(best, length(uv - (a + ab * t)));
    if (uv.x <= a.x && uv.x >= b.x && a.x > b.x) edge_v = lerp(a.y, b.y, (a.x - uv.x) / (a.x - b.x));
  }
  bool inside = uv.x > 0.0 && uv.y > edge_v;
  return inside ? -best : best;
}

// A drop hanging from the screen's top edge: a body `shoulder` in from the
// sides, its bottom corners round, joined to the edge by a quarter circle on
// each side. It has no top: nothing is lit or bent along the screen's edge.
float drop_sdf(float2 p, float2 c, float r) {
  float2 size = c * 2.0;
  float u = min(p.x, size.x - p.x); // from the nearer side
  float below = p.y - size.y;
  // The arc's circle, centred `shoulder` down the side; it meets the body's
  // side with no seam.
  if (p.y < shoulder) return max(shoulder - length(float2(u, p.y - shoulder)), below);
  float2 q = float2(u - shoulder, -below); // insets from the side and the bottom
  if (r > 0.0) {
    float2 uv = q / r;
    if (uv.x < CORNER_K && uv.y < CORNER_K) return corner_sdf(uv) * r;
  }
  return max(-q.x, -q.y);
}

// Signed distance to the surface (a rounded rectangle of half size c, its
// corners continuous of radius r), from p (surface px).
float sdf(float2 p, float2 c, float r) {
  if (shoulder > 0.0) return drop_sdf(p, c, r);
  float2 q = abs(p - c);
  if (r > 0.0) {
    float2 uv = (c - q) / r;
    if (uv.x < CORNER_K && uv.y < CORNER_K) return corner_sdf(uv) * r;
  }
  float2 d = q - c;
  return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0);
}

float2 outward(float2 p, float2 c, float r) {
  const float e = 0.5;
  float2 g = float2(sdf(p + float2(e, 0), c, r) - sdf(p - float2(e, 0), c, r),
                    sdf(p + float2(0, e), c, r) - sdf(p - float2(0, e), c, r));
  float l = length(g);
  return l > 1e-5 ? g / l : float2(0, 0);
}

float profile_at(float t) {
  float x = clamp(t, 0.0, 0.9999) * 128.0;
  uint i = (uint)floor(x);
  uint j = min(i + 1, 127u);
  float a = profile[i >> 2][i & 3];
  float b = profile[j >> 2][j & 3];
  return lerp(a, b, frac(x));
}

float3 sample_at(float2 px) {
  return desktop.SampleLevel(samp, px / tex_size, 0).rgb;
}

// What is under the glass: the desktop, or its Gaussian blur (a ring of a few
// reads showed the desktop several times over instead of blurring it).
float3 frosted(float2 px) {
  if (blur <= 0.0) return sample_at(px);
  return blurred.SampleLevel(samp, px / tex_size, 0).rgb;
}

// Frost as a material: the blur drained colour from what it spread, so it is
// given back some (Apple's materials raise saturation), and a grain of one
// level keeps the soft gradients from banding in 8 bits.
float3 finish_frost(float3 col, float2 px) {
  float strength = saturate(blur / (16.0 * dpr));
  float lum = dot(col, float3(0.2126, 0.7152, 0.0722));
  col = saturate(lum + (col - lum) * (1.0 + 0.3 * strength));
  float grain = frac(sin(dot(px, float2(12.9898, 78.233))) * 43758.5453);
  return col + (grain - 0.5) * (1.5 / 255.0);
}

float4 ps(float4 pos : SV_Position) : SV_Target {
  float2 p = pos.xy - surf_origin;
  float2 c = surf_size * 0.5;
  // Continuous corners need 1.53 r of each side: a pill takes h / 2 / K.
  float r = min(radius, min(c.x, c.y) / CORNER_K);
  float d = sdf(p, c, r);
  float coverage = clamp(0.5 - d, 0.0, 1.0);
  // The drop shadow, outside the glass only (CSS blur b: a Gaussian of
  // sigma b / 2, its CDF approximated by a logistic).
  float shadow = 0.0;
  if (shadow_alpha > 0.0 && coverage < 1.0) {
    float sigma = max(shadow_blur * 0.5, 0.5);
    float ds = sdf(p - float2(0.0, shadow_y), c, r);
    shadow = shadow_alpha / (1.0 + exp(1.702 * ds / sigma)) * opacity * (1.0 - coverage);
  }
  if (coverage <= 0.0) return float4(0, 0, 0, shadow);

  float from_edge = max(-d, 0.0);
  float b = min(bezel, r);
  // The highlight's width: full up to 1.5 px, faded out by 2.5 (2 px to the
  // eye), so that it has no hard inner edge to step along a curve.
  float rim = saturate(2.5 - from_edge / dpr);
  float2 n = float2(0, 0);
  if (from_edge < max(b, 2.5 * dpr)) n = outward(p, c, r);

  float2 disp = float2(0, 0);
  if (b > 0.0 && from_edge < b) disp = -n * profile_at(from_edge / b) * disp_scale;

  float2 at = pos.xy - tex_origin;
  float3 col;
  if (dispersion > 0.0 && dot(disp, disp) > 0.0) {
    col = float3(frosted(at + disp * (1.0 - dispersion)).r,
                 frosted(at + disp).g,
                 frosted(at + disp * (1.0 + dispersion)).b);
  } else {
    col = frosted(at + disp);
  }

  if (blur > 0.0) col = finish_frost(col, pos.xy);

  float facing = 0.0;
  if (rim > 0.0) facing = abs(dot(float2(n.x, -n.y), light)) * sqrt(rim);
  float spec = facing * facing;
  float lum = dot(col, float3(0.2126, 0.7152, 0.0722));
  float3 saturated = saturate(lum + (col - lum) * spec_saturation);
  col = lerp(col, saturated, spec);
  col = lerp(col, float3(facing, facing, facing), spec * spec_opacity);

  float a = coverage * opacity;
#ifdef GLASS_DEBUG
  col = lerp(col, float3(1, 0, 1), 0.6); // GLINT_GLASS_DEBUG=1: shows which pixels Rust draws
#endif
  return float4(col * a, a + shadow);
}
