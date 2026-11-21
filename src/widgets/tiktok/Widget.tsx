import { TikTokLogo } from "../../components/widget-kit/online/logos";
import { OnlineState, useOnline } from "../../components/widget-kit/online/useOnline";
import { fmtCount, StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

/** TikTok `/v2/user/info/` (the parts read; any may be missing). */
interface Answer {
  data?: {
    user?: {
      follower_count?: number;
      username?: string;
      display_name?: string;
    };
  };
}

export default function Widget({ instanceId }: WidgetProps) {
  const { data, error, updatedAt, retry } = useOnline<Answer>("tiktok", {});
  const value = data?.data?.user?.follower_count;
  if (value === undefined || value === null || Number.isNaN(value)) {
    return <OnlineState instanceId={instanceId} logo={<TikTokLogo />} title="TikTok" error={error} retry={retry} missing={null} />;
  }
  return <StatCard big logo={<TikTokLogo />} value={fmtCount(value)} sub={`@${data?.data?.user?.username ?? data?.data?.user?.display_name ?? ""}`} updatedAt={updatedAt} error={error} />;
}
