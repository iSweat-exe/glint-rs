import { useWidgetData } from "../../data/useWidgetData";
import type { WidgetProps } from "../types";
import { targetOf, usePing } from "./pinger";
import { PingView } from "./view";
import { fmt, useStrings } from "../../i18n";
import { ui } from "./i18n";

export default function PingWidget({ size, settings }: WidgetProps) {
  const target = targetOf(settings.target, settings.host);
  const ping = usePing(target);
  // The throughput is already measured for the Network widget; only read it where it is shown.
  const { data } = useWidgetData("system", { enabled: size === "xlarge" });
  const t = useStrings(ui);
  const label = settings.target === "gateway" ? (ping.address ? fmt(t.routerAt, { address: ping.address }) : t.router) : (target ?? "");

  return (
    <PingView
      samples={ping.samples}
      target={label}
      error={target ? ping.error : t.setHost}
      size={size}
      net={data?.net ?? null}
    />
  );
}
