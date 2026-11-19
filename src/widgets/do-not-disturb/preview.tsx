import { Moon } from "../../components/widget-kit/tiles/icons";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";
import type { WidgetProps } from "../types";

export default function Preview({ size }: WidgetProps) {
  const active = false;
  return <IconTile size={size} icon={<Moon size={20} filled={active} />} label="Do Not Disturb" status={active ? "On" : "Off"} still />;
}
