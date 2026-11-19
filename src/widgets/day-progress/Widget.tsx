import { memo } from "react";
import { useNow } from "../../components/widget-kit/useNow";
import type { SizeKey, WidgetProps } from "../types";
import s from "./styles.module.css";

export interface DayProgressViewProps {
  size: SizeKey;
  date: Date;
}

export function dayFraction(d: Date): number {
  return (d.getHours() * 60 + d.getMinutes()) / 1440;
}

export const DayProgressView = memo(function DayProgressView({ size, date }: DayProgressViewProps) {
  const fraction = dayFraction(date);
  const hours = date.getHours();
  const label = date.toLocaleDateString("en-US", { month: "short", day: "numeric" });
  const pct = `${Math.floor(fraction * 100)}%`;

  return (
    <div className={`surface ${s.root} ${s[size]}`}>
      <div className={s.dots} aria-hidden>
        {Array.from({ length: 24 }, (_, i) => (
          <span key={i} className={i < hours ? s.on : i === hours ? s.now : undefined} />
        ))}
      </div>
      <div className={s.footer}>
        <span className={s.date}>{label}</span>
        <span className={`${s.pct} tnum`}>{pct}</span>
      </div>
    </div>
  );
});

export default function DayProgressWidget({ size }: WidgetProps) {
  const now = useNow("minute");
  return <DayProgressView size={size} date={now} />;
}
