import type { WidgetProps } from "../types";
import { PomodoroView } from "./view";

export default function PomodoroPreview({ size }: WidgetProps) {
  return <PomodoroView size={size} phase="focus" round={1} rounds={4} ms={25 * 60_000} progress={1} running={false} onPlay={() => {}} onSkip={() => {}} still />;
}
