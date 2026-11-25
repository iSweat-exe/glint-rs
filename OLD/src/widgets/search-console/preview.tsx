import { SearchConsoleLogo } from "../../components/widget-kit/online/logos";
import { StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";

export default function Preview(_: WidgetProps) {
  return <StatCard big logo={<SearchConsoleLogo size={46} />} value="834" delta={19} sub={messages().widgets.clicks} />;
}
