import { YouTubeLogo } from "../../components/widget-kit/online/logos";
import { fmtCount, StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

export default function Preview(_: WidgetProps) {
  return <StatCard big logo={<YouTubeLogo />} value={fmtCount(12400)} sub={"@yourchannel"} />;
}
