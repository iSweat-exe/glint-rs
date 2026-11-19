import type { WidgetProps } from "../types";
import { useBattery } from "../battery-ring/useBattery";
import { BatteryDotsView } from "./view";

export default function Widget({ size }: WidgetProps) {
  return <BatteryDotsView size={size} reading={useBattery()} />;
}
