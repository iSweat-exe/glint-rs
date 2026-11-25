import { SAMPLE_WEATHER } from "../../data/weather";
import type { WidgetProps } from "../types";
import { SunView } from "./Widget";

export default function Preview({ size }: WidgetProps) {
  return <SunView size={size} data={SAMPLE_WEATHER} />;
}
