import type { WidgetProps } from "../types";
import { NotesView } from "./view";
import { messages } from "../../i18n";

export default function NotesPreview(_: WidgetProps) {
  return <NotesView text={messages().samples.note} still />;
}
