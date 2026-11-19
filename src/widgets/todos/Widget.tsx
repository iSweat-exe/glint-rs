import { useMemo } from "react";
import { useLayout } from "../../store/layout";
import { useUi } from "../../store/ui";
import type { WidgetProps } from "../types";
import { TodosView } from "./view";

export const parseItems = (raw: unknown) =>
  String(raw ?? "")
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter(Boolean);

export default function TodosWidget({ instanceId, size, settings }: WidgetProps) {
  const set = useLayout((l) => l.setWidgetSettings);
  const items = useMemo(() => parseItems(settings.items), [settings.items]);
  const done = useMemo(() => new Set(Array.isArray(settings.done) ? (settings.done as string[]) : []), [settings.done]);
  const open = items.filter((i) => !done.has(i));

  const tick = (item: string) => set(instanceId, { done: [...done].filter((d) => items.includes(d)).concat(item) });
  const edit = () => useUi.getState().set({ popover: { kind: "settings", anchorId: instanceId }, tip: null });

  return <TodosView open={open} total={items.length} onTick={tick} onEdit={edit} showNext={size === "xlarge"} />;
}
