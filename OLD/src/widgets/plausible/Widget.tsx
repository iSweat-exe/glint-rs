import { PlausibleLogo } from "../../components/widget-kit/online/logos";
import { OnlineState, useOnline } from "../../components/widget-kit/online/useOnline";
import { StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";
import { number } from "../../i18n/intl";

interface Answer {
  aggregate: { results: { visitors: { value: number; change?: number } } };
  timeseries: { results: { visitors: number }[] };
}

export default function Widget({ instanceId, settings }: WidgetProps) {
  const site = String(settings.site ?? "").trim();
  const { data, error, updatedAt, retry } = useOnline<Answer>("plausible", site ? { site } : null);
  const v = data?.aggregate?.results?.visitors;
  if (!v) return <OnlineState instanceId={instanceId} logo={<PlausibleLogo />} title="Plausible" error={error} retry={retry} missing={site ? null : messages().widgets.addSite} />;
  return <StatCard logo={<PlausibleLogo />} value={number(v.value)} delta={v.change ?? 0} sub={messages().widgets.visitors7} spark={data.timeseries?.results?.map((r) => r.visitors)} updatedAt={updatedAt} error={error} />;
}
