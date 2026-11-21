import { useLayout } from "../../store/layout";
import { dockStyleOf } from "../../store/layoutModel";
import { useMedia } from "../../lib/useMedia";
import { dockStyles } from "../../styles/tokens";
import { useGlassLook } from "../../glass/settings";
import { LiquidGlass } from "./LiquidGlass";
import s from "./Dock.module.css";

/** Clear Glass is on (Clear style), unless the system asks for less transparency. */
export function useLiquid(): boolean {
  const style = useLayout((l) => dockStyleOf(l.settings));
  const opaque = useMedia("(prefers-reduced-transparency: reduce)");
  return dockStyles[style].material === "liquid" && !opaque;
}

/**
 * Background of every floating surface (dock, gallery, popovers): the tint
 * of the dock style and, for Clear, the Clear Glass refracting what is
 * behind. `radius` is the surface's corner radius (the glass needs it).
 */
export function GlassLayer({ radius = 12 }: { radius?: number }) {
  const liquid = useLiquid();
  // The designed look plus the person's tuning (Settings › Appearance › Clear Glass).
  const look = useGlassLook();
  if (liquid) return <LiquidGlass radius={radius} look={look} />;
  return <div className={s.glass} aria-hidden />;
}
