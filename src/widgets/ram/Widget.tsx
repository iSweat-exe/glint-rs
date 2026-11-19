import { MeterView } from "../../components/widget-kit/Meter";
import { useWidgetData } from "../../data/useWidgetData";
import type { WidgetProps } from "../types";

export const gb = (bytes: number) => (bytes / 1024 ** 3).toFixed(1);

export default function RamWidget({ size }: WidgetProps) {
  const { data } = useWidgetData("system");
  const mem = data?.memory ?? null;
  return (
    <MeterView
      size={size}
      value={mem ? mem.percent : null}
      label="RAM"
      detail={mem ? `${gb(mem.used)} of ${gb(mem.total)} GB` : " "}
    />
  );
}
