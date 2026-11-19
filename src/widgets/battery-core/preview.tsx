import type { WidgetProps } from "../types";
import { BatteryCoreView } from "./view";

export default function Preview({ size }: WidgetProps) {
  return <BatteryCoreView size={size} reading={{ percent: 86, charging: false, plugged: false, secondsLeft: 9000 }} />;
}
