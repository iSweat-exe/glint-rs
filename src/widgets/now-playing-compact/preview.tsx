import { NowPlayingView } from "../../components/widget-kit/media/NowPlayingView";
import { SAMPLE_SESSION_PLAIN } from "../../components/widget-kit/media/sample";
import type { WidgetProps } from "../types";

export default function Preview({ size }: WidgetProps) {
  return (
    <NowPlayingView variant="compact" size={size} session={SAMPLE_SESSION_PLAIN} art={null} playing={false} position={64_000} />
  );
}
