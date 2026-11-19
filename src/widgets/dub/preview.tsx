import { DubLogo } from "../../components/widget-kit/online/logos";
import { StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

export default function Preview(_: WidgetProps) {
  return <StatCard logo={<DubLogo />} value="3,906" delta={9} sub="clicks · 7 days" spark={[30, 34, 31, 38, 35, 41, 39, 44, 42, 48, 46, 52]} />;
}
