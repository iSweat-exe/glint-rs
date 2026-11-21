/**
 * Turns a colour picked from the wallpaper into an accent that stays readable.
 *
 * The accent is used as text and outlines on panels, and as a fill under white
 * glyphs (switches, primary buttons, selections). So for each theme it is kept
 * inside a band of relative luminance (WCAG): far enough from the surfaces it
 * sits on, and dark enough for white on top of it. Only the lightness moves
 * (in OKLCH, so the hue a person sees stays the same); chroma gets a floor so a
 * dusty wallpaper still gives a vivid accent.
 *
 * Reference surfaces (styles/tokens.ts):
 * - light: White's panels (#FAFAFC) and Clear Glass's light panels (#F6F6F8 at
 *   86 %) are both near white, so white is the worst case;
 * - dark: Clear Glass's dark panels (#222226 at 84 %) are the lightest dark
 *   surface the accent sits on (the Dark style's are darker, so easier).
 */

export type Rgb = [number, number, number];
export type Theme = "light" | "dark";

const WHITE: Rgb = [255, 255, 255];
const DARK_PANEL: Rgb = [0x22, 0x22, 0x26];

/** Contrast bands, as WCAG ratios. 3:1 is the minimum for UI parts; a margin keeps translucent panels safe. */
export const ACCENT_CONTRAST = {
  /** Against white: dark enough to read (and to carry white glyphs), not so dark it turns muddy. */
  light: { min: 3.4, max: 7 },
  /** Against the dark panel: light enough to read; and white on it at least `onWhite`. */
  dark: { min: 3.6, onWhite: 2.6 },
} as const;

/** Least OKLCH chroma of an accent: below it a colour reads as grey. */
export const MIN_CHROMA = 0.11;

export function parseHex(hex: string): Rgb | null {
  const m = /^#?([0-9a-f]{6})$/i.exec(hex.trim());
  if (!m) return null;
  const n = parseInt(m[1]!, 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

export function toHex(rgb: Rgb): string {
  return `#${rgb.map((c) => Math.round(Math.min(255, Math.max(0, c))).toString(16).padStart(2, "0")).join("")}`;
}

const toLinear = (c: number) => {
  const v = c / 255;
  return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
};
const fromLinear = (v: number) => 255 * (v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055);

/** WCAG relative luminance (0 black … 1 white). */
export function luminance(rgb: Rgb): number {
  const [r, g, b] = rgb.map(toLinear) as Rgb;
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** WCAG contrast ratio (1…21). */
export function contrast(a: Rgb, b: Rgb): number {
  const [x, y] = [luminance(a), luminance(b)].sort((p, q) => q - p) as [number, number];
  return (x + 0.05) / (y + 0.05);
}

export interface Oklch {
  l: number;
  c: number;
  /** Degrees. */
  h: number;
}

/** sRGB → OKLCH (Björn Ottosson's OKLab, in polar form). */
export function toOklch(rgb: Rgb): Oklch {
  const [r, g, b] = rgb.map(toLinear) as Rgb;
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const B = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  return { l: L, c: Math.hypot(A, B), h: ((Math.atan2(B, A) * 180) / Math.PI + 360) % 360 };
}

/** OKLCH → linear sRGB, unclamped (out of gamut when a channel leaves 0…1). */
function oklchToLinear({ l: L, c, h }: Oklch): Rgb {
  const A = c * Math.cos((h * Math.PI) / 180);
  const B = c * Math.sin((h * Math.PI) / 180);
  const l = (L + 0.3963377774 * A + 0.2158037573 * B) ** 3;
  const m = (L - 0.1055613458 * A - 0.0638541728 * B) ** 3;
  const s = (L - 0.0894841775 * A - 1.291485548 * B) ** 3;
  return [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ];
}

const inGamut = (lin: Rgb) => lin.every((v) => v >= -1e-4 && v <= 1 + 1e-4);

/** OKLCH → sRGB. Out-of-gamut colours lose chroma (never hue or lightness) until they fit. */
export function fromOklch(o: Oklch): Rgb {
  let lin = oklchToLinear(o);
  if (!inGamut(lin)) {
    let [lo, hi] = [0, o.c];
    for (let i = 0; i < 20; i++) {
      const mid = (lo + hi) / 2;
      if (inGamut(oklchToLinear({ ...o, c: mid }))) lo = mid;
      else hi = mid;
    }
    lin = oklchToLinear({ ...o, c: lo });
  }
  return lin.map((v) => fromLinear(Math.min(1, Math.max(0, v)))) as Rgb;
}

/** Relative luminance band an accent must sit in for `theme`. */
export function luminanceBand(theme: Theme): [number, number] {
  // contrast = (Lhi + 0.05) / (Llo + 0.05), solved for the accent's luminance.
  if (theme === "light") {
    const { min, max } = ACCENT_CONTRAST.light;
    return [1.05 / max - 0.05, 1.05 / min - 0.05];
  }
  const { min, onWhite } = ACCENT_CONTRAST.dark;
  return [min * (luminance(DARK_PANEL) + 0.05) - 0.05, 1.05 / onWhite - 0.05];
}

/** `rgb` made vivid enough and moved into `theme`'s luminance band, hue kept. */
export function accentFor(rgb: Rgb, theme: Theme): Rgb {
  const o = toOklch(rgb);
  const base: Oklch = { ...o, c: Math.max(o.c, MIN_CHROMA) };
  const [lo, hi] = luminanceBand(theme);
  const start = fromOklch(base);
  const y = luminance(start);
  if (y >= lo && y <= hi) return start;
  // Aim a hair inside the band so rounding to 8 bits cannot step out of it.
  const target = y < lo ? lo + 0.004 : hi - 0.004;
  let [a, b] = [0, 1];
  for (let i = 0; i < 28; i++) {
    const mid = (a + b) / 2;
    if (luminance(fromOklch({ ...base, l: mid })) < target) a = mid;
    else b = mid;
  }
  return fromOklch({ ...base, l: (a + b) / 2 });
}

/** The light and dark accents for a wallpaper colour (`#rrggbb`), or null if it is not one. */
export function wallpaperAccents(hex: string): { light: string; dark: string } | null {
  const rgb = parseHex(hex);
  if (!rgb) return null;
  return { light: toHex(accentFor(rgb, "light")), dark: toHex(accentFor(rgb, "dark")) };
}

export const surfaces = { light: WHITE, dark: DARK_PANEL } as const;
