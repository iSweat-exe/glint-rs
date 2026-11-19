import { dockStyleOf } from "../../store/layoutModel";
import { useLayout } from "../../store/layout";
import { useMedia } from "../../lib/useMedia";
import { clearGlass, dockStyles } from "../../styles/tokens";
import { LiquidGlass, type GlassLook } from "./LiquidGlass";
import s from "./Dock.module.css";

/**
 * Background of every floating surface (dock, gallery, popovers): the CSS
 * tint, plus the refractive Liquid Glass when the dock style is a glass one.
 * The opaque styles (Black, White, Midnight) are the tint alone.
 * Surfaces without their own look (the dock) wear the style's glass: iOS is
 * the clear variant.
 */
export function GlassLayer({ radius, look, tint = true }: { radius: number; look?: GlassLook; tint?: boolean }) {
  const style = useLayout((l) => dockStyleOf(l.settings));
  // Reduce Transparency: the refractive layer goes, the (now opaque) tint stays.
  const opaque = useMedia("(prefers-reduced-transparency: reduce)");
  const liquid = dockStyles[style].material === "liquid" && !opaque;
  return (
    <>
      {tint && <div className={s.glass} aria-hidden />}
      {liquid && <LiquidGlass radius={radius} look={look ?? (style === "ios" ? clearGlass : undefined)} />}
    </>
  );
}
