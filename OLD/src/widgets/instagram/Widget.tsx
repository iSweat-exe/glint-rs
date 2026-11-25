import { InstagramLogo } from "../../components/widget-kit/online/logos";
import { OnlineState, useOnline } from "../../components/widget-kit/online/useOnline";
import { fmtCount, StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

/** Instagram Graph API `/me?fields=username,followers_count` (the parts read; any may be missing). */
interface Answer {
  username?: string;
  followers_count?: number;
}

export default function Widget({ instanceId }: WidgetProps) {
  const { data, error, updatedAt, retry } = useOnline<Answer>("instagram", {});
  const value = data?.followers_count;
  if (value === undefined || value === null || Number.isNaN(value)) {
    return <OnlineState instanceId={instanceId} logo={<InstagramLogo />} title="Instagram" error={error} retry={retry} missing={null} />;
  }
  return <StatCard big logo={<InstagramLogo />} value={fmtCount(value)} sub={`@${data?.username ?? ""}`} updatedAt={updatedAt} error={error} />;
}
