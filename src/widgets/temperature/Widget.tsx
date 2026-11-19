import { useWidgetData } from "../../data/useWidgetData";
import type { WidgetProps } from "../types";
import { TemperatureView } from "./view";

export default function TemperatureWidget(_: WidgetProps) {
  const { data } = useWidgetData("system");
  return <TemperatureView temp={data?.temp ?? null} cpu={data ? data.cpu : null} ram={data?.memory?.percent ?? null} />;
}
