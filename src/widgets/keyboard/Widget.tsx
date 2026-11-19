import { Keyboard } from "../../components/widget-kit/tiles/icons";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";

import { system } from "../../lib/tauri";
import type { WidgetProps } from "../types";

export default function Widget({ size }: WidgetProps) {
  
  const active = false;
  return (
    <IconTile
      size={size}
      icon={<Keyboard size={20} />}
      label="Keyboard"
      status={"On-screen keyboard"}
      active={active}
      activeColor="var(--c-accent)"
      onClick={() => void system.act("keyboard")}
    />
  );
}
