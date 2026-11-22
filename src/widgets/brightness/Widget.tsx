import { useState } from "react";
import { Sun } from "../../components/widget-kit/tiles/icons";
import { SliderCard } from "../../components/widget-kit/tiles/Tiles";
import { useWidgetData } from "../../data/useWidgetData";
import { system } from "../../lib/tauri";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";

export default function Widget(_: WidgetProps) {
  const { data } = useWidgetData("controls");
  // While dragging, show the finger's value rather than the next reading.
  const [local, setLocal] = useState<{ v: number; at: number } | null>(null);
  const shown = local && Date.now() - local.at < 2500 ? local.v : (data?.brightness ?? null);
  return (
    <SliderCard
      icon={<Sun size={15} filled={false} />}
      title={messages().widgets.brightness}
      value={shown}
      color="#f2f2f7"
      onChange={(v) => {
        setLocal({ v, at: Date.now() });
        void system.act("brightness", v);
      }}
    />
  );
}
