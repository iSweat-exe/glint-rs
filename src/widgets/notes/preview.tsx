import type { WidgetProps } from "../types";
import { NotesView } from "./view";

export default function NotesPreview(_: WidgetProps) {
  return <NotesView text={"Meeting notes\nDiscuss launch timeline and assign owners for each workstream."} still />;
}
