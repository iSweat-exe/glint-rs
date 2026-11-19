import { useState } from "react";
import { Speaker } from "../../components/widget-kit/tiles/icons";
import { SliderCard } from "../../components/widget-kit/tiles/Tiles";
import { useWidgetData } from "../../data/useWidgetData";
import { system } from "../../lib/tauri";
import type { WidgetProps } from "../types";

export default function Widget(_: WidgetProps) {
  const { data } = useWidgetData("controls");
  const out = data?.output ?? null;
  const [local, setLocal] = useState<{ v: number; at: number } | null>(null);
  const live = out ? (out.muted ? 0 : out.percent) : null;
  const shown = local && Date.now() - local.at < 1500 ? local.v : live;
  return (
    <SliderCard
      icon={<Speaker size={13} muted={out?.muted} />}
      iconRound
      title={out?.name ?? "No output"}
      value={shown}
      color="var(--sys-blue)"
      onChange={(v) => {
        setLocal({ v, at: Date.now() });
        void system.act("volume", v);
      }}
    />
  );
}
