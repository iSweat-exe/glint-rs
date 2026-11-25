import { Trash } from "../../components/widget-kit/tiles/icons";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";
import { binLine } from "./Widget";

export default function Preview({ size }: WidgetProps) {
  return <IconTile size={size} icon={<Trash size={20} />} label={messages().widgets.recycleBin} status={binLine({ items: 12, bytes: 48e6 })} still />;
}
