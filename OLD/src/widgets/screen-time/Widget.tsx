import { useWidgetData } from "../../data/useWidgetData";
import type { WidgetProps } from "../types";
import { ScreenTimeView } from "./view";

export default function ScreenTimeWidget(_: WidgetProps) {
  const { data } = useWidgetData("screen-time");
  return <ScreenTimeView total={data ? data.total : null} hours={data?.hours ?? []} />;
}
