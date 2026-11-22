import { PostHogLogo } from "../../components/widget-kit/online/logos";
import { SAMPLE_STATS } from "../../components/widget-kit/online/posthog";
import { StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";
import { number } from "../../i18n/intl";

export default function Preview(_: WidgetProps) {
  return <StatCard logo={<PostHogLogo />} value={number(SAMPLE_STATS.visitors)} delta={SAMPLE_STATS.visitorsDelta} sub={messages().widgets.visitors7} spark={SAMPLE_STATS.dailyVisitors} />;
}
