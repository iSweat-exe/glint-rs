import { useWidgetData } from "../../data/useWidgetData";
import type { WidgetProps } from "../types";
import { StorageView } from "./view";

export default function StorageWidget(_: WidgetProps) {
  const { data } = useWidgetData("system");
  const d = data?.disk;
  return <StorageView free={d ? d.free : null} total={d ? d.total : null} />;
}
