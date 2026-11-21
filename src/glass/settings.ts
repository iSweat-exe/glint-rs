/**
 * The Clear Glass settings a person can change (Settings › Appearance ›
 * Clear Glass), on top of the designed look (`clearGlass` in styles/tokens).
 * Only what reads as a choice: how much it bends, frost, colour fringe and
 * rim light. The optics underneath (index, curve, bezel, light angle) stay
 * as designed.
 */
import { useMemo } from "react";
import { useLayout } from "../store/layout";
import type { DockSettings } from "../store/layoutModel";
import { clearGlass } from "../styles/tokens";
import type { GpuLook } from "./gpu";

export interface GlassTuning {
  /** Strength of the refraction, 1 = as designed. */
  refraction: number;
  /** Frost (blur under the glass), CSS px. 0 = clear. */
  frost: number;
  /** Colour fringe at the rim (red/blue spread). GPU renderer only. */
  dispersion: number;
  /** Rim light opacity. */
  rim: number;
}

export const GLASS_DEFAULTS: GlassTuning = {
  refraction: 1,
  frost: 0,
  dispersion: 0.06,
  rim: clearGlass.specularOpacity,
};

/** Slider ranges. */
export const GLASS_RANGES: Record<keyof GlassTuning, { min: number; max: number; step: number }> = {
  refraction: { min: 0, max: 2, step: 0.05 },
  frost: { min: 0, max: 8, step: 0.5 },
  dispersion: { min: 0, max: 0.2, step: 0.01 },
  rim: { min: 0, max: 1, step: 0.05 },
};

const clamp = (v: number | undefined, k: keyof GlassTuning) => {
  const r = GLASS_RANGES[k];
  return typeof v === "number" && Number.isFinite(v) ? Math.min(r.max, Math.max(r.min, v)) : GLASS_DEFAULTS[k];
};

export function glassTuningOf(s: Pick<DockSettings, "glass">): GlassTuning {
  const g = s.glass ?? {};
  return { refraction: clamp(g.refraction, "refraction"), frost: clamp(g.frost, "frost"), dispersion: clamp(g.dispersion, "dispersion"), rim: clamp(g.rim, "rim") };
}

export function glassLookOf(t: GlassTuning): GpuLook {
  return { ...clearGlass, refraction: clearGlass.refraction * t.refraction, blur: t.frost, dispersion: t.dispersion, specularOpacity: t.rim };
}

/** The look every glass surface draws with, following the settings live. */
export function useGlassLook(): GpuLook {
  const refraction = useLayout((l) => glassTuningOf(l.settings).refraction);
  const frost = useLayout((l) => glassTuningOf(l.settings).frost);
  const dispersion = useLayout((l) => glassTuningOf(l.settings).dispersion);
  const rim = useLayout((l) => glassTuningOf(l.settings).rim);
  return useMemo(() => glassLookOf({ refraction, frost, dispersion, rim }), [refraction, frost, dispersion, rim]);
}
