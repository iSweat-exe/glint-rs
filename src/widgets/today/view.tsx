import { memo } from "react";
import type { WeatherCondition } from "../../data/types";
import { WeatherIcon } from "../../components/widget-kit/weather/WeatherIcon";
import s from "./styles.module.css";
import { capitalize, dateTime, weekday as weekdayName } from "../../i18n/intl";

export interface TodayViewProps {
  date: Date;
  hour12: boolean;
  weather: { temperature: number; condition: WeatherCondition; isDay: boolean } | null;
}

/** Weekday in red over the date, a hairline, then the time over the weather. */
export const TodayView = memo(function TodayView({ date, hour12, weather }: TodayViewProps) {
  const h = date.getHours();
  const mm = String(date.getMinutes()).padStart(2, "0");
  const hh = hour12 ? String(h % 12 || 12) : String(h).padStart(2, "0");
  const weekday = capitalize(weekdayName(date, "long"));
  const day = dateTime(date, { month: "short", day: "numeric" });

  return (
    <div className={`surface ${s.root}`}>
      <div className={s.left}>
        <span className={s.weekday}>{weekday}</span>
        <span className={s.date}>{day}</span>
      </div>
      <span className={s.rule} aria-hidden />
      <div className={s.right}>
        <span className={s.time}>
          <span className="tnum">
            {hh}:{mm}
          </span>
          {hour12 && <small>{h < 12 ? "AM" : "PM"}</small>}
        </span>
        <span className={s.weather}>
          {weather && <WeatherIcon condition={weather.condition} isDay={weather.isDay} size={14} />}
          <span className="tnum">{weather ? `${Math.round(weather.temperature)}°` : "--°"}</span>
        </span>
      </div>
    </div>
  );
});
