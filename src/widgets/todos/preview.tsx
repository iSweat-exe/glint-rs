import type { WidgetProps } from "../types";
import { TodosView } from "./view";

export default function TodosPreview({ size }: WidgetProps) {
  return <TodosView open={["Ship the 0.1.11 update", "Reply to the design review"].slice(0, size === "xlarge" ? 2 : 1)} total={4} showNext={size === "xlarge"} still />;
}
