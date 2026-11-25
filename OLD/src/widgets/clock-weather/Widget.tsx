import { memo } from "react";
import { useNow } from "../../components/widget-kit/useNow";
import { useWidgetData } from "../../data/useWidgetData";
import type { SizeKey, WidgetProps } from "../types";
import s from "./styles.module.css";
import { weekday as weekdayName } from "../../i18n/intl";

export interface ClockWeatherViewProps {
  size: SizeKey;
  date: Date;
  temperature: number | null;
  hour12: boolean;
}

function parts(date: Date, hour12: boolean) {
  const h = date.getHours();
  const m = String(date.getMinutes()).padStart(2, "0");
  const hh = hour12 ? String(h % 12 || 12) : String(h).padStart(2, "0");
  return {
    time: `${hh}:${m}`,
    suffix: hour12 ? (h < 12 ? "AM" : "PM") : "",
    weekday: weekdayName(date),
    day: date.getDate(),
  };
}

export const ClockWeatherView = memo(function ClockWeatherView({ size, date, temperature, hour12 }: ClockWeatherViewProps) {
  const p = parts(date, hour12);
  const temp = temperature === null ? "--" : `${Math.round(temperature)}°`;
  return (
    <div className={`${s.root} ${s[size]}`}>
      <div className={s.time}>
        <span className="tnum">{p.time}</span>
        {p.suffix && <small>{p.suffix}</small>}
      </div>
      <div className={s.date}>
        <span className={s.weekday}>{p.weekday}</span>
        <span className={`${s.day} tnum`}>{p.day}</span>
      </div>
      <div className={s.temp}>
        <span className="tnum">{temp}</span>
      </div>
    </div>
  );
});

export default function ClockWeatherWidget({ size, settings }: WidgetProps) {
  const now = useNow("minute");
  const weather = useWidgetData("weather");
  return (
    <ClockWeatherView
      size={size}
      date={now}
      temperature={weather.data?.temperature ?? null}
      hour12={settings.format === "12h"}
    />
  );
}
