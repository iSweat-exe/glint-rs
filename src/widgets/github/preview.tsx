import type { WidgetProps } from "../types";
import { GitHubView } from "./Widget";

export default function Preview({ size }: WidgetProps) {
  return <GitHubView size={size} unread={7} user="yourname" />;
}
