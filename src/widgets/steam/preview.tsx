import type { WidgetProps } from "../types";
import { SAMPLE } from "./model";
import { SteamView } from "./view";

export default function Preview({ size }: WidgetProps) {
  return <SteamView size={size} data={SAMPLE} still />;
}
