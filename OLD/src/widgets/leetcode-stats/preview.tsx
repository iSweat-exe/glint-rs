import type { WidgetProps } from "../types";
import { LeetView } from "./Widget";

const SAMPLE = [3, 2, 0, 3, 0, 3, 0, 0, 2, 3, 0, 3, 2, 3, 2, 3, 2, 2, 3, 3, 2, 4, 3, 4, 2, 2, 3, 3, 2, 4, 2, 2, 3, 3, 2, 3, 3, 4, 2, 0, 2, 3];

export default function Preview({ size }: WidgetProps) {
  const n = size === "xlarge" ? 72 : 42;
  return <LeetView size={size} solved={412} streak={14} levels={Array.from({ length: n }, (_, i) => SAMPLE[i % SAMPLE.length]!)} />;
}
