import type { WidgetProps } from "../types";
import { WallpaperView } from "./Widget";

export default function Preview({ size }: WidgetProps) {
  return <WallpaperView size={size} src={null} still />;
}
