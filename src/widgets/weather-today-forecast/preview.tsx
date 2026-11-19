import { SAMPLE_WEATHER } from "../../data/weather";
import type { WidgetProps } from "../types";
import { TodayForecastView } from "./Widget";

export default function Preview({ size }: WidgetProps) {
  return <TodayForecastView size={size} data={SAMPLE_WEATHER} />;
}
