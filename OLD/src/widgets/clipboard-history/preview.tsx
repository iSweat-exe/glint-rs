import { ClipboardIcon } from "../../components/widget-kit/clipboard/icons";
import { SAMPLE, tileStatus } from "../../components/widget-kit/clipboard/model";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";
import { useStrings } from "../../i18n";
import { ui } from "./i18n";

export default function Preview({ size }: WidgetProps) {
  const t = useStrings(ui);
  return <IconTile size={size} icon={<ClipboardIcon size={19} />} label={t.label} status={tileStatus(SAMPLE)} still />;
}
