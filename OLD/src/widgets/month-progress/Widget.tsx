import { useNow } from "../../components/widget-kit/useNow";
import { DotGrid } from "../../components/widget-kit/tiles/Tiles";
import type { SizeKey, WidgetProps } from "../types";
import { dateTime } from "../../i18n/intl";

export function MonthProgressView({ size, date }: { size: SizeKey; date: Date }) {
  const days = new Date(date.getFullYear(), date.getMonth() + 1, 0).getDate();
  const day = date.getDate();
  const pct = (day - 1 + (date.getHours() * 60 + date.getMinutes()) / 1440) / days;
  const label = dateTime(date, { month: "short", year: "numeric" });
  return size === "large" ? (
    <DotGrid total={days} lit={day} cols={16} dot={9} gap={3.4} label={label} pct={pct} />
  ) : (
    <DotGrid total={days} lit={day} cols={11} dot={8} gap={3} label={label} pct={pct} />
  );
}

export default function Widget({ size }: WidgetProps) {
  return <MonthProgressView size={size} date={useNow("minute")} />;
}
