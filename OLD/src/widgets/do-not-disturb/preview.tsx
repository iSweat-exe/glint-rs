import { Moon } from "../../components/widget-kit/tiles/icons";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";

export default function Preview({ size }: WidgetProps) {
  const active = false;
  return <IconTile size={size} icon={<Moon size={20} filled={active} />} label={messages().widgets.dnd} status={active ? messages().common.on : messages().common.off} still />;
}
