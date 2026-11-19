/**
 * Liquid Glass fragment shader, modelled on Apple's material (WWDC25 "Meet
 * Liquid Glass") and the open WebGL re-creations (kube.io, the-best-liquid-glass,
 * webgl-apple-liquid-glass):
 *
 * 1. Lensing. The surface is a slab whose rim, `bezel` px wide, rises along a
 *    convex squircle y = (1 − (1−x)⁴)^¼ to `thickness` px. Each pixel's view
 *    ray (0,0,−1) is refracted through the 3D normal of that surface (Snell,
 *    ior ≈ 1.5) and lands inward: content near the edge is stretched outward,
 *    the centre stays clear. A second "capture" term pulls a thin band of
 *    content in from just beyond the edge, which gives the bright, compressed
 *    rim Apple's glass shows.
 * 2. Dispersion. On the rim only, five wavelengths are refracted with a slightly
 *    different ior each and recombined with weights that keep white white.
 * 3. Frost and vibrancy. A soft blur (mip level + 9-tap ring), saturation and a
 *    small brightness lift, like Apple's "regular" variant.
 * 4. Adaptivity. The tint gets stronger when the content behind fights the
 *    current theme (bright content under dark glass, and the reverse), so text
 *    on the glass stays legible.
 * 5. Light. Schlick Fresnel reflects nearby content on the slopes; a thin
 *    specular line runs all around the edge, brightest where it faces the light
 *    and again (weaker) on the opposite side; a soft glare near the lit edge;
 *    a faint inner shadow on the far side; and a 1px hairline whose colour
 *    adapts to the content (dark on bright, light on dark).
 *
 * All lengths are device px (the renderer multiplies CSS values by dpr).
 */

export const VERTEX = /* glsl */ `#version 300 es
in vec2 aPos;
void main() { gl_Position = vec4(aPos, 0.0, 1.0); }
`;

export const FRAGMENT = /* glsl */ `#version 300 es
precision highp float;

uniform sampler2D uTex;
uniform vec2  uTexSize;    // backdrop texture, px
uniform vec2  uTexOrigin;  // backdrop origin relative to the window, px
uniform vec2  uOrigin;     // this canvas' origin relative to the window, px
uniform vec2  uSize;       // canvas size, px
uniform float uBgra;       // 1 = texture holds BGRA bytes
uniform float uRadius;
uniform float uBezel;
uniform float uThickness;
uniform float uIor;
uniform float uChroma;     // ior spread across the spectrum
uniform float uReach;      // edge capture distance, px
uniform float uFrost;      // mip LOD
uniform float uSaturation;
uniform float uBright;
uniform vec4  uTint;       // rgb + amount
uniform float uAdapt;      // 0..1, how much the tint reacts to the content
uniform float uDark;       // 1 = dark theme
uniform vec2  uLight;      // unit vector, screen space (y down)
uniform float uSpecular;
uniform float uDpr;
uniform float uHasTex;

out vec4 outColor;

float sdRoundRect(vec2 p, vec2 halfSize, float r) {
  vec2 q = abs(p) - halfSize + r;
  return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

// Convex squircle: 0 at the edge, 1 where the flat top starts.
float profile(float x) {
  x = clamp(x, 0.0, 1.0);
  return pow(max(1.0 - pow(1.0 - x, 4.0), 0.0), 0.25);
}

vec3 tex(vec2 px, float lod) {
  vec2 uv = (uOrigin + px - uTexOrigin) / uTexSize;
  uv = clamp(uv, vec2(0.5) / uTexSize, vec2(1.0) - vec2(0.5) / uTexSize);
  vec4 c = textureLod(uTex, uv, lod);
  return mix(c.rgb, c.bgr, uBgra);
}

// Mip level plus a 9-tap ring: smooth, without mip blockiness.
vec3 frosted(vec2 px, float lod) {
  vec3 acc = tex(px, lod) * 0.2;
  float r = exp2(lod) * 1.1;
  for (int i = 0; i < 8; i++) {
    float a = float(i) * 0.7853982 + 0.39;
    acc += tex(px + vec2(cos(a), sin(a)) * r, lod) * 0.1;
  }
  return acc;
}

float luma(vec3 c) { return dot(c, vec3(0.2126, 0.7152, 0.0722)); }

void main() {
  vec2 px = vec2(gl_FragCoord.x, uSize.y - gl_FragCoord.y);
  vec2 half_ = uSize * 0.5;
  vec2 p = px - half_;
  float d = sdRoundRect(p, half_, uRadius);           // < 0 inside
  float alpha = clamp(0.5 - d, 0.0, 1.0);
  if (alpha <= 0.0) { outColor = vec4(0.0); return; }

  // Outward 2D normal (wide step: smooth through the corners).
  float e = 1.0 * uDpr;
  vec2 n2 = vec2(sdRoundRect(p + vec2(e, 0.0), half_, uRadius) - sdRoundRect(p - vec2(e, 0.0), half_, uRadius),
                 sdRoundRect(p + vec2(0.0, e), half_, uRadius) - sdRoundRect(p - vec2(0.0, e), half_, uRadius));
  n2 = normalize(n2 + 1e-6);

  float inside = max(-d, 0.0);                         // distance to the edge
  float x = inside / uBezel;
  float h = profile(x) * uThickness;
  float dx = 0.003;
  float slope = (profile(x + dx) - profile(x - dx)) / (2.0 * dx) * (uThickness / uBezel);
  vec3 N = normalize(vec3(n2 * slope, 1.0));           // surface tilts outward on the rim

  // Capture: a thin band of content from just beyond the edge, pulled in.
  float cap = pow(1.0 - clamp(inside / (uBezel * 0.55), 0.0, 1.0), 1.64) * uReach;

  vec3 col = vec3(0.5);
  if (uHasTex > 0.5) {
    if (x >= 1.0) {
      col = frosted(px, uFrost);                        // flat top: no bending
    } else {
      // Five wavelengths, blue (t = 0) bends most. Weights keep white white.
      col = vec3(0.0);
      vec3 wsum = vec3(0.0);
      for (int i = 0; i < 5; i++) {
        float t = float(i) / 4.0;
        float ior = uIor + uChroma * (0.5 - t);
        vec3 R = refract(vec3(0.0, 0.0, -1.0), N, 1.0 / ior);
        vec2 off = R.xy / max(-R.z, 0.08) * h - n2 * cap;
        vec3 w = vec3(smoothstep(0.35, 1.0, t), 1.0 - abs(t - 0.5) * 2.0, 1.0 - smoothstep(0.0, 0.65, t)) + 0.0001;
        col += frosted(px + off, uFrost) * w;
        wsum += w;
      }
      col /= wsum;
    }
  }

  // Vibrancy.
  float l = luma(col);
  col = mix(vec3(l), col, uSaturation) * uBright;

  // Adaptive tint: the broad brightness behind decides how hard the theme tint works.
  float env = luma(tex(px, 6.0));
  float fight = uDark > 0.5 ? smoothstep(0.35, 0.85, env) : 1.0 - smoothstep(0.15, 0.65, env);
  float tintA = clamp(uTint.a + uAdapt * fight * 0.22, 0.0, 0.85);
  col = mix(col, uTint.rgb, tintA);

  // Fresnel (Schlick): the slopes reflect a soft, lifted copy of nearby content.
  float F = 0.04 + 0.96 * pow(1.0 - N.z, 5.0);
  vec3 refl = mix(frosted(px + n2 * (6.0 * uDpr + cap), uFrost + 1.0) * 1.15, vec3(1.0), 0.35);
  col = mix(col, refl, clamp(F * 0.85, 0.0, 0.6));

  // Specular: thin line all around, strongest facing the light, again on the far side.
  float ndl = dot(n2, uLight);
  float key = pow(max(ndl, 0.0), 2.2);
  float far = 0.55 * pow(max(-ndl, 0.0), 2.2);
  float thin = exp(-pow((inside - 0.75 * uDpr) / (1.15 * uDpr), 2.0));
  float glare = (key + 0.7 * far) * exp(-inside / (9.0 * uDpr)) * smoothstep(0.0, 2.0 * uDpr, inside);
  vec3 lightCol = mix(vec3(1.0), col / max(l, 0.05), 0.2);   // slightly content-tinted
  col += uSpecular * lightCol * (thin * (0.3 + 0.9 * (key + far)) * 0.8 + glare * 0.32);

  // Faint inner shadow on the side away from the light: depth.
  float band = exp(-pow((inside - 5.0 * uDpr) / (4.0 * uDpr), 2.0));
  col *= 1.0 - 0.10 * pow(max(-ndl, 0.0), 1.5) * band;

  // Hairline on the very edge, dark on bright content and light on dark content.
  float hair = exp(-pow((inside - 0.2 * uDpr) / (0.55 * uDpr), 2.0));
  vec3 hairCol = env > 0.55 ? vec3(0.0) : vec3(1.0);
  col = mix(col, hairCol, hair * 0.16);

  outColor = vec4(clamp(col, 0.0, 1.0) * alpha, alpha);
}
`;
