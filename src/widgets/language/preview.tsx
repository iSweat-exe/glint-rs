import type { WidgetProps } from "../types";
import { LanguageView } from "./Widget";

export default function Preview({ size }: WidgetProps) {
  return <LanguageView size={size} code="ENG" name="English (United States)" still />;
}
