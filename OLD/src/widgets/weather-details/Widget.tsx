import { memo } from "react";
import type { WeatherData } from "../../data/types";
import { conditionLabel } from "../../data/weather";
import { deg, WeatherCard, WeatherEmpty } from "../../components/widget-kit/weather/WeatherCard";
import { WeatherIcon } from "../../components/widget-kit/weather/WeatherIcon";
import { useWeather } from "../../components/widget-kit/weather/useWeather";
import type { SizeKey, WidgetProps } from "../types";
import s from "./styles.module.css";
import { messages } from "../../i18n";
import { number, percent } from "../../i18n/intl";

export interface ViewProps {
  size: SizeKey;
  data: WeatherData;
}

export const WeatherDetailsView = memo(function WeatherDetailsView({ size, data }: ViewProps) {
  const stats = [
    { label: messages().widgets.feels, value: deg(data.apparent), unit: "" },
    { label: messages().weather.humidity, value: percent(Math.round(data.humidity) / 100), unit: "" },
    { label: messages().weather.wind, value: number(Math.round(data.wind)), unit: "km/h" },
    { label: "UV", value: `${Math.round(data.uv)}`, unit: "" },
  ];
  return (
    <WeatherCard condition={data.condition} isDay={data.isDay} className={`${s.root} ${s[size]}`}>
      <div className={s.now}>
        <WeatherIcon condition={data.condition} isDay={data.isDay} size={size === "xlarge" ? 24 : 20} />
        <span className={s.temp}>{deg(data.temperature)}</span>
        {size === "xlarge" && <span className={s.cond}>{conditionLabel(data.condition, data.isDay)}</span>}
      </div>
      <div className={s.stats}>
        {stats.map((st) => (
          <div key={st.label} className={s.stat}>
            <span className={s.label}>{st.label}</span>
            <span className={s.value}>
              {st.value}
              {st.unit && <small>{st.unit}</small>}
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
  return <WeatherDetailsView size={size} data={data} />;
}
