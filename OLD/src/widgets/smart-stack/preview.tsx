import type { WidgetProps } from "../types";
import { StackView } from "./Widget";

export default function Preview(props: WidgetProps) {
  return <StackView {...props} preview />;
}
