import { useWidgetData } from "../../data/useWidgetData";
import type { WidgetProps } from "../types";
import { totals } from "./model";
import { CostView } from "./view";

export default function Widget({ size }: WidgetProps) {
  const { data, status } = useWidgetData("ai-usage");
  const cost = data?.claudeCost;
  if (!cost) return <CostView size={size} totals={null} hint={status === "ready" ? "No Claude Code logs on this PC" : "Reading logs…"} />;
  return <CostView size={size} totals={totals(cost)} topModel={cost.byModel[0]?.name} />;
}
