import type { WidgetProps } from "../types";
import { ScreenTimeView } from "./view";

const HOURS = Array.from({ length: 24 }, (_, h) => ({ 14: 2600, 15: 300, 19: 600, 20: 1500, 21: 900 })[h] ?? 0);

export default function ScreenTimePreview(_: WidgetProps) {
  return <ScreenTimeView total={5880} hours={HOURS} />;
}
