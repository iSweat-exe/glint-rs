import { useEffect, useState } from "react";
import { create } from "zustand";
import type { WidgetProps } from "../types";
import { StopwatchView } from "./view";

interface W {
  startedAt: number | null;
  /** Elapsed ms before `startedAt`. */
  base: number;
  laps: number[];
}

const FRESH: W = { startedAt: null, base: 0, laps: [] };

/** Outlives re-renders, resizing and edit mode (not persisted). */
const useWatches = create<{ w: Record<string, W>; put: (id: string, w: W) => void }>()((set) => ({
  w: {},
  put: (id, w) => set((s) => ({ w: { ...s.w, [id]: w } })),
}));

export default function StopwatchWidget({ instanceId, size }: WidgetProps) {
  const w = useWatches((s) => s.w[instanceId]) ?? FRESH;
  const put = useWatches((s) => s.put);
  const [now, setNow] = useState(Date.now);
  const running = w.startedAt !== null;
  const ms = w.base + (running ? now - w.startedAt! : 0);

  useEffect(() => {
    if (!running) return;
    const t = setInterval(() => setNow(Date.now()), 200);
    return () => clearInterval(t);
  }, [running]);

  const play = () => {
    const t = Date.now();
    setNow(t);
    put(instanceId, running ? { ...w, startedAt: null, base: w.base + t - w.startedAt! } : { ...w, startedAt: t });
  };
  const lap = () => put(instanceId, { ...w, laps: [...w.laps, w.base + Date.now() - (w.startedAt ?? Date.now())] });
  const reset = () => put(instanceId, FRESH);

  return <StopwatchView size={size} ms={ms} running={running} laps={w.laps} onPlay={play} onLap={lap} onReset={reset} />;
}
