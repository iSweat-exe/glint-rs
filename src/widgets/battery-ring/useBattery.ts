import { useWidgetData } from "../../data/useWidgetData";

export interface BatteryReading {
  /** null: no battery (desktop). */
  percent: number | null;
  charging: boolean;
  plugged: boolean;
  secondsLeft: number | null;
}

export function useBattery(): BatteryReading {
  const { data } = useWidgetData("system");
  const b = data?.battery;
  const percent = b?.present && b.percent !== null ? Math.max(0, Math.min(100, Math.round(b.percent))) : null;
  return {
    percent,
    charging: !!b?.charging || (!!b?.acOnline && percent !== null && percent < 100),
    plugged: !!b?.acOnline,
    secondsLeft: b?.secondsLeft ?? null,
  };
}

export function batteryLine(r: Pick<BatteryReading, "percent" | "charging" | "plugged" | "secondsLeft">): string {
  if (r.percent === null) return "No battery";
  if (r.charging) return "Charging";
  if (r.plugged) return "Plugged in";
  if (r.secondsLeft === null) return "On battery";
  const m = Math.round(r.secondsLeft / 60);
  return m >= 60 ? `${Math.floor(m / 60)}h ${m % 60}m left` : `${m}m left`;
}

/** Green, or red at 20% and below while not charging. */
export const batteryColor = (r: Pick<BatteryReading, "percent" | "charging">) =>
  r.percent !== null && r.percent <= 20 && !r.charging ? "var(--sys-red)" : "var(--sys-green)";
