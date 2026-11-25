import { PostHogLogo } from "../../components/widget-kit/online/logos";
import { SAMPLE_VIEWS } from "../../components/widget-kit/online/posthog";
import { DataFastView } from "../datafast-chart/view";
import type { WidgetProps } from "../types";
import { POSTHOG_BLUE } from "./Widget";
import { messages } from "../../i18n";

export default function Preview(_: WidgetProps) {
  return <DataFastView total={SAMPLE_VIEWS.value} delta={SAMPLE_VIEWS.delta} days={SAMPLE_VIEWS.curve} logo={<PostHogLogo size={17} />} title={messages().widgets.pageviews} unit={messages().widgets.pageviewsUnit} color={POSTHOG_BLUE} />;
}
