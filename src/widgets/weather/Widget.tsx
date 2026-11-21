import { memo } from "react";
import type { WeatherData } from "../../data/types";
import { conditionLabel } from "../../data/weather";
import { deg, WeatherCard, WeatherEmpty } from "../../components/widget-kit/weather/WeatherCard";
import { WeatherIcon } from "../../components/widget-kit/weather/WeatherIcon";
import { useWeather } from "../../components/widget-kit/weather/useWeather";
import type { SizeKey, WidgetProps } from "../types";
import s from "./styles.module.css";

export interface ViewProps {
  size: SizeKey;
  data: WeatherData;
}

export const WeatherView = memo(function WeatherView({ size, data }: ViewProps) {
  const label = conditionLabel(data.condition, data.isDay);
  return (
    <WeatherCard condition={data.condition} isDay={data.isDay} className={`${s.root} ${s[size]}`}>
      <div className={s.left}>
        <span className={s.loc}>
          {data.location}
          <svg viewBox="0 0 12 12" width="7" height="7" fill="currentColor" aria-hidden>
            <path d="M11 1 1 5.2l4.3 1.5L6.8 11Z" />
          </svg>
        </span>
        <span className={s.temp}>{deg(data.temperature)}</span>
      </div>
      <div className={s.right}>
        <WeatherIcon condition={data.condition} isDay={data.isDay} size={size === "large" ? 22 : 19} />
        <div className={s.meta}>
          {size === "large" && <span className={s.cond}>{label}</span>}
          <span className={s.hl}>
            H:{deg(data.high)} L:{deg(data.low)}
          </span>
        </div>
      </div>
    </WeatherCard>
  );
});

export default function Live({ size }: WidgetProps) {
  const { data, status, error } = useWeather();
  if (!data) return <WeatherEmpty status={status} error={error} compact={false} />;
  return <WeatherView size={size} data={data} />;
}
