import { useCallback, useState, type MouseEvent, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { dateTime } from "../../i18n/intl";

interface Tip {
  x: number;
  y: number;
  content: ReactNode;
}

/** Apple-style material: translucent, blurred, hairline edge, soft shadow. */
const box = {
  position: "fixed",
  zIndex: 100000,
  pointerEvents: "none",
  padding: "9px 12px",
  borderRadius: 14,
  background: "color-mix(in srgb, var(--c-tip, rgb(44, 44, 46)) 72%, transparent)",
  backdropFilter: "blur(24px) saturate(180%)",
  WebkitBackdropFilter: "blur(24px) saturate(180%)",
  border: "0.5px solid color-mix(in srgb, var(--c-text, #fff) 14%, transparent)",
  boxShadow: "0 8px 28px rgba(0,0,0,0.28), 0 1px 3px rgba(0,0,0,0.2)",
  color: "var(--c-text, #fff)",
  font: "500 12px/1.25 -apple-system, BlinkMacSystemFont, 'SF Pro Text', 'Segoe UI Variable Text', system-ui, sans-serif",
  letterSpacing: "-0.01em",
  whiteSpace: "nowrap",
  fontVariantNumeric: "tabular-nums",
  animation: "chart-tip-in 120ms cubic-bezier(0.2, 0, 0, 1)",
} as const;

const KEYFRAMES = "@keyframes chart-tip-in{from{opacity:0}to{opacity:1}}@media (prefers-reduced-motion:reduce){[role=tooltip]{animation:none!important}}";

/** "Jul 3", for the day `back` days before today. */
export function dayAgo(back: number): string {
  const d = new Date();
  d.setDate(d.getDate() - back);
  return dateTime(d, { month: "short", day: "numeric" });
}

/** A two-line tooltip body: a dim title over the value. */
export function TipText({ title, value }: { title?: ReactNode; value: ReactNode }) {
  return (
    <span style={{ display: "grid", gap: 2 }}>
      {title != null && <span style={{ fontSize: 11, fontWeight: 500, color: "var(--c-text-secondary, rgba(255,255,255,0.6))" }}>{title}</span>}
      <span style={{ fontSize: 15, fontWeight: 700, letterSpacing: "-0.025em" }}>{value}</span>
    </span>
  );
}

/**
 * Tooltip that follows the pointer. `show(e, content)` on mouse move,
 * `hide()` on leave; render `node` anywhere (it is portalled to <body>).
 */
export function useChartTip() {
  const [tip, setTip] = useState<Tip | null>(null);
  const show = useCallback((e: MouseEvent, content: ReactNode) => setTip({ x: e.clientX, y: e.clientY, content }), []);
  const hide = useCallback(() => setTip(null), []);
  const flip = tip ? tip.x > window.innerWidth - 170 : false;
  const node = tip
    ? createPortal(
        <div style={{ ...box, left: tip.x + (flip ? -12 : 14), top: tip.y - 12, transform: `translate(${flip ? "-100%" : "0"}, -100%)` }} role="tooltip">
          <style>{KEYFRAMES}</style>
          {tip.content}
        </div>,
        document.body,
      )
    : null;
  return { show, hide, node };
}

/** Fractional position (0..n-1) under the pointer, for a chart `n` samples wide. */
export function samplePos(e: MouseEvent, n: number): number {
  const r = e.currentTarget.getBoundingClientRect();
  const t = r.width ? (e.clientX - r.left) / r.width : 0;
  return Math.max(0, Math.min(n - 1, t * (n - 1)));
}

/** Value of `values` at fractional position `pos`, interpolated between its two neighbours. */
export function lerpAt(values: readonly number[], pos: number): number {
  const lo = Math.max(0, Math.min(Math.floor(pos), values.length - 2));
  const a = values[lo] ?? 0;
  const b = values[lo + 1] ?? a;
  return a + (b - a) * (pos - lo);
}

/** Index of the nearest sample under the pointer. */
export function sampleAt(e: MouseEvent, n: number): number {
  return Math.round(samplePos(e, n));
}
