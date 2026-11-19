interface SparklineProps {
  values: number[];
  width: number;
  height: number;
  max?: number;
  color?: string;
  /** Line only, no area under it. */
  bare?: boolean;
}

/** Minimal area sparkline for short histories (last N samples). */
export function Sparkline({ values, width, height, max = 100, color = "var(--c-accent)", bare = false }: SparklineProps) {
  if (values.length < 2) return <svg width={width} height={height} />;
  const step = width / (values.length - 1);
  const pts = values.map((v, i) => [i * step, height - (Math.min(v, max) / max) * (height - 2) - 1] as const);
  const line = pts.map(([x, y], i) => `${i ? "L" : "M"}${x.toFixed(1)},${y.toFixed(1)}`).join(" ");
  return (
    <svg width={width} height={height} viewBox={`0 0 ${width} ${height}`} style={{ display: "block", overflow: "visible" }}>
      {!bare && <path d={`${line} L${width},${height} L0,${height} Z`} fill={color} opacity={0.14} />}
      <path d={line} fill="none" stroke={color} strokeWidth={1.6} strokeLinejoin="round" strokeLinecap="round" />
    </svg>
  );
}
