import type { WidgetProps } from "../types";
import { DayProgressView } from "./Widget";

const SAMPLE = new Date(2026, 9, 1, 17, 4);

export default function DayProgressPreview({ size }: WidgetProps) {
  return <DayProgressView size={size} date={SAMPLE} />;
}
