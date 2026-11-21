import { useContext, useEffect, useState } from "react";
import { WidgetRuntimeContext } from "../../data/useWidgetData";
import { isTauri, radios, type RadiosState } from "../../lib/tauri";
import { useUi } from "../../store/ui";
import type { WidgetProps } from "../types";
import { QuickTogglesView, type ToggleId } from "./view";
import { logged } from "../../lib/log";

/** Browser preview has no radios: keep a local, pretend state. */
const FAKE: RadiosState = { wifi: true, bluetooth: false, airplane: false };

export default function QuickTogglesWidget({ size }: WidgetProps) {
  const { active } = useContext(WidgetRuntimeContext);
  const [state, setState] = useState<RadiosState | null>(isTauri ? null : FAKE);
  const [busy, setBusy] = useState<ToggleId | null>(null);

  useEffect(() => {
    if (!active || !isTauri) return;
    let alive = true;
    const load = () => void radios.state().then((v) => alive && setState(v)).catch(logged("radios state"));
    load();
    const t = setInterval(load, 4000);
    return () => {
      alive = false;
      clearInterval(t);
    };
  }, [active]);

  const toggle = (id: ToggleId, on: boolean) => {
    if (useUi.getState().editMode) return;
    if (!isTauri) {
      setState((s) => {
        const cur = s ?? FAKE;
        if (id === "airplane") return { wifi: !on, bluetooth: on ? false : cur.bluetooth, airplane: on };
        return { ...cur, [id]: on, airplane: false };
      });
      return;
    }
    setBusy(id);
    radios
      .set(id, on)
      .then(setState)
      .catch(logged("quick toggle"))
      .finally(() => setBusy(null));
  };

  const settings = (uri: string) => {
    if (useUi.getState().editMode || !isTauri) return;
    void radios.openSettings(uri).catch(logged(`open ${uri}`));
  };

  return <QuickTogglesView size={size} state={state} busy={busy} onToggle={toggle} onSettings={settings} />;
}
