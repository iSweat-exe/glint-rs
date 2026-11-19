/**
 * User adjustments of the Liquid Glass material (Settings > Liquid Glass).
 * Each value replaces the design token; the per-surface looks (gallery,
 * menus) keep their offsets on top of it, so they stay relatively frostier.
 */
import { glass } from "../styles/tokens";

export interface GlassTuning {
  bezel: number;
  thickness: number;
  ior: number;
  chroma: number;
  reach: number;
  frost: number;
  saturation: number;
  brightness: number;
  /** Tint opacity, 0..1 (theme colour). */
  tint: number;
  /** Multiplier of the light-dependent highlights. */
  specular: number;
  adapt: number;
  light: number;
}

export interface TuningField {
  key: keyof GlassTuning;
  label: string;
  hint: string;
  min: number;
  max: number;
  step: number;
  unit?: string;
}

/** Defaults: the tint is the average of the light and dark theme opacities. */
export const TUNING_DEFAULTS: GlassTuning = {
  bezel: glass.bezel,
  thickness: glass.thickness,
  ior: glass.ior,
  chroma: glass.chroma,
  reach: glass.reach,
  frost: glass.frost,
  saturation: glass.saturation,
  brightness: glass.brightness,
  tint: (glass.tint.light[3] + glass.tint.dark[3]) / 2,
  specular: 1,
  adapt: glass.adapt,
  light: glass.lightAngleDeg,
};

export const TUNING_FIELDS: TuningField[] = [
  { key: "frost", label: "Frost", hint: "Blur of what's behind", min: 0, max: 5, step: 0.1 },
  { key: "tint", label: "Tint", hint: "Opacity of the theme colour", min: 0, max: 0.9, step: 0.01 },
  { key: "saturation", label: "Vibrancy", hint: "Colour saturation", min: 0.5, max: 2.5, step: 0.05 },
  { key: "brightness", label: "Brightness", hint: "Lift of the content", min: 0.7, max: 1.4, step: 0.01 },
  { key: "thickness", label: "Thickness", hint: "Strength of the lensing", min: 0, max: 80, step: 1, unit: "px" },
  { key: "bezel", label: "Bezel", hint: "Width of the curved rim", min: 4, max: 48, step: 1, unit: "px" },
  { key: "ior", label: "Refraction", hint: "Index of refraction", min: 1, max: 2.4, step: 0.01 },
  { key: "reach", label: "Edge capture", hint: "Content pulled in at the rim", min: 0, max: 24, step: 0.5, unit: "px" },
  { key: "chroma", label: "Dispersion", hint: "Rainbow fringe on the rim", min: 0, max: 0.3, step: 0.005 },
  { key: "specular", label: "Highlights", hint: "Rim light and glare", min: 0, max: 2.5, step: 0.05, unit: "×" },
  { key: "light", label: "Light angle", hint: "Where the light comes from", min: -180, max: 180, step: 1, unit: "°" },
  { key: "adapt", label: "Adaptivity", hint: "Tint reacts to bright or dark content", min: 0, max: 1, step: 0.05 },
];

/** Settings value (possibly partial or from an older version) -> full tuning. */
export function resolveTuning(t: Partial<GlassTuning> | undefined): GlassTuning {
  const out = { ...TUNING_DEFAULTS };
  for (const f of TUNING_FIELDS) {
    const v = t?.[f.key];
    if (typeof v === "number" && Number.isFinite(v)) out[f.key] = Math.min(f.max, Math.max(f.min, v));
  }
  return out;
}
