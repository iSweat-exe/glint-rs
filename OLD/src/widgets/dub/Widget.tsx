import { DubLogo } from "../../components/widget-kit/online/logos";
import { OnlineState, useOnline } from "../../components/widget-kit/online/useOnline";
import { StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";
import { number } from "../../i18n/intl";

type Answer = { start: string; clicks: number }[];

export default function Widget({ instanceId }: WidgetProps) {
  const { data, error, updatedAt, retry } = useOnline<Answer>("dub", {});
  if (!Array.isArray(data) || data.length < 14) return <OnlineState instanceId={instanceId} logo={<DubLogo />} title="Dub" error={error} retry={retry} />;
  const days = data.map((d) => d.clicks);
  const week = days.slice(-7).reduce((a, b) => a + b, 0);
  const before = days.slice(-14, -7).reduce((a, b) => a + b, 0);
  return <StatCard logo={<DubLogo />} value={number(week)} delta={before ? ((week - before) / before) * 100 : 0} sub={messages().widgets.clicks7} spark={days.slice(-14)} updatedAt={updatedAt} error={error} />;
}
