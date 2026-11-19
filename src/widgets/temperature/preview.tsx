import type { WidgetProps } from "../types";
import { TemperatureView } from "./view";

export default function TemperaturePreview(_: WidgetProps) {
  return <TemperatureView temp={58} cpu={23} ram={65} />;
}
