import type { WidgetProps } from "../types";
import { TodosView } from "./view";
import { messages } from "../../i18n";

export default function TodosPreview({ size }: WidgetProps) {
  return <TodosView open={[messages().samples.todo1, messages().samples.todo2].slice(0, size === "xlarge" ? 2 : 1)} total={4} showNext={size === "xlarge"} still />;
}
