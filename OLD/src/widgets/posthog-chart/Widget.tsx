import { PostHogLogo } from "../../components/widget-kit/online/logos";
import { caption, usePostHog, type PostHogQuery, type PostHogStats } from "../../components/widget-kit/online/posthog";
import { ui } from "../../components/widget-kit/online/posthog.i18n";
import { OnlineState } from "../../components/widget-kit/online/useOnline";
import { DataFastView } from "../datafast-chart/view";
import type { WidgetProps } from "../types";
import { messages, strings } from "../../i18n";

/** PostHog's blue, for the line and its area. */
export const POSTHOG_BLUE = "#1d4aff";

/** Pageviews by default; otherwise what the settings ask for. */
function titles(q: PostHogQuery, stats: PostHogStats) {
  const t = strings(ui);
  if (!stats.insight && q.metric === "events" && q.event === "$pageview") return { title: messages().widgets.pageviews, unit: messages().widgets.pageviewsUnit };
  return { title: caption(q, stats), unit: q.metric === "events" ? t.events : t.users };
}

export default function Widget({ instanceId, settings }: WidgetProps) {
  const { stats, error, project, query, retry } = usePostHog(settings, { fallbackMetric: "events" });
  if (!stats) return <OnlineState instanceId={instanceId} logo={<PostHogLogo />} title="PostHog" error={error} retry={retry} missing={project ? null : messages().widgets.addProject} />;
  const { title, unit } = titles(query, stats);
  const curve = stats.curve.length > 1 ? stats.curve : [stats.value, stats.value];
  return <DataFastView total={stats.value} delta={stats.delta} days={curve} labels={stats.curve.length > 1 ? stats.labels : undefined} logo={<PostHogLogo size={17} />} title={title} unit={unit} color={POSTHOG_BLUE} />;
}
