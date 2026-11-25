import type { WidgetProps } from "../types";
import { QuickTogglesView } from "./view";

export default function QuickTogglesPreview({ size }: WidgetProps) {
  return (
    <QuickTogglesView size={size} state={{ wifi: true, bluetooth: false, airplane: false }} busy={null} onToggle={() => {}} onSettings={() => {}} still />
  );
}
