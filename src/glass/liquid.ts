/**
 * Clear Glass optics, after the article "Liquid Glass in the Browser: Refraction with
 * CSS and SVG" (kube.io/blog/liquid-glass-css-svg). Everything here follows
 * that article and its demos:
 *
 * - a surface function gives the glass height across the bezel (0 at the
 *   outer edge, 1 where the flat top starts);
 * - one ray per sample, orthogonal to the background, is refracted by
 *   Snell's law (air 1 -> glass 1.5); how far it lands from where it would
 *   have without glass is the displacement at that distance from the edge;
 * - that profile is turned around the corners of a rounded rectangle into
 *   a displacement map (R = x, G = y, 128 = none) for <feDisplacementMap>,
 *   normalised by the largest displacement, which becomes the filter scale;
 * - a specular map lights a thin rim, stronger where the edge faces a fixed
 *   light direction.
 */

export type SurfaceFn = (x: number) => number;

const convexCircle: SurfaceFn = (x) => Math.sqrt(1 - (1 - x) ** 2);
const convexSquircle: SurfaceFn = (x) => (1 - (1 - x) ** 4) ** (1 / 4);
const concave: SurfaceFn = (x) => 1 - convexCircle(x);
const smootherstep = (x: number) => 6 * x ** 5 - 15 * x ** 4 + 10 * x ** 3;

/** The article's four profiles. Convex ones keep every ray inside the glass. */
export const SURFACES = {
  convexCircle,
  convexSquircle,
  concave,
  lip: (x: number) => {
    const s = smootherstep(x);
    return convexSquircle(x * 2) * (1 - s) + (concave(x) + 0.1) * s;
  },
} satisfies Record<string, SurfaceFn>;

export type SurfaceId = keyof typeof SURFACES;

/**
 * Displacement (px) of a ray at each of `samples` distances across the bezel,
 * from the outer edge inwards. `floor` is glass below the curve, `height` the
 * height of the curve itself; both in CSS px, like the result.
 */
export function displacementProfile(floor: number, height: number, surface: SurfaceFn, ior = 1.5, samples = 128): number[] {
  const eta = 1 / ior;
  // Refracts the incident ray (0, 1) through a surface of normal (nx, ny).
  const refract = (nx: number, ny: number): [number, number] | null => {
    const cos = ny;
    const k = 1 - eta * eta * (1 - cos * cos);
    if (k < 0) return null; // total internal reflection
    const s = Math.sqrt(k);
    return [-(eta * cos + s) * nx, eta - (eta * cos + s) * ny];
  };
  return Array.from({ length: samples }, (_, i) => {
    const x = i / samples;
    const y = surface(x);
    const dx = x < 1 ? 1e-4 : -1e-4;
    const derivative = (surface(x + dx) - y) / dx;
    const len = Math.sqrt(derivative * derivative + 1);
    const ray = refract(-derivative / len, -1 / len);
    if (!ray) return 0;
    const depth = y * height + floor;
    return ray[0] * (depth / ray[1]);
  });
}

/**
 * The displacement map of a `width` x `height` rounded rectangle (CSS px,
 * drawn at `dpr`): neutral (128, 128) on the flat top, the profile around
 * the bezel, pointing along the edge's normal, faded out over the last pixel.
 */
export function displacementMap(width: number, height: number, radius: number, bezel: number, maxDisplacement: number, profile: number[], dpr: number): ImageData {
  const w = Math.max(1, Math.round(width * dpr));
  const h = Math.max(1, Math.round(height * dpr));
  const img = new ImageData(w, h);
  new Uint32Array(img.data.buffer).fill(0xff008080); // R 128, G 128, B 0, A 255
  const r = radius * dpr;
  const b = Math.min(bezel * dpr, r);
  const inner2 = r ** 2;
  const outer2 = (r + 1) ** 2;
  const bezel2 = (r - b) ** 2;
  const straightW = w - r * 2;
  const straightH = h - r * 2;
  for (let py = 0; py < h; py++) {
    for (let px = 0; px < w; px++) {
      // Offset from the centre of the nearest corner circle (0 along straight edges).
      const ox = px < r ? px - r : px >= w - r ? px - r - straightW : 0;
      const oy = py < r ? py - r : py >= h - r ? py - r - straightH : 0;
      const d2 = ox * ox + oy * oy;
      if (d2 > outer2 || d2 < bezel2 || d2 === 0) continue;
      const fade = d2 < inner2 ? 1 : 1 - (Math.sqrt(d2) - r) / (Math.sqrt(outer2) - r);
      const dist = Math.sqrt(d2);
      const fromEdge = r - dist;
      const nx = ox / dist;
      const ny = oy / dist;
      const mag = profile[((fromEdge / b) * profile.length) | 0] ?? 0;
      const dx = (-nx * mag) / maxDisplacement;
      const dy = (-ny * mag) / maxDisplacement;
      const o = (py * w + px) * 4;
      img.data[o] = 128 + dx * 127 * fade;
      img.data[o + 1] = 128 + dy * 127 * fade;
      img.data[o + 2] = 0;
      img.data[o + 3] = 255;
    }
  }
  return img;
}

/**
 * The specular map: a rim about a pixel wide, as bright as the edge faces
 * the light (`angle`, radians), transparent elsewhere.
 */
export function specularMap(width: number, height: number, radius: number, bezel: number, angle: number, dpr: number): ImageData {
  const w = Math.max(1, Math.round(width * dpr));
  const h = Math.max(1, Math.round(height * dpr));
  const img = new ImageData(w, h);
  const r = radius * dpr;
  const b = Math.min(bezel * dpr, r);
  const light = [Math.cos(angle), Math.sin(angle)] as const;
  const inner2 = r ** 2;
  const outer2 = (r + dpr) ** 2;
  const bezel2 = (r - b) ** 2;
  const straightW = w - r * 2;
  const straightH = h - r * 2;
  for (let py = 0; py < h; py++) {
    for (let px = 0; px < w; px++) {
      const ox = px < r ? px - r : px >= w - r ? px - r - straightW : 0;
      const oy = py < r ? py - r : py >= h - r ? py - r - straightH : 0;
      const d2 = ox * ox + oy * oy;
      if (d2 > outer2 || d2 < bezel2 || d2 === 0) continue;
      const dist = Math.sqrt(d2);
      const fromEdge = r - dist;
      const fade = d2 < inner2 ? 1 : 1 - (dist - r) / (Math.sqrt(outer2) - r);
      const rim = 1 - (1 - fromEdge / dpr) ** 2;
      if (rim <= 0) continue;
      const facing = Math.abs((ox / dist) * light[0] + (-oy / dist) * light[1]) * Math.sqrt(rim);
      const c = 255 * facing;
      const o = (py * w + px) * 4;
      img.data[o] = c;
      img.data[o + 1] = c;
      img.data[o + 2] = c;
      img.data[o + 3] = c * facing * fade;
    }
  }
  return img;
}

/** ImageData as a PNG data URL, for an <feImage>. */
export function toDataUrl(img: ImageData): string {
  const canvas = document.createElement("canvas");
  canvas.width = img.width;
  canvas.height = img.height;
  canvas.getContext("2d")!.putImageData(img, 0, 0);
  return canvas.toDataURL("image/png");
}

export interface GlassLook {
  surface: SurfaceId;
  /** Width of the curved rim (CSS px); never more than the corner radius. */
  bezel: number;
  /** Height of the curve, and glass under it (CSS px): more = stronger lensing. */
  height: number;
  floor: number;
  ior: number;
  /** The article's "refraction level": multiplies the filter scale. */
  refraction: number;
  /** "Blur level": stdDeviation of the blur before refraction. */
  blur: number;
  /** "Specular opacity" and "specular saturation". */
  specularOpacity: number;
  specularSaturation: number;
  lightAngle: number;
}

export interface GlassMaps {
  displacement: string;
  specular: string;
  /** feDisplacementMap scale: the largest displacement x the refraction level. */
  scale: number;
}

const cache = new Map<string, GlassMaps>();

/** Both maps for one surface size, cached (a rebuild walks every pixel). */
export function glassMaps(width: number, height: number, radius: number, look: GlassLook, dpr: number): GlassMaps {
  const r = Math.min(radius, width / 2, height / 2);
  const key = `${width}x${height}r${r}@${dpr}|${JSON.stringify(look)}`;
  const hit = cache.get(key);
  if (hit) return hit;
  const bezel = Math.min(look.bezel, r);
  const profile = displacementProfile(look.floor, look.height, SURFACES[look.surface], look.ior);
  const max = Math.max(...profile.map(Math.abs)) || 1;
  const maps: GlassMaps = {
    displacement: toDataUrl(displacementMap(width, height, r, bezel, max, profile, dpr)),
    specular: toDataUrl(specularMap(width, height, r, bezel, look.lightAngle, dpr)),
    scale: max * look.refraction,
  };
  cache.set(key, maps);
  // A few sizes per surface (resizes, magnification): keep the recent ones.
  if (cache.size > 24) cache.delete(cache.keys().next().value!);
  return maps;
}
