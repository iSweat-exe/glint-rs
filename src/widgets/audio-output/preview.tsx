import type { WidgetProps } from "../types";
import { SpeakerView } from "./view";
import { messages } from "../../i18n";

export default function Preview({ size }: WidgetProps) {
  return <SpeakerView size={size} name={messages().audio.speakers} value={62} muted={false} still />;
}
