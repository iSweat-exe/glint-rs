import { useWidgetData } from "../../data/useWidgetData";
import type { WidgetProps } from "../types";
import { pct, TopView } from "../top-cpu/view";
import { messages } from "../../i18n";

export default function Widget(_: WidgetProps) {
  const { data } = useWidgetData("processes");
  return <TopView rows={data?.ready ? data.cpu : []} format={pct} empty={messages().system.measuring} />;
}
