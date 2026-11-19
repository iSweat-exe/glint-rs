import type { WidgetProps } from "../types";
import { BatteryView } from "./Widget";

export default function BatteryPreview({ size }: WidgetProps) {
  return <BatteryView size={size} percent={88} charging secondsLeft={null} />;
}
