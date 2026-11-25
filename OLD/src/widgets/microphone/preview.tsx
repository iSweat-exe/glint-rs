import type { WidgetProps } from "../types";
import { MicrophoneView } from "./Widget";

export default function Preview({ size }: WidgetProps) {
  return <MicrophoneView size={size} micMuted={false} soundMuted={false} still />;
}
