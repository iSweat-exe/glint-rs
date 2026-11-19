import { TikTokLogo } from "../../components/widget-kit/online/logos";
import { OnlineState, useOnline } from "../../components/widget-kit/online/useOnline";
import { fmtCount, StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

// The services answer in their own shapes; read defensively below.
// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Answer = any;

export default function Widget({ instanceId }: WidgetProps) {
  const { data, error } = useOnline<Answer>("tiktok", {});
  const value = data?.data?.user?.follower_count as number | undefined;
  if (value === undefined || value === null || Number.isNaN(value)) {
    return <OnlineState instanceId={instanceId} logo={<TikTokLogo />} title="TikTok" error={error} missing={null} />;
  }
  return <StatCard big logo={<TikTokLogo />} value={fmtCount(value)} sub={`@${data?.data?.user?.username ?? data?.data?.user?.display_name ?? ""}`} />;
}
