import { useEffect, useRef, useState } from "react";
import { create } from "zustand";
import { useUi } from "../../store/ui";
import type { WidgetProps } from "../types";
import { chime } from "../pomodoro/model";
import { TimerView } from "./view";

interface T {
  endsAt: number | null;
  left: number;
}

/** Timers outlive re-renders, resizing and edit mode (not persisted). */
const useTimers = create<{ t: Record<string, T>; put: (id: string, t: T) => void }>()((set) => ({
  t: {},
  put: (id, t) => set((s) => ({ t: { ...s.t, [id]: t } })),
}));

export default function TimerWidget({ instanceId, settings }: WidgetProps) {
  const full = Math.max(1, Number(settings.minutes) || 1) * 60_000;
  const timer = useTimers((s) => s.t[instanceId]) ?? { endsAt: null, left: full };
  const put = useTimers((s) => s.put);
  const [now, setNow] = useState(Date.now);
  const running = timer.endsAt !== null;
  const ms = running ? Math.max(0, timer.endsAt! - now) : timer.left;

  useEffect(() => {
    if (!running) return;
    const t = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(t);
  }, [running]);

  useEffect(() => {
    if (running && ms <= 0) {
      chime();
      put(instanceId, { endsAt: null, left: full });
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [running, ms]);

  // New duration in settings while idle at full length: follow it.
  // Only on a real change: on mount this would wipe a paused timer's time left.
  const lastFull = useRef(full);
  useEffect(() => {
    if (lastFull.current === full) return;
    lastFull.current = full;
    if (!running) put(instanceId, { endsAt: null, left: full });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [full]);

  const play = () => {
    if (useUi.getState().editMode) return;
    const t = Date.now();
    setNow(t);
    put(instanceId, running ? { endsAt: null, left: Math.max(0, timer.endsAt! - t) } : { endsAt: t + timer.left, left: timer.left });
  };
  const reset = () => put(instanceId, { endsAt: null, left: full });

  return <TimerView ms={ms} progress={ms / full} running={running} onPlay={play} onReset={reset} />;
}
