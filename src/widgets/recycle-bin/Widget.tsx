import { Trash } from "../../components/widget-kit/tiles/icons";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";
import { useWidgetData } from "../../data/useWidgetData";
import { system } from "../../lib/tauri";
import type { WidgetProps } from "../types";

export function binLine(bin: { items: number; bytes: number } | null | undefined): string {
  if (!bin) return "Recycle Bin";
  if (!bin.items) return "Empty";
  const size = bin.bytes >= 1e9 ? `${(bin.bytes / 1e9).toFixed(1)} GB` : `${Math.max(1, Math.round(bin.bytes / 1e6))} MB`;
  return `${bin.items} ${bin.items === 1 ? "item" : "items"} · ${size}`;
}

export default function Widget({ size }: WidgetProps) {
  const { data } = useWidgetData("controls");
  const full = !!data?.bin?.items;
  return (
    <IconTile
      size={size}
      icon={<Trash size={20} />}
      label={full ? `Empty Recycle Bin (${binLine(data?.bin)})` : "Recycle Bin"}
      status={binLine(data?.bin)}
      // Windows asks before emptying; nothing to do when it is already empty.
      onClick={full ? () => void system.act("empty-bin") : undefined}
    />
  );
}
