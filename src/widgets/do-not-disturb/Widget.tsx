import { Moon } from "../../components/widget-kit/tiles/icons";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";
import { useWidgetData } from "../../data/useWidgetData";
import { system } from "../../lib/tauri";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";

export default function Widget({ size }: WidgetProps) {
  const { data } = useWidgetData("controls");
  const active = !!data?.dnd;
  return (
    <IconTile
      size={size}
      icon={<Moon size={20} filled={active} />}
      label={messages().widgets.dnd}
      status={active ? messages().common.on : messages().common.off}
      active={active}
      activeColor="var(--sys-indigo)"
      onClick={() => void system.act("dnd-toggle")}
    />
  );
}
