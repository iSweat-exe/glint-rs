import type { WidgetProps } from "../types";
import { YearProgressView } from "./Widget";

export default function Preview({ size }: WidgetProps) {
  return <YearProgressView size={size} date={new Date(2026, 9, 1, 12)} />;
}
