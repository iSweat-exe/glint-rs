import { ClipboardIcon } from "../../components/widget-kit/clipboard/icons";
import { SAMPLE, tileStatus } from "../../components/widget-kit/clipboard/model";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

export default function Preview({ size }: WidgetProps) {
  return <IconTile size={size} icon={<ClipboardIcon size={19} />} label="Clipboard" status={tileStatus(SAMPLE)} still />;
}
