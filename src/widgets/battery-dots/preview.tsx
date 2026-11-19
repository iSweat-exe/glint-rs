import type { WidgetProps } from "../types";
import { BatteryDotsView } from "./view";

export default function Preview({ size }: WidgetProps) {
  return <BatteryDotsView size={size} reading={{ percent: 86, charging: false, plugged: false, secondsLeft: null }} />;
}
