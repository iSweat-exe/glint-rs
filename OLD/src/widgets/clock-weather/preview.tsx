import type { WidgetProps } from "../types";
import { ClockWeatherView } from "./Widget";

/** Gallery preview: fixed sample time, like the reference (4:12 PM, 23°). */
const SAMPLE = new Date(2026, 9, 15, 16, 12);

export default function ClockWeatherPreview({ size }: WidgetProps) {
  return <ClockWeatherView size={size} date={SAMPLE} temperature={23} hour12 />;
}
