import { Monitor } from "../../components/widget-kit/tiles/icons";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";

import { system } from "../../lib/tauri";
import type { WidgetProps } from "../types";

export default function Widget({ size }: WidgetProps) {
  
  const active = false;
  return (
    <IconTile
      size={size}
      icon={<Monitor size={20} />}
      label="Show Desktop"
      status={"Hide all windows"}
      active={active}
      activeColor="var(--c-accent)"
      onClick={() => void system.act("show-desktop")}
    />
  );
}
