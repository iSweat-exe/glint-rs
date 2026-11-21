import { useContext, useEffect, useState } from "react";
import { WidgetRuntimeContext } from "../../data/useWidgetData";
import { isTauri, tray, type TrayItem } from "../../lib/tauri";
import { useLayout } from "../../store/layout";
import { useUi } from "../../store/ui";
import type { WidgetProps } from "../types";
import { TrayView } from "./view";
import { logged } from "../../lib/log";

/** Chevron tile (small) or a few icons + chevron (medium); opens the tray grid. */
export default function TrayWidget({ instanceId, size }: WidgetProps) {
  const { active } = useContext(WidgetRuntimeContext);
  const open = useUi((u) => u.popover?.anchorId === instanceId);
  const top = useLayout((l) => l.settings.position === "top");
  const [items, setItems] = useState<TrayItem[]>([]);

  useEffect(() => {
    if (size === "small" || !active || !isTauri) return;
    let alive = true;
    const load = () => void tray.items().then((v) => alive && setItems(v)).catch(logged("tray items"));
    load();
    const t = setInterval(load, 5000);
    return () => {
      alive = false;
      clearInterval(t);
    };
  }, [size, active]);

  const toggle = () => {
    const ui = useUi.getState();
    if (ui.editMode || ui.dragging) return;
    ui.set({ popover: open ? null : { kind: "tray", anchorId: instanceId }, tip: null });
  };

  return <TrayView size={size} items={items} open={open} top={top} onToggle={toggle} />;
}
