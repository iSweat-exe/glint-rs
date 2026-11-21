import type { WidgetProps } from "../types";
import { CostView } from "./view";

const DAYS = [3.1, 4.2, 0, 6.8, 5.5, 7.9, 2.4, 0, 8.6, 9.3, 4.1, 6.2, 7.7, 3.3, 0, 5.8, 10.4, 8.8, 6.1, 7.4, 2.9, 0, 9.9, 11.2, 6.6, 8.1, 7.3, 4.4, 9.1, 6.4];

export default function Preview({ size }: WidgetProps) {
  return <CostView size={size} totals={{ today: 6.42, week: 31.87, month: 128.4, all: 1874.25, days: DAYS }} topModel="Opus 5.5" />;
}
