import { MeterView } from "../../components/widget-kit/Meter";
import type { WidgetProps } from "../types";

const HISTORY = [12, 18, 15, 22, 30, 24, 19, 16, 21, 17, 14, 16];

export default function CpuPreview({ size }: WidgetProps) {
  return <MeterView size={size} value={16} label="CPU" history={HISTORY} />;
}
