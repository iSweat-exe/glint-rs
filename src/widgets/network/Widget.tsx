import { useEffect, useState } from "react";
import { useWidgetData } from "../../data/useWidgetData";
import type { WidgetProps } from "../types";
import { NetworkView } from "./view";

const POINTS = 40;

export default function NetworkWidget(_: WidgetProps) {
  const { data, updatedAt } = useWidgetData("system");
  const net = data?.net ?? null;
  const [history, setHistory] = useState<{ down: number; up: number }[]>([]);

  useEffect(() => {
    if (!net) return;
    setHistory((h) => [...h, net].slice(-POINTS));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [updatedAt]);

  return <NetworkView down={net ? net.down : null} up={net ? net.up : null} history={history} />;
}
