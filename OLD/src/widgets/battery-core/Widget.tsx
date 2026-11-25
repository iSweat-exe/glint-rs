import type { WidgetProps } from "../types";
import { useBattery } from "../battery-ring/useBattery";
import { BatteryCoreView } from "./view";

export default function Widget({ size }: WidgetProps) {
  return <BatteryCoreView size={size} reading={useBattery()} />;
}
