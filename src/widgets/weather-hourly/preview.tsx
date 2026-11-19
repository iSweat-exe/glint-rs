import { SAMPLE_WEATHER } from "../../data/weather";
import type { WidgetProps } from "../types";
import { HourlyView } from "./Widget";

export default function Preview({ size }: WidgetProps) {
  return <HourlyView size={size} data={SAMPLE_WEATHER} />;
}
