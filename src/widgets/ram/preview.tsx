import { MeterView } from "../../components/widget-kit/Meter";
import type { WidgetProps } from "../types";

export default function RamPreview({ size }: WidgetProps) {
  return <MeterView size={size} value={72} label="RAM" detail="11.0 of 15.3 GB" />;
}
