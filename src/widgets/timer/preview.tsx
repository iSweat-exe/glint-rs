import type { WidgetProps } from "../types";
import { TimerView } from "./view";

export default function TimerPreview(_: WidgetProps) {
  return <TimerView ms={60_000} running={false} onPlay={() => {}} still />;
}
