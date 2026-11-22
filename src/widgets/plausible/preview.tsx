import { PlausibleLogo } from "../../components/widget-kit/online/logos";
import { StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";
import { number } from "../../i18n/intl";

export default function Preview(_: WidgetProps) {
  return <StatCard logo={<PlausibleLogo />} value={number(8214)} delta={16} sub={messages().widgets.visitors7} spark={[40, 42, 38, 47, 45, 52, 50, 58, 55, 63, 60, 70]} />;
}
