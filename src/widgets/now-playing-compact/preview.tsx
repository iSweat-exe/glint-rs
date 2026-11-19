import { NowPlayingView } from "../../components/widget-kit/media/NowPlayingView";
import { SAMPLE_ART, SAMPLE_SESSION } from "../../components/widget-kit/media/sample";
import type { WidgetProps } from "../types";

export default function Preview({ size }: WidgetProps) {
  return (
    <NowPlayingView variant="compact" size={size} session={SAMPLE_SESSION} art={SAMPLE_ART} playing position={71_000} />
  );
}
