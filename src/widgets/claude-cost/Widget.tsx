import { useWidgetData } from "../../data/useWidgetData";
import type { WidgetProps } from "../types";
import { totals } from "./model";
import { CostView } from "./view";
import { messages } from "../../i18n";

export default function Widget({ size }: WidgetProps) {
  const { data, status } = useWidgetData("ai-usage");
  const cost = data?.claudeCost;
  if (!cost) return <CostView size={size} totals={null} hint={status === "ready" ? messages().widgets.noClaudeLogs : messages().widgets.readingLogs} />;
  return <CostView size={size} totals={totals(cost)} topModel={cost.byModel[0]?.name} />;
}
