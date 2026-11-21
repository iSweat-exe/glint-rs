import { PlausibleLogo } from "../../components/widget-kit/online/logos";
import { OnlineState, useOnline } from "../../components/widget-kit/online/useOnline";
import { StatCard } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

interface Answer {
  aggregate: { results: { visitors: { value: number; change?: number } } };
  timeseries: { results: { visitors: number }[] };
}

export default function Widget({ instanceId, settings }: WidgetProps) {
  const site = String(settings.site ?? "").trim();
  const { data, error, updatedAt, retry } = useOnline<Answer>("plausible", site ? { site } : null);
  const v = data?.aggregate?.results?.visitors;
  if (!v) return <OnlineState instanceId={instanceId} logo={<PlausibleLogo />} title="Plausible" error={error} retry={retry} missing={site ? null : "Add your site in settings"} />;
  return <StatCard logo={<PlausibleLogo />} value={v.value.toLocaleString("en-US")} delta={v.change ?? 0} sub="visitors · 7 days" spark={data.timeseries?.results?.map((r) => r.visitors)} updatedAt={updatedAt} error={error} />;
}
