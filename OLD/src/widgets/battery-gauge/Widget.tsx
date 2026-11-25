import type { WidgetProps } from "../types";
import { useBattery } from "../battery-ring/useBattery";
import { BatteryGaugeView } from "./view";

export default function Widget({ size }: WidgetProps) {
  return <BatteryGaugeView size={size} reading={useBattery()} />;
}
