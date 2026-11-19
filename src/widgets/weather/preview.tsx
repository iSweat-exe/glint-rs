import { SAMPLE_WEATHER } from "../../data/weather";
import type { WidgetProps } from "../types";
import { WeatherView } from "./Widget";

export default function Preview({ size }: WidgetProps) {
  return <WeatherView size={size} data={SAMPLE_WEATHER} />;
}
