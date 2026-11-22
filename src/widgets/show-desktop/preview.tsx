import { Monitor } from "../../components/widget-kit/tiles/icons";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";

export default function Preview({ size }: WidgetProps) {
  return <IconTile size={size} icon={<Monitor size={20} />} label={messages().widgets.showDesktop} status={messages().widgets.hideWindows} still />;
}
