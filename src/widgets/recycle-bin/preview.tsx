import { Trash } from "../../components/widget-kit/tiles/icons";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

export default function Preview({ size }: WidgetProps) {
  return <IconTile size={size} icon={<Trash size={20} />} label="Recycle Bin" status="12 items · 48 MB" still />;
}
