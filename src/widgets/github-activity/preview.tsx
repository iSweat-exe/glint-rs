import type { WidgetProps } from "../types";
import { GithubView } from "./view";

const LEVELS = [1, 3, 3, 0, 2, 0, 1, 3, 0, 3, 2, 3, 0, 0, 3, 2, 4, 3, 3, 3, 3, 2, 3, 2, 0, 3, 4, 0, 0, 2, 2, 0, 2, 0, 3, 0, 0, 0, 2, 0, 2, 2];

export default function GithubPreview({ size }: WidgetProps) {
  const columns = size === "xlarge" ? 24 : 14;
  const levels = Array.from({ length: columns * 3 }, (_, i) => LEVELS[i % LEVELS.length]!);
  return <GithubView activity={{ today: 6, week: 37, streak: 23, levels }} columns={columns} />;
}
