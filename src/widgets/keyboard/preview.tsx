import { Keyboard } from "../../components/widget-kit/tiles/icons";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

export default function Preview({ size }: WidgetProps) {
  return <IconTile size={size} icon={<Keyboard size={20} />} label="Keyboard" status={"On-screen keyboard"} still />;
}
