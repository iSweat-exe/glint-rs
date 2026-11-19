import type { WidgetProps } from "../types";
import { BatteryGaugeView } from "./view";

export default function Preview({ size }: WidgetProps) {
  return <BatteryGaugeView size={size} reading={{ percent: 86, charging: false, plugged: false, secondsLeft: null }} />;
}
