import { XLogo } from "../../components/widget-kit/online/logos";
import { OnlineState, useOnline } from "../../components/widget-kit/online/useOnline";
import { fmtCount, StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

// The services answer in their own shapes; read defensively below.
// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Answer = any;

export default function Widget({ instanceId, settings }: WidgetProps) {
  const user = String(settings.user ?? "").trim().replace(/^@/, "");
  const { data, error } = useOnline<Answer>("x", user ? { user } : null);
  const value = data?.data?.public_metrics?.followers_count as number | undefined;
  if (value === undefined || value === null || Number.isNaN(value)) {
    return <OnlineState instanceId={instanceId} logo={<XLogo />} title="X Profile" error={error} missing={user ? null : "Add your user name in settings"} />;
  }
  return <StatCard big logo={<XLogo />} value={fmtCount(value)} sub={"followers"} />;
}
