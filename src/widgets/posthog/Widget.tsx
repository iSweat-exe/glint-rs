import { PostHogLogo } from "../../components/widget-kit/online/logos";
import { usePostHog } from "../../components/widget-kit/online/posthog";
import { OnlineState } from "../../components/widget-kit/online/useOnline";
import { StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

export default function Widget({ instanceId, settings }: WidgetProps) {
  const { stats, error, updatedAt, project, retry } = usePostHog(settings);
  if (!stats) return <OnlineState instanceId={instanceId} logo={<PostHogLogo />} title="PostHog" error={error} retry={retry} missing={project ? null : "Add your project in settings"} />;
  return (
    <StatCard
      logo={<PostHogLogo />}
      value={stats.visitors.toLocaleString("en-US")}
      delta={stats.visitorsDelta}
      sub="visitors · 7 days"
      spark={stats.dailyVisitors}
      updatedAt={updatedAt}
      error={error}
    />
  );
}
