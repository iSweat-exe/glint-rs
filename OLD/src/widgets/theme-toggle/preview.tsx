import type { WidgetProps } from "../types";
import { ThemeToggleView } from "./Widget";

export default function Preview({ size }: WidgetProps) {
  return <ThemeToggleView size={size} light still />;
}
