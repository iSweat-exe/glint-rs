import { PostHogLogo } from "../../components/widget-kit/online/logos";
import { usePostHog } from "../../components/widget-kit/online/posthog";
import { OnlineState } from "../../components/widget-kit/online/useOnline";
import { DataFastView } from "../datafast-chart/view";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";

/** PostHog's blue, for the line and its area. */
export const POSTHOG_BLUE = "#1d4aff";

export default function Widget({ instanceId, settings }: WidgetProps) {
  const { stats, error, project, retry } = usePostHog(settings);
  if (!stats) return <OnlineState instanceId={instanceId} logo={<PostHogLogo />} title="PostHog" error={error} retry={retry} missing={project ? null : messages().widgets.addProject} />;
  return <DataFastView total={stats.views} delta={stats.viewsDelta} days={stats.dailyViews} logo={<PostHogLogo size={17} />} title={messages().widgets.pageviews} unit={messages().widgets.pageviewsUnit} color={POSTHOG_BLUE} />;
}
