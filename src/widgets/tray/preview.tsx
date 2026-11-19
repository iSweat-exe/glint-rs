import type { WidgetProps } from "../types";
import { TrayView } from "./view";

export default function TrayPreview({ size }: WidgetProps) {
  return <TrayView size={size} items={[]} open={false} top={false} onToggle={() => {}} still />;
}
