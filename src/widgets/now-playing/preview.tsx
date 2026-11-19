import { NowPlayingView } from "../../components/widget-kit/media/NowPlayingView";
import { SAMPLE_ART_SUNSET, SAMPLE_SESSION } from "../../components/widget-kit/media/sample";
import type { WidgetProps } from "../types";

export default function Preview({ size }: WidgetProps) {
  return (
    <NowPlayingView variant="full" size={size} session={SAMPLE_SESSION} art={SAMPLE_ART_SUNSET} playing position={71_000} />
  );
}
