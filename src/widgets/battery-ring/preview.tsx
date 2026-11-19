import type { WidgetProps } from "../types";
import { BatteryRingView } from "./view";

export default function Preview({ size }: WidgetProps) {
  return <BatteryRingView size={size} reading={{ percent: 86, charging: true, plugged: true, secondsLeft: null }} />;
}
