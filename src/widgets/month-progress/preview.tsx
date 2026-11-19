import type { WidgetProps } from "../types";
import { MonthProgressView } from "./Widget";

export default function Preview({ size }: WidgetProps) {
  return <MonthProgressView size={size} date={new Date(2026, 9, 1, 23, 10)} />;
}
