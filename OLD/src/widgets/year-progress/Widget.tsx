import { useNow } from "../../components/widget-kit/useNow";
import { DotGrid } from "../../components/widget-kit/tiles/Tiles";
import type { SizeKey, WidgetProps } from "../types";

export function yearFraction(d: Date): number {
  const start = new Date(d.getFullYear(), 0, 1).getTime();
  const end = new Date(d.getFullYear() + 1, 0, 1).getTime();
  return (d.getTime() - start) / (end - start);
}

export function YearProgressView({ size, date }: { size: SizeKey; date: Date }) {
  const pct = yearFraction(date);
  const cols = size === "large" ? 20 : 14;
  const total = cols * 4;
  return (
    <DotGrid total={total} lit={Math.floor(pct * total)} cols={cols} dot={size === "large" ? 6.4 : 6} gap={size === "large" ? 3 : 2.6} label={String(date.getFullYear())} pct={pct} />
  );
}

export default function Widget({ size }: WidgetProps) {
  return <YearProgressView size={size} date={useNow("minute")} />;
}
