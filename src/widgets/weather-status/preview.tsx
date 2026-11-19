import { SAMPLE_WEATHER } from "../../data/weather";
import type { WidgetProps } from "../types";
import { WeatherStatusView } from "./Widget";

export default function Preview({ size }: WidgetProps) {
  return <WeatherStatusView size={size} data={SAMPLE_WEATHER} />;
}
