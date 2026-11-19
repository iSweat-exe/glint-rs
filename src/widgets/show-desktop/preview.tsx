import { Monitor } from "../../components/widget-kit/tiles/icons";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

export default function Preview({ size }: WidgetProps) {
  return <IconTile size={size} icon={<Monitor size={20} />} label="Show Desktop" status={"Hide all windows"} still />;
}
