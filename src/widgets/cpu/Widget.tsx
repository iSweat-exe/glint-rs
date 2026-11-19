import { MeterView, useHistory } from "../../components/widget-kit/Meter";
import { useWidgetData } from "../../data/useWidgetData";
import type { WidgetProps } from "../types";

export default function CpuWidget({ size }: WidgetProps) {
  const { data } = useWidgetData("system");
  const cpu = data ? data.cpu : null;
  const history = useHistory(cpu);
  return <MeterView size={size} value={cpu} label="CPU" history={history} />;
}
