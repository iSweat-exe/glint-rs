import { PostHogLogo } from "../../components/widget-kit/online/logos";
import { SAMPLE_STATS } from "../../components/widget-kit/online/posthog";
import { DataFastView } from "../datafast-chart/view";
import type { WidgetProps } from "../types";
import { POSTHOG_BLUE } from "./Widget";

export default function Preview(_: WidgetProps) {
  return <DataFastView total={SAMPLE_STATS.views} delta={SAMPLE_STATS.viewsDelta} days={SAMPLE_STATS.dailyViews} logo={<PostHogLogo size={17} />} title="Pageviews" unit="pageviews" color={POSTHOG_BLUE} />;
}
