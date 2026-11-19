import { NowPlayingView } from "../../components/widget-kit/media/NowPlayingView";
import { useNowPlaying } from "../../components/widget-kit/media/useNowPlaying";
import { useUi } from "../../store/ui";
import type { WidgetProps } from "../types";

export default function Widget({ size }: WidgetProps) {
  const { session, art, playing, position, control } = useNowPlaying();
  const editMode = useUi((u) => u.editMode);
  return (
    <NowPlayingView
      variant="compact"
      size={size}
      session={session}
      art={art}
      playing={playing}
      position={position}
      onControl={editMode ? undefined : control}
    />
  );
}
