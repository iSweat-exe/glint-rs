import type { WidgetProps } from "../types";
import { DataFastView } from "./view";

export default function Preview(_: WidgetProps) {
  return <DataFastView total={4049} delta={32} days={[210, 232, 240, 238, 246, 228, 224, 262, 270, 266, 280, 286, 282, 300]} />;
}
