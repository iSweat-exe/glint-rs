import { TikTokLogo } from "../../components/widget-kit/online/logos";
import { fmtCount, StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

export default function Preview(_: WidgetProps) {
  return <StatCard big logo={<TikTokLogo />} value={fmtCount(8900)} sub={"@yourname"} />;
}
