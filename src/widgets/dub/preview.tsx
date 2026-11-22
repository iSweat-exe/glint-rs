import { DubLogo } from "../../components/widget-kit/online/logos";
import { StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";
import { number } from "../../i18n/intl";

export default function Preview(_: WidgetProps) {
  return <StatCard logo={<DubLogo />} value={number(3906)} delta={9} sub={messages().widgets.clicks7} spark={[30, 34, 31, 38, 35, 41, 39, 44, 42, 48, 46, 52]} />;
}
