import { memo } from "react";
import { useWidgetData } from "../../data/useWidgetData";
import type { SizeKey, WidgetProps } from "../types";
import s from "./styles.module.css";
import { fmt, messages } from "../../i18n";

export interface BatteryViewProps {
  size: SizeKey;
  /** null = no battery (desktop) or unknown. */
  percent: number | null;
  charging: boolean;
  secondsLeft: number | null;
}

function remaining(sec: number | null, charging: boolean): string {
  const t = messages().system;
  if (charging) return t.charging;
  if (sec === null) return t.onBattery;
  // Round to the minute first, so 59.5 min reads "1h 0m", never "60m".
  const total = Math.round(sec / 60);
  const h = Math.floor(total / 60);
  const m = total % 60;
  const c = messages().common;
  return fmt(t.left, { time: h ? fmt(c.hoursMinutes, { h, m }) : fmt(c.minutes, { m }) });
}

export const BatteryView = memo(function BatteryView({ size, percent, charging, secondsLeft }: BatteryViewProps) {
  const hasBattery = percent !== null;
  const level = hasBattery ? Math.max(0, Math.min(100, percent)) : 100;
  const low = hasBattery && level <= 20 && !charging;

  return (
    <div className={`${s.root} ${s[size]} ${low ? s.low : ""}`}>
      <div className={s.fill} style={{ height: `${Math.max(level, 8)}%` }}>
        <svg className={s.wave} viewBox="0 0 120 12" preserveAspectRatio="none" aria-hidden>
          <path d="M0 6 C 15 0, 25 0, 40 6 S 65 12, 80 6 S 105 0, 120 6 V12 H0 Z" />
          <path d="M120 6 C 135 0, 145 0, 160 6 S 185 12, 200 6 S 225 0, 240 6 V12 H120 Z" />
        </svg>
      </div>
      <div className={s.content}>
        <span className={s.main}>
          <span className="tnum">{hasBattery ? Math.round(level) : "AC"}</span>
          {size !== "small" && hasBattery && <small>%</small>}
        </span>
        {size !== "small" && <span className={s.sub}>{hasBattery ? remaining(secondsLeft, charging) : messages().system.pluggedIn}</span>}
      </div>
    </div>
  );
});

export default function BatteryWidget({ size }: WidgetProps) {
  const { data } = useWidgetData("system");
  const b = data?.battery;
  return (
    <BatteryView
      size={size}
      percent={b?.present ? b.percent : null}
      charging={!!b?.charging || (!!b?.acOnline && !!b?.present && (b.percent ?? 0) < 100)}
      secondsLeft={b?.secondsLeft ?? null}
    />
  );
}
