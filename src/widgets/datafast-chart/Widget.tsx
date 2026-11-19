import { BarsDisc } from "../../components/widget-kit/online/logos";
import { Unavailable } from "../../components/widget-kit/online/useOnline";
import type { WidgetProps } from "../types";

/** DataFast has no public API Open Dock can read yet. */
export default function Widget(_: WidgetProps) {
  return <Unavailable logo={<BarsDisc size={40} />} title="DataFast" why="Not connected yet" />;
}
