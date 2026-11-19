import type { WidgetProps } from "../types";
import { StopwatchView } from "./view";

export default function StopwatchPreview({ size }: WidgetProps) {
  return <StopwatchView size={size} ms={0} running={false} laps={[]} still />;
}
