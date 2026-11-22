import { PostHogLogo } from "../../components/widget-kit/online/logos";
import { usePostHog } from "../../components/widget-kit/online/posthog";
import { OnlineState } from "../../components/widget-kit/online/useOnline";
import { StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";
import { number } from "../../i18n/intl";

export default function Widget({ instanceId, settings }: WidgetProps) {
  const { stats, error, updatedAt, project, retry } = usePostHog(settings);
  if (!stats) return <OnlineState instanceId={instanceId} logo={<PostHogLogo />} title="PostHog" error={error} retry={retry} missing={project ? null : messages().widgets.addProject} />;
  return (
    <StatCard
      logo={<PostHogLogo />}
      value={number(stats.visitors)}
      delta={stats.visitorsDelta}
      sub={messages().widgets.visitors7}
      spark={stats.dailyVisitors}
      updatedAt={updatedAt}
      error={error}
    />
  );
}
