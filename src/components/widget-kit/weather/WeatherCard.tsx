import { useSyncExternalStore } from "react";
import type { CSSProperties, ReactNode } from "react";
import type { DataStatus, WeatherCondition } from "../../../data/types";
import s from "./weather.module.css";
import { getState, onChange, refreshSource } from "../../../data/store";
import { FailureLine, RetryButton, StaleMark } from "../Freshness";
import { messages } from "../../../i18n";
import { weekday as weekdayName } from "../../../i18n/intl";

/** Sky gradients per condition, day and night (Apple Weather widget feel). */
const SKY: Record<WeatherCondition, [string, string, string, string]> = {
  //               day top    day bottom  night top  night bottom
  clear: ["#2a74d6", "#5aa7f2", "#0a1430", "#1d2b52"],
  "mostly-clear": ["#3479d2", "#6aa9ea", "#101a38", "#25335a"],
  "partly-cloudy": ["#4677b5", "#7fa3cf", "#151d36", "#2c3858"],
  cloudy: ["#5b6c83", "#8494a8", "#1f2632", "#38414f"],
  fog: ["#76818f", "#a1aab5", "#262c35", "#434b56"],
  drizzle: ["#4f6178", "#7a8a9e", "#1a212b", "#323c49"],
  rain: ["#44546a", "#6c7c90", "#161c25", "#2c3542"],
  "heavy-rain": ["#38465a", "#5d6c80", "#12171f", "#262e3a"],
  snow: ["#7489a5", "#a7b6c9", "#283044", "#46506a"],
  storm: ["#2e3645", "#525b6d", "#0f131a", "#272d39"],
};

export function skyGradient(condition: WeatherCondition, isDay: boolean): string {
  const [dt, db, nt, nb] = SKY[condition];
  return isDay ? `linear-gradient(180deg, ${dt} 0%, ${db} 100%)` : `linear-gradient(180deg, ${nt} 0%, ${nb} 100%)`;
}

interface CardProps {
  condition?: WeatherCondition;
  isDay?: boolean;
  className?: string;
  style?: CSSProperties;
  children: ReactNode;
}

/** Rounded sky card all weather widgets sit on. White text. */
export function WeatherCard({ condition = "partly-cloudy", isDay = true, className, style, children }: CardProps) {
  // Reads the shared source without subscribing to it: gallery previews
  // (which never start the source) see "idle" and show no mark.
  const live = useSyncExternalStore(
    (l) => onChange("weather", l),
    () => getState("weather"),
  );
  const failing = live.data !== undefined && (live.status === "error" || live.status === "offline");
  return (
    <div className={`${s.card} ${className ?? ""}`} style={{ background: skyGradient(condition, isDay), ...style }}>
      {failing && <StaleMark updatedAt={live.updatedAt} error={live.error ?? live.status} />}
      {children}
    </div>
  );
}

/** Shown while there is no data: loading, offline or no location yet. */
export function WeatherEmpty({ status, compact, error }: { status: DataStatus; compact?: boolean; error?: string }) {
  const retry = () => refreshSource("weather");
  if (status === "error" && !compact) {
    return (
      <WeatherCard className={s.empty}>
        <FailureLine className={s.emptyText} service="the weather service" error={error ?? "error"} onRetry={retry} />
      </WeatherCard>
    );
  }
  const text =
    status === "unconfigured"
      ? compact
        ? messages().kit.setCity
        : messages().kit.chooseCity
      : status === "offline"
        ? messages().kit.offline
        : status === "error"
          ? messages().common.retry
          : "";
  return (
    <WeatherCard className={s.empty}>
      {status === "error" ? (
        <RetryButton onRetry={retry} />
      ) : text ? (
        <span className={s.emptyText}>{text}</span>
      ) : (
        <span className={s.loading} />
      )}
    </WeatherCard>
  );
}

export const deg = (v: number) => `${Math.round(v)}°`;

export function weekday(date: string, index: number): string {
  if (index === 0) return messages().common.today;
  const [y, m, d] = date.split("-").map(Number);
  return weekdayName(new Date(y!, (m ?? 1) - 1, d ?? 1));
}

/** Minutes since midnight of a local "HH:MM". */
export const minutes = (hhmm: string) => {
  const [h, m] = hhmm.split(":").map(Number);
  return (h ?? 0) * 60 + (m ?? 0);
};
