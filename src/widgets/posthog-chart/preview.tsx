import { PostHogLogo } from "../../components/widget-kit/online/logos";
import { SAMPLE_STATS } from "../../components/widget-kit/online/posthog";
import { DataFastView } from "../datafast-chart/view";
import type { WidgetProps } from "../types";
import { POSTHOG_BLUE } from "./Widget";
import { messages } from "../../i18n";

export default function Preview(_: WidgetProps) {
  return <DataFastView total={SAMPLE_STATS.views} delta={SAMPLE_STATS.viewsDelta} days={SAMPLE_STATS.dailyViews} logo={<PostHogLogo size={17} />} title={messages().widgets.pageviews} unit={messages().widgets.pageviewsUnit} color={POSTHOG_BLUE} />;
}
