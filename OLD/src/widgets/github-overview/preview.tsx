import type { WidgetProps } from "../types";
import { OverviewView } from "./Widget";

export default function Preview(_: WidgetProps) {
  return <OverviewView unread={7} prs={3} stars={248} />;
}
