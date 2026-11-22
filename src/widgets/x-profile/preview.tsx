import { XLogo } from "../../components/widget-kit/online/logos";
import { fmtCount, StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";

export default function Preview(_: WidgetProps) {
  return <StatCard big logo={<XLogo />} value={fmtCount(2400)} sub={messages().widgets.followers} />;
}
