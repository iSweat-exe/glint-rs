import type { WidgetProps } from "../types";
import { LanguageView } from "./Widget";
import { messages } from "../../i18n";

export default function Preview({ size }: WidgetProps) {
  return <LanguageView size={size} code="ENG" name={messages().samples.language} still />;
}
