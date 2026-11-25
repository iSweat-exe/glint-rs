import { useNow } from "../../components/widget-kit/useNow";
import { useWeather } from "../../components/widget-kit/weather/useWeather";
import type { WidgetProps } from "../types";
import { TodayView } from "./view";

export default function TodayWidget({ settings }: WidgetProps) {
  const now = useNow("minute");
  const { data } = useWeather();
  return (
    <TodayView
      date={now}
      hour12={settings.format !== "24h"}
      weather={data ? { temperature: data.temperature, condition: data.condition, isDay: data.isDay } : null}
    />
  );
}
