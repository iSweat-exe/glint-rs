/**
 * Dock magnification, macOS style: icons near the cursor grow along a smooth
 * bell, their neighbours less, and the bar widens around them.
 *
 * Positions are in the row's *base* coordinates (as laid out without
 * magnification). The dock widens symmetrically around its centre, so near the
 * cursor base and on-screen positions agree, and the icon under the cursor is
 * the largest one.
 */
import { motionValue, useSpring, useTransform, type MotionValue } from "motion/react";
import { useRef } from "react";
import { create } from "zustand";
import { useLayout } from "../store/layout";
import type { DockSettings } from "../store/layoutModel";
import { dock } from "../styles/tokens";

/** Cursor x over the dock, in base row coordinates; Infinity when away. */
export const dockPointer: MotionValue<number> = motionValue(Infinity);

/** Half-width of the bell: icons up to ~3 slots away grow (60 px slot pitch). */
export const MAGNIFY_SPAN = 3 * (dock.appSlot + dock.gap);

export const MAGNIFY_DEFAULT = { enabled: false, size: 1.6 } as const;
export const MAGNIFY_MIN = 1.2;
export const MAGNIFY_MAX = 2;

/** Largest scale an icon reaches; 1 when magnification is off. */
export function magnifyMax(s: Pick<DockSettings, "magnification">): number {
  const m = { ...MAGNIFY_DEFAULT, ...s.magnification };
  return m.enabled ? Math.min(MAGNIFY_MAX, Math.max(MAGNIFY_MIN, m.size)) : 1;
}

/** Below this, magnifying is not worth it: the row is too full to grow. */
export const MAGNIFY_USEFUL = 1.08;

/**
 * The largest magnification whose wider bar still fits in `room` base px of
 * free width. The bell's weights add up to 3 slots, so the row grows by
 * 3 x slot x (max - 1).
 */
export function magnifyFitMax(max: number, room: number): number {
  if (max <= 1) return 1;
  return Math.min(max, 1 + Math.max(0, room) / (3 * dock.appSlot));
}

/** Scale of an icon whose centre is `distance` px from the cursor (raised-cosine bell). */
export function magnifyScale(distance: number, max: number, span = MAGNIFY_SPAN): number {
  if (max <= 1 || !Number.isFinite(distance)) return 1;
  const d = Math.abs(distance);
  if (d >= span) return 1;
  return 1 + (max - 1) * ((Math.cos((Math.PI * d) / span) + 1) / 2);
}

/**
 * Extra width (base px) the row gains at its peak: the bell's area over the
 * slot pitch, with the cursor on an icon. Used to size the region kept for it.
 */
export function magnifyExtra(max: number): number {
  if (max <= 1) return 0;
  const pitch = dock.appSlot + dock.gap;
  let sum = 0;
  for (let k = -3; k <= 3; k++) sum += magnifyScale(k * pitch, max) - 1;
  return Math.ceil(sum * dock.appSlot);
}

/** How far a fully magnified icon rises above the bar (CSS px, before the bar's zoom). */
export const magnifyLift = (max: number) => Math.ceil(dock.appIcon * (max - 1));

/**
 * The magnification zone: while the cursor is over the dock (and a little
 * after it leaves, while icons shrink back) the window region covers the whole
 * area the icons can reach, and stops following each frame.
 */
interface MagnifyState {
  /** Width (CSS px) the zone must cover, or null when not magnifying. */
  zone: number | null;
  set: (zone: number | null) => void;
  /** The magnification the screen has room for, when less than the setting (null: no limit). */
  fit: number | null;
  setFit: (fit: number | null) => void;
}

export const useMagnifyZone = create<MagnifyState>()((set) => ({
  zone: null,
  set: (zone) => set({ zone }),
  fit: null,
  setFit: (fit) => set({ fit }),
}));

/** The magnification icons really reach: the setting, lowered when the dock is too full for it. */
export function useMagnifyMax(): number {
  const max = useLayout((l) => magnifyMax(l.settings));
  const fit = useMagnifyZone((z) => z.fit);
  return fit === null ? max : Math.min(max, fit);
}

/** Follows the cursor closely, settles without bounce (like the Dock). */
const SPRING = { stiffness: 520, damping: 40, mass: 0.6 };

/**
 * Scale of an icon (a spring following the cursor) and the margin on each side
 * of its slot that widens the bar. `center` undefined: never magnifies.
 */
export function useMagnification(center: number | undefined, slot: number = dock.appSlot) {
  const max = useMagnifyMax();
  const live = useRef({ center, max });
  live.current = { center, max };
  const target = useTransform(dockPointer, (x) =>
    live.current.center === undefined ? 1 : magnifyScale(x - live.current.center, live.current.max),
  );
  const scale = useSpring(target, SPRING);
  const margin = useTransform(scale, (s) => (slot * (s - 1)) / 2);
  return { scale, margin };
}
