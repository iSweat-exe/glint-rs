import { PlausibleLogo } from "../../components/widget-kit/online/logos";
import { StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

export default function Preview(_: WidgetProps) {
  return <StatCard logo={<PlausibleLogo />} value="8,214" delta={16} sub="visitors · 7 days" spark={[40, 42, 38, 47, 45, 52, 50, 58, 55, 63, 60, 70]} />;
}
