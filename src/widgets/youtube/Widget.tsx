import { YouTubeLogo } from "../../components/widget-kit/online/logos";
import { OnlineState, useOnline } from "../../components/widget-kit/online/useOnline";
import { fmtCount, StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

// The services answer in their own shapes; read defensively below.
// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Answer = any;
const num = (v: unknown) => (v === undefined || v === null ? undefined : Number(v));

export default function Widget({ instanceId, settings }: WidgetProps) {
  const channel = String(settings.channel ?? "").trim();
  const { data, error } = useOnline<Answer>("youtube", channel ? { channel } : null);
  const value = num(data?.items?.[0]?.statistics?.subscriberCount) as number | undefined;
  if (value === undefined || value === null || Number.isNaN(value)) {
    return <OnlineState instanceId={instanceId} logo={<YouTubeLogo />} title="YouTube" error={error} missing={channel ? null : "Add your channel in settings"} />;
  }
  return <StatCard big logo={<YouTubeLogo />} value={fmtCount(value)} sub={`@${(data?.items?.[0]?.snippet?.customUrl ?? channel).replace(/^@/, "")}`} />;
}
