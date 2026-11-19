import { MailLogo } from "../../components/widget-kit/online/logos";
import { StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

export default function Preview(_: WidgetProps) {
  return <StatCard big logo={<MailLogo />} value="12" sub="Unread · +4 today" />;
}
