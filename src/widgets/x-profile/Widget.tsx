import { XLogo } from "../../components/widget-kit/online/logos";
import { OnlineState, useOnline } from "../../components/widget-kit/online/useOnline";
import { fmtCount, StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";
import { widgetName } from "../i18n";

/** X API v2 `/users/by/username/:name?user.fields=public_metrics` (the parts read; any may be missing). */
interface Answer {
  data?: {
    public_metrics?: {
      followers_count?: number;
    };
  };
}

export default function Widget({ instanceId, settings }: WidgetProps) {
  const user = String(settings.user ?? "").trim().replace(/^@/, "");
  const { data, error, updatedAt, retry } = useOnline<Answer>("x", user ? { user } : null);
  const value = data?.data?.public_metrics?.followers_count;
  if (value === undefined || value === null || Number.isNaN(value)) {
    return <OnlineState instanceId={instanceId} logo={<XLogo />} title={widgetName("x-profile")} error={error} retry={retry} missing={user ? null : messages().widgets.addUser} />;
  }
  return <StatCard big logo={<XLogo />} value={fmtCount(value)} sub={messages().widgets.followers} updatedAt={updatedAt} error={error} />;
}
