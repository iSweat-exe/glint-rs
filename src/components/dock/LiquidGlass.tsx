import { memo, useEffect, useRef, useState } from "react";
import { GlassRenderer, type GlassParams } from "../../glass/renderer";
import { subscribeBackdrop } from "../../glass/source";
import { useIsDark } from "../../lib/useIsDark";
import { glass } from "../../styles/tokens";
import { resolveTuning, TUNING_DEFAULTS, type GlassTuning } from "../../glass/tuning";
import { useLayout } from "../../store/layout";
import s from "./Dock.module.css";

/** Per-surface adjustments: big reading surfaces want more frost and tint. */
export interface GlassLook {
  frost?: number;
  tint?: { light: [number, number, number, number]; dark: [number, number, number, number] };
}

function params(radius: number, dpr: number, dark: boolean, look: GlassLook, t: GlassTuning): GlassParams {
  const base = look.tint ?? glass.tint;
  const rgba = dark ? base.dark : base.light;
  // User tuning shifts every surface by the same amount, so the frostier
  // surfaces (gallery, menus) stay frostier than the dock.
  const tintShift = t.tint - TUNING_DEFAULTS.tint;
  const frostShift = t.frost - glass.frost;
  return {
    radius: radius * dpr,
    bezel: t.bezel * dpr,
    thickness: t.thickness * dpr,
    ior: t.ior,
    chroma: t.chroma,
    reach: t.reach * dpr,
    brightness: t.brightness,
    adapt: t.adapt,
    dark,
    dpr,
    frost: Math.max(0, (look.frost ?? glass.frost) + frostShift) + Math.log2(dpr),
    saturation: t.saturation,
    tint: [rgba[0], rgba[1], rgba[2], Math.min(0.95, Math.max(0, rgba[3] + tintShift))],
    lightAngleDeg: t.light,
    specular: (dark ? glass.specular.dark : glass.specular.light) * t.specular,
  };
}

/**
 * Refractive glass behind the dock's content. Until the first backdrop frame
 * arrives (or if WebGL / capture is unavailable) it stays transparent and the
 * CSS tint underneath shows instead.
 */
export const LiquidGlass = memo(function LiquidGlass({ radius, look }: { radius: number; look?: GlassLook }) {
  const ref = useRef<HTMLCanvasElement>(null);
  const [live, setLive] = useState(false);
  const dark = useIsDark();
  const lookRef = useRef(look);
  lookRef.current = look;
  const tuningRaw = useLayout((l) => l.settings.glass);
  const tuning = resolveTuning(tuningRaw);
  const tuningRef = useRef(tuning);
  tuningRef.current = tuning;
  const redraw = useRef<() => void>(() => {});

  useEffect(() => {
    const canvas = ref.current;
    if (!canvas) return;
    let renderer: GlassRenderer;
    try {
      renderer = new GlassRenderer(canvas);
    } catch (e) {
      console.warn("[glass] renderer unavailable:", e);
      return;
    }
    let frame = 0;
    const draw = () => {
      frame = 0;
      if (!renderer.ready) return;
      const dpr = window.devicePixelRatio || 1;
      const b = canvas.getBoundingClientRect();
      const w = Math.max(1, Math.round(b.width * dpr));
      const h = Math.max(1, Math.round(b.height * dpr));
      if (canvas.width !== w || canvas.height !== h) {
        canvas.width = w;
        canvas.height = h;
      }
      renderer.draw([b.left * dpr, b.top * dpr], params(radius, dpr, dark, lookRef.current ?? {}, tuningRef.current));
    };
    const schedule = () => {
      if (!frame) frame = requestAnimationFrame(draw);
    };
    redraw.current = schedule;
    const unsubscribe = subscribeBackdrop((b) => {
      renderer.setBackdrop(b);
      setLive(true);
      schedule();
    });
    const ro = new ResizeObserver(schedule);
    ro.observe(canvas);
    window.addEventListener("resize", schedule);
    return () => {
      unsubscribe();
      ro.disconnect();
      window.removeEventListener("resize", schedule);
      if (frame) cancelAnimationFrame(frame);
      renderer.dispose();
    };
  }, [radius, dark]);

  // Slider moved in Settings: redraw with the new values (no new renderer).
  const tuningKey = JSON.stringify(tuningRaw ?? null);
  useEffect(() => redraw.current(), [tuningKey]);

  return <canvas ref={ref} className={s.liquid} data-live={live || undefined} aria-hidden />;
});
