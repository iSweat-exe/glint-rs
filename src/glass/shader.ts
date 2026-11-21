/**
 * The Clear Glass shader (WGSL), drawn on the GPU over the live desktop
 * capture. Same optics as the SVG filter it replaces (src/glass/liquid.ts and
 * components/dock/LiquidGlass.tsx), now per pixel and per frame:
 *
 * - shape: rounded-rectangle signed distance (exact, anti-aliased edge);
 * - refraction: the Snell's-law displacement profile across the bezel
 *   (computed on the CPU, `displacementProfile`), along the edge's normal;
 * - chromatic dispersion: red and blue refracted a little less and a little
 *   more than green, as thick glass does at the rim;
 * - rim light: a pixel-wide rim, as bright as the edge faces the light, over
 *   a saturated copy of the refracted desktop (the filter's specular layers);
 * - optional frost (blur), off for the Clear look.
 *
 * Output is premultiplied alpha, for a transparent canvas.
 *
 * The WebGPU approach (distance-field shape, per-channel dispersion) follows
 * arya3d/liquid-glass-webgpu (MIT); the optics are ours, from liquid.ts.
 */
export const GLASS_WGSL = /* wgsl */ `
struct Uniforms {
  surf_origin: vec2f,     // surface top-left, in desktop texture pixels
  surf_size: vec2f,       // surface size, device pixels
  tex_size: vec2f,        // desktop texture size
  radius: f32,            // corner radius, device pixels
  bezel: f32,             // curved rim width, device pixels
  disp_scale: f32,        // profile (CSS px) -> displacement (device px)
  dispersion: f32,        // relative spread of red / blue
  blur: f32,              // frost radius, device pixels (0 = clear)
  spec_opacity: f32,
  spec_saturation: f32,
  dpr: f32,
  light: vec2f,           // light direction (cos, sin)
  profile: array<vec4f, 32>, // 128 samples of the displacement across the bezel
};

@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var desktop: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  // One triangle covering the canvas.
  let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}

// Signed distance to the rounded rectangle (negative inside).
fn sdf(p: vec2f, c: vec2f, r: f32) -> f32 {
  let q = abs(p - c) - (c - vec2f(r));
  return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn outward(p: vec2f, c: vec2f, r: f32) -> vec2f {
  let e = 0.5;
  let g = vec2f(sdf(p + vec2f(e, 0.0), c, r) - sdf(p - vec2f(e, 0.0), c, r), sdf(p + vec2f(0.0, e), c, r) - sdf(p - vec2f(0.0, e), c, r));
  let l = length(g);
  return select(vec2f(0.0), g / l, l > 1e-5);
}

fn profile_at(t: f32) -> f32 {
  let x = clamp(t, 0.0, 0.9999) * 128.0;
  let i = u32(floor(x));
  let j = min(i + 1u, 127u);
  let a = u.profile[i / 4u][i % 4u];
  let b = u.profile[j / 4u][j % 4u];
  return mix(a, b, fract(x));
}

fn sample_at(px: vec2f) -> vec3f {
  return textureSampleLevel(desktop, samp, px / u.tex_size, 0.0).rgb;
}

fn frosted(px: vec2f) -> vec3f {
  if (u.blur <= 0.0) { return sample_at(px); }
  // 9 taps on two rings: a soft frost, cheap enough per frame.
  var acc = sample_at(px) * 0.2;
  for (var k = 0u; k < 8u; k = k + 1u) {
    let a = f32(k) * 0.7853982;
    let ring = select(0.5, 1.0, (k & 1u) == 1u);
    acc = acc + sample_at(px + vec2f(cos(a), sin(a)) * u.blur * ring) * 0.1;
  }
  return acc;
}

@fragment
fn fs(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let p = pos.xy;
  let c = u.surf_size * 0.5;
  let r = min(u.radius, min(c.x, c.y));
  let d = sdf(p, c, r);
  let coverage = clamp(0.5 - d, 0.0, 1.0);
  if (coverage <= 0.0) { return vec4f(0.0); }

  let from_edge = max(-d, 0.0);
  let b = min(u.bezel, r);
  var n = vec2f(0.0);
  if (from_edge < max(b, u.dpr)) { n = outward(p, c, r); }

  // Refraction: the profile pushes the lookup inwards, along the normal.
  var disp = vec2f(0.0);
  if (b > 0.0 && from_edge < b) {
    disp = -n * profile_at(from_edge / b) * u.disp_scale;
  }
  let at = u.surf_origin + p;
  var col: vec3f;
  if (u.dispersion > 0.0 && dot(disp, disp) > 0.0) {
    col = vec3f(
      frosted(at + disp * (1.0 - u.dispersion)).r,
      frosted(at + disp).g,
      frosted(at + disp * (1.0 + u.dispersion)).b,
    );
  } else {
    col = frosted(at + disp);
  }

  // Rim light (the filter's specular map), about a CSS pixel wide.
  let rim = 1.0 - pow(1.0 - min(from_edge / u.dpr, 1.0), 2.0);
  var facing = 0.0;
  if (from_edge < u.dpr && rim > 0.0) {
    facing = abs(dot(vec2f(n.x, -n.y), u.light)) * sqrt(rim);
  }
  let spec = facing * facing;
  let lum = dot(col, vec3f(0.2126, 0.7152, 0.0722));
  let saturated = clamp(vec3f(lum) + (col - vec3f(lum)) * u.spec_saturation, vec3f(0.0), vec3f(1.0));
  col = mix(col, saturated, spec);
  col = mix(col, vec3f(facing), spec * u.spec_opacity);

  return vec4f(col * coverage, coverage);
}
`;

/** Bytes of the uniform buffer: 16 floats of fields, then 128 profile floats. */
export const UNIFORM_FLOATS = 16 + 128;
