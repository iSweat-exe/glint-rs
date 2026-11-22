import { Trash } from "../../components/widget-kit/tiles/icons";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";
import { useWidgetData } from "../../data/useWidgetData";
import { system } from "../../lib/tauri";
import type { WidgetProps } from "../types";
import { fmt, messages } from "../../i18n";
import { number } from "../../i18n/intl";

export function binLine(bin: { items: number; bytes: number } | null | undefined): string {
  const t = messages().widgets;
  if (!bin) return t.recycleBin;
  if (!bin.items) return t.binEmpty;
  const size = bin.bytes >= 1e9 ? `${number(bin.bytes / 1e9, { minimumFractionDigits: 1, maximumFractionDigits: 1 })} GB` : `${number(Math.max(1, Math.round(bin.bytes / 1e6)))} MB`;
  return fmt(t.binItems, { n: bin.items, size });
}

export default function Widget({ size }: WidgetProps) {
  const { data } = useWidgetData("controls");
  const full = !!data?.bin?.items;
  return (
    <IconTile
      size={size}
      icon={<Trash size={20} />}
      label={full ? fmt(messages().widgets.emptyBin, { line: binLine(data?.bin) }) : messages().widgets.recycleBin}
      status={binLine(data?.bin)}
      // Windows asks before emptying; nothing to do when it is already empty.
      onClick={full ? () => void system.act("empty-bin") : undefined}
    />
  );
}
