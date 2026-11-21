import { PostHogLogo } from "../../components/widget-kit/online/logos";
import { SAMPLE_STATS } from "../../components/widget-kit/online/posthog";
import { StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

export default function Preview(_: WidgetProps) {
  return <StatCard logo={<PostHogLogo />} value={SAMPLE_STATS.visitors.toLocaleString("en-US")} delta={SAMPLE_STATS.visitorsDelta} sub="visitors · 7 days" spark={SAMPLE_STATS.dailyVisitors} />;
}
