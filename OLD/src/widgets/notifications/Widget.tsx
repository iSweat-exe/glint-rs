import { Bell } from "../../components/widget-kit/tiles/icons";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";

import { system } from "../../lib/tauri";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";

export default function Widget({ size }: WidgetProps) {
  
  const active = false;
  return (
    <IconTile
      size={size}
      icon={<Bell size={20} />}
      label={messages().widgets.notifications}
      status={messages().widgets.notificationCenter}
      active={active}
      activeColor="var(--c-accent)"
      onClick={() => void system.act("notifications")}
    />
  );
}
