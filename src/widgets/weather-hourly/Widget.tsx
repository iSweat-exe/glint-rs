import { memo } from "react";
import type { WeatherData } from "../../data/types";
import { deg, WeatherCard, WeatherEmpty } from "../../components/widget-kit/weather/WeatherCard";
import { WeatherIcon } from "../../components/widget-kit/weather/WeatherIcon";
import { useWeather } from "../../components/widget-kit/weather/useWeather";
import type { SizeKey, WidgetProps } from "../types";
import s from "./styles.module.css";
import { messages } from "../../i18n";

export interface ViewProps {
  size: SizeKey;
  data: WeatherData;
}

export const HourlyView = memo(function HourlyView({ size, data }: ViewProps) {
  const hours = data.hourly.slice(0, size === "xlarge" ? 7 : 4);
  return (
    <WeatherCard condition={data.condition} isDay={data.isDay} className={`${s.root} ${s[size]}`}>
      {hours.map((h, i) => (
        <div key={h.time} className={s.hour}>
          <span className={s.time}>{i === 0 ? messages().weather.now : h.time.slice(0, 2)}</span>
          <div className={s.sky}>
            <WeatherIcon condition={h.condition} isDay={h.isDay} size={18} />
            <span className={s.pop} style={{ visibility: h.pop >= 20 ? "visible" : "hidden" }}>
              {Math.round(h.pop / 10) * 10}%
            </span>
          </div>
          <span className={s.temp}>{deg(i === 0 ? data.temperature : h.temp)}</span>
        </div>
      ))}
    </WeatherCard>
  );
});

export default function Live({ size }: WidgetProps) {
  const { data, status, error } = useWeather();
  if (!data) return <WeatherEmpty status={status} error={error} compact={false} />;
  return <HourlyView size={size} data={data} />;
}
