import { useState } from "react";
import { useWidgetData } from "../../data/useWidgetData";
import { system } from "../../lib/tauri";
import type { WidgetProps } from "../types";
import { SpeakerView } from "./view";
import { messages } from "../../i18n";

export default function Widget({ size }: WidgetProps) {
  const { data } = useWidgetData("controls");
  const out = data?.output ?? null;
  const [local, setLocal] = useState<{ v: number; at: number } | null>(null);
  const live = out ? (out.muted ? 0 : out.percent) : null;
  // What the user just set wins until the next reading catches up.
  const shown = local && Date.now() - local.at < 1500 ? local.v : live;
  return (
    <SpeakerView
      size={size}
      name={out?.name ?? messages().widgets.noOutput}
      value={shown}
      muted={!!out?.muted && !(local && Date.now() - local.at < 1500 && local.v > 0)}
      onChange={(v) => {
        setLocal({ v, at: Date.now() });
        void system.act("volume", v);
      }}
    />
  );
}
