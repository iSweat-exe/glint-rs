import type { WidgetProps } from "../types";
import { useBattery } from "./useBattery";
import { BatteryRingView } from "./view";

export default function Widget({ size }: WidgetProps) {
  return <BatteryRingView size={size} reading={useBattery()} />;
}
