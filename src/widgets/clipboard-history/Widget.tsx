import { ClipboardIcon } from "../../components/widget-kit/clipboard/icons";
import { SAMPLE, tileStatus } from "../../components/widget-kit/clipboard/model";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";
import { useWidgetData } from "../../data/useWidgetData";
import { isTauri } from "../../lib/tauri";
import type { WidgetProps } from "../types";
import { useStrings } from "../../i18n";
import { ui } from "./i18n";

/** The latest copied item; a click opens the history panel (manifest `panel`). */
export default function Widget({ size }: WidgetProps) {
  const live = useWidgetData("clipboard", { enabled: isTauri });
  const t = useStrings(ui);
  // The browser build has no clipboard history: show the sample, like the panel.
  const data = isTauri ? live.data : SAMPLE;
  return <IconTile size={size} icon={<ClipboardIcon size={19} />} label={t.label} status={tileStatus(data)} />;
}
