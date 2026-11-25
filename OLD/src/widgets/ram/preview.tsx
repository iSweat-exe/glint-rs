import { MeterView } from "../../components/widget-kit/Meter";
import type { WidgetProps } from "../types";
import { fmt, messages } from "../../i18n";
import { number } from "../../i18n/intl";

export default function RamPreview({ size }: WidgetProps) {
  return <MeterView size={size} value={72} label="RAM" detail={fmt(messages().samples.ramDetail, { used: number(11, { minimumFractionDigits: 1 }), total: `${number(15.3)} GB` })} />;
}
