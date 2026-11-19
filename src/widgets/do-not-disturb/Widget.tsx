import { Moon } from "../../components/widget-kit/tiles/icons";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";
import { useWidgetData } from "../../data/useWidgetData";
import { system } from "../../lib/tauri";
import type { WidgetProps } from "../types";

export default function Widget({ size }: WidgetProps) {
  const { data } = useWidgetData("controls");
  const active = !!data?.dnd;
  return (
    <IconTile
      size={size}
      icon={<Moon size={20} filled={active} />}
      label="Do Not Disturb"
      status={active ? "On" : "Off"}
      active={active}
      activeColor="var(--sys-indigo)"
      onClick={() => void system.act("dnd-toggle")}
    />
  );
}
