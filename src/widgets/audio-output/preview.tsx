import type { WidgetProps } from "../types";
import { SpeakerView } from "./view";

export default function Preview({ size }: WidgetProps) {
  return <SpeakerView size={size} name="Speakers" value={62} muted={false} still />;
}
