import { useEffect, useRef, useState } from "react";
import { useUi } from "../../store/ui";
import type { WidgetProps } from "../types";
import { chime, fresh, minutes, next, remaining, useFocusLog, usePomodoro, type Durations } from "./model";
import { PomodoroView } from "./view";

export default function PomodoroWidget({ instanceId, size, settings }: WidgetProps) {
  const d: Durations = {
    focus: Number(settings.focus) || 25,
    short: Number(settings.short) || 5,
    long: Number(settings.long) || 15,
    rounds: Number(settings.rounds) || 4,
  };
  const timer = usePomodoro((p) => p.timers[instanceId]) ?? fresh(d);
  const put = usePomodoro((p) => p.put);
  const [now, setNow] = useState(Date.now);
  const running = timer.endsAt !== null;

  // Keeps ticking while the dock is hidden: the timer is real time, not render time.
  useEffect(() => {
    if (!running) return;
    const t = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(t);
  }, [running]);

  const ms = remaining(timer, now);

  useEffect(() => {
    if (running && ms <= 0) {
      chime();
      if (timer.phase === "focus") {
        const end = timer.endsAt ?? Date.now();
        useFocusLog.getState().add({ start: end - minutes(d, "focus"), end });
      }
      put(instanceId, next(timer, d));
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [running, ms]);

  // Durations changed in settings: a paused phase that hadn't started (full
  // length) takes the new length, longer or shorter; time left never exceeds it.
  const fullLength = minutes(d, timer.phase);
  const lastFull = useRef({ phase: timer.phase, ms: fullLength });
  useEffect(() => {
    const prev = lastFull.current;
    lastFull.current = { phase: timer.phase, ms: fullLength };
    if (running || prev.phase !== timer.phase || prev.ms === fullLength) return;
    if (timer.left === prev.ms || timer.left > fullLength) put(instanceId, { ...timer, left: fullLength });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [fullLength, timer.phase]);

  const guard = () => useUi.getState().editMode;
  const play = () => {
    if (guard()) return;
    const t = Date.now();
    setNow(t);
    put(instanceId, running ? { ...timer, endsAt: null, left: remaining(timer, t) } : { ...timer, endsAt: t + timer.left });
  };
  const skip = () => {
    if (!guard()) put(instanceId, next(timer, d));
  };

  return <PomodoroView size={size} phase={timer.phase} round={timer.round} rounds={d.rounds} ms={ms} progress={ms / fullLength} running={running} onPlay={play} onSkip={skip} />;
}
