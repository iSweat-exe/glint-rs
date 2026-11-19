import { SAMPLE_WEATHER } from "../../data/weather";
import type { WidgetProps } from "../types";
import { WeatherDetailsView } from "./Widget";

export default function Preview({ size }: WidgetProps) {
  return <WeatherDetailsView size={size} data={SAMPLE_WEATHER} />;
}
