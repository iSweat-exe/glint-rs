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

export const WeatherStatusView = memo(function WeatherStatusView({ size, data }: ViewProps) {
  const label = conditionLabel(data.condition, data.isDay);
  return (
    <WeatherCard condition={data.condition} isDay={data.isDay} className={`${s.root} ${s[size]}`}>
      <WeatherIcon condition={data.condition} isDay={data.isDay} size={size === "small" ? 26 : 30} />
      <div className={s.text}>
        <span className={s.temp}>{deg(data.temperature)}</span>
        {size !== "small" && <span className={s.cond}>{label}</span>}
      </div>
    </WeatherCard>
  );
});

export default function Live({ size }: WidgetProps) {
  const { data, status, error } = useWeather();
  if (!data) return <WeatherEmpty status={status} error={error} compact={size === "small"} />;
  return <WeatherStatusView size={size} data={data} />;
}
