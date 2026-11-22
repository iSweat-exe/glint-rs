import { YouTubeLogo } from "../../components/widget-kit/online/logos";
import { OnlineState, useOnline } from "../../components/widget-kit/online/useOnline";
import { fmtCount, StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";

/** YouTube Data API `channels?part=statistics,snippet` (the parts read; any may be missing). Counts come as strings. */
interface Answer {
  items?: {
    statistics?: { subscriberCount?: string };
    snippet?: { customUrl?: string };
  }[];
}
const num = (v: string | number | undefined | null) => (v === undefined || v === null ? undefined : Number(v));

export default function Widget({ instanceId, settings }: WidgetProps) {
  const channel = String(settings.channel ?? "").trim();
  const { data, error, updatedAt, retry } = useOnline<Answer>("youtube", channel ? { channel } : null);
  const value = num(data?.items?.[0]?.statistics?.subscriberCount);
  if (value === undefined || value === null || Number.isNaN(value)) {
    return <OnlineState instanceId={instanceId} logo={<YouTubeLogo />} title="YouTube" error={error} retry={retry} missing={channel ? null : messages().widgets.addChannel} />;
  }
  return <StatCard big logo={<YouTubeLogo />} value={fmtCount(value)} sub={`@${(data?.items?.[0]?.snippet?.customUrl ?? channel).replace(/^@/, "")}`} updatedAt={updatedAt} error={error} />;
}
