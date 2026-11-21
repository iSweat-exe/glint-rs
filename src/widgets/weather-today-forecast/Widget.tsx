import { memo } from "react";
import type { WeatherData } from "../../data/types";
import { deg, WeatherCard, WeatherEmpty, weekday } from "../../components/widget-kit/weather/WeatherCard";
import { WeatherIcon } from "../../components/widget-kit/weather/WeatherIcon";
import { useWeather } from "../../components/widget-kit/weather/useWeather";
import type { SizeKey, WidgetProps } from "../types";
import s from "./styles.module.css";

export interface ViewProps {
  size: SizeKey;
  data: WeatherData;
}

export const TodayForecastView = memo(function TodayForecastView({ size, data }: ViewProps) {
  const days = data.daily.slice(1, size === "xlarge" ? 6 : 4);
  return (
    <WeatherCard condition={data.condition} isDay={data.isDay} className={`${s.root} ${s[size]}`}>
      <div className={s.today}>
        {size === "xlarge" && <span className={s.loc}>{data.location}</span>}
        <div className={s.nowRow}>
          <span className={s.temp}>{deg(data.temperature)}</span>
          <WeatherIcon condition={data.condition} isDay={data.isDay} size={size === "xlarge" ? 20 : 18} />
        </div>
        <span className={s.hl}>
          H:{deg(data.high)} L:{deg(data.low)}
        </span>
      </div>
      <div className={s.days}>
        {days.map((d, i) => (
          <div key={d.date} className={s.day}>
            <span className={s.dayName}>{weekday(d.date, i + 1)}</span>
            <WeatherIcon condition={d.condition} size={17} />
            <span className={s.range}>
              <b>{deg(d.high)}</b>
              <span>{deg(d.low)}</span>
            </span>
          </div>
        ))}
      </div>
    </WeatherCard>
  );
});

export default function Live({ size }: WidgetProps) {
  const { data, status, error } = useWeather();
  if (!data) return <WeatherEmpty status={status} error={error} compact={false} />;
  return <TodayForecastView size={size} data={data} />;
}
