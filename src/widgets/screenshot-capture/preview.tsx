import type { WidgetProps } from "../types";
import { CaptureView } from "./Widget";

export default function Preview({ size }: WidgetProps) {
  return <CaptureView size={size} still />;
}
