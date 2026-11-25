import { useUi } from "../../store/ui";
import type { WidgetProps } from "../types";
import { NotesView } from "./view";

export default function NotesWidget({ instanceId, settings }: WidgetProps) {
  const edit = () => useUi.getState().set({ popover: { kind: "settings", anchorId: instanceId }, tip: null });
  return <NotesView text={String(settings.note ?? "")} onEdit={edit} />;
}
