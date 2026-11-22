import { memo } from "react";
import { useNow } from "../../components/widget-kit/useNow";
import type { SizeKey, WidgetProps } from "../types";
import { DotGrid } from "../../components/widget-kit/tiles/Tiles";
import { dateTime } from "../../i18n/intl";

export interface DayProgressViewProps {
  size: SizeKey;
  date: Date;
}

export function dayFraction(d: Date): number {
  return (d.getHours() * 60 + d.getMinutes()) / 1440;
}

/** 30 dots (48 minutes each), filling row by row, like the reference. */
export const DayProgressView = memo(function DayProgressView({ size, date }: DayProgressViewProps) {
  const fraction = dayFraction(date);
  const label = dateTime(date, { month: "short", day: "numeric" });
  const lit = Math.floor(fraction * 30);
  return size === "large" ? (
    <DotGrid total={30} lit={lit} cols={15} dot={10} gap={3.6} label={label} pct={fraction} />
  ) : (
    <DotGrid total={30} lit={lit} cols={10} dot={9} gap={3} label={label} pct={fraction} />
  );
});

export default function DayProgressWidget({ size }: WidgetProps) {
  const now = useNow("minute");
  return <DayProgressView size={size} date={now} />;
}
