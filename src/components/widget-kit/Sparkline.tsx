import { useState, type ReactNode } from "react";
import { lerpAt, samplePos, useChartTip } from "./ChartTip";

interface SparklineProps {
  values: number[];
  width: number;
  height: number;
  max?: number;
  color?: string;
  /** Line only, no area under it. */
  bare?: boolean;
  /** Pass to show a tooltip and a marker under the pointer: what to say about sample `i`. */
  tip?: (value: number, index: number, pos: number) => ReactNode;
}

/** Minimal area sparkline for short histories (last N samples). */
export function Sparkline({ values, width, height, max = 100, color = "var(--c-accent)", bare = false, tip }: SparklineProps) {
  const t = useChartTip();
  const [at, setAt] = useState<number | null>(null);
  if (values.length < 2) return <svg width={width} height={height} />;
  const step = width / (values.length - 1);
  const pts = values.map((v, i) => [i * step, height - (Math.min(v, max) / max) * (height - 2) - 1] as const);
  const line = pts.map(([x, y], i) => `${i ? "L" : "M"}${x.toFixed(1)},${y.toFixed(1)}`).join(" ");
  // The marker slides along the line between samples; only the text snaps to the nearest one.
  let hot: readonly [number, number] | null = null;
  if (at !== null) {
    const lo = Math.min(Math.floor(at), pts.length - 2);
    const f = at - lo;
    hot = [pts[lo]![0] + (pts[lo + 1]![0] - pts[lo]![0]) * f, pts[lo]![1] + (pts[lo + 1]![1] - pts[lo]![1]) * f];
  }
  return (
    <>
      <svg
        width={width}
        height={height}
        viewBox={`0 0 ${width} ${height}`}
        style={{ display: "block", overflow: "visible", cursor: tip ? "crosshair" : undefined }}
        onMouseMove={
          tip
            ? (e) => {
                const p = samplePos(e, values.length);
                const i = Math.round(p);
                setAt(p);
                t.show(e, tip(lerpAt(values, p), i, p));
              }
            : undefined
        }
        onMouseLeave={
          tip
            ? () => {
                setAt(null);
                t.hide();
              }
            : undefined
        }
      >
        {!bare && <path d={`${line} L${width},${height} L0,${height} Z`} fill={color} opacity={0.14} />}
        <path d={line} fill="none" stroke={color} strokeWidth={1.6} strokeLinejoin="round" strokeLinecap="round" />
        {tip && <rect x={0} y={-6} width={width} height={height + 12} fill="transparent" />}
        {hot && (
          <>
            <line x1={hot[0]} x2={hot[0]} y1={0} y2={height} stroke={color} strokeOpacity={0.35} strokeWidth={1} />
            <circle cx={hot[0]} cy={hot[1]} r={3} fill={color} stroke="var(--c-tip, #222)" strokeWidth={1.5} />
          </>
        )}
      </svg>
      {t.node}
    </>
  );
}
