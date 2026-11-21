import { useWidgetData } from "../../data/useWidgetData";
import type { WidgetProps } from "../types";
import { targetOf, usePing } from "./pinger";
import { PingView } from "./view";

export default function PingWidget({ size, settings }: WidgetProps) {
  const target = targetOf(settings.target, settings.host);
  const ping = usePing(target);
  // The throughput is already measured for the Network widget; only read it where it is shown.
  const { data } = useWidgetData("system", { enabled: size === "xlarge" });
  const label = settings.target === "gateway" ? (ping.address ? `Router ${ping.address}` : "Router") : (target ?? "");

  return (
    <PingView
      samples={ping.samples}
      target={label}
      error={target ? ping.error : "Set a host in settings"}
      size={size}
      net={data?.net ?? null}
    />
  );
}
