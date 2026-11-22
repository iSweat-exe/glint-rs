import { BarsDisc } from "../../components/widget-kit/online/logos";
import { Unavailable } from "../../components/widget-kit/online/useOnline";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";

/** DataFast has no public API Glint can read yet. */
export default function Widget(_: WidgetProps) {
  return <Unavailable logo={<BarsDisc size={40} />} title="DataFast" why={messages().widgets.notConnected} />;
}
