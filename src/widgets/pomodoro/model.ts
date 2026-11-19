import { create } from "zustand";

export type Phase = "focus" | "short" | "long";

export interface Timer {
  phase: Phase;
  /** 1-based focus round. */
  round: number;
  /** Epoch ms when the running phase ends; null while paused. */
  endsAt: number | null;
  /** Remaining ms while paused. */
  left: number;
}

export interface Durations {
  focus: number;
  short: number;
  long: number;
  rounds: number;
}

export const minutes = (d: Durations, p: Phase) => Math.max(1, p === "focus" ? d.focus : p === "short" ? d.short : d.long) * 60_000;

export function fresh(d: Durations): Timer {
  return { phase: "focus", round: 1, endsAt: null, left: minutes(d, "focus") };
}

/** The phase after this one (paused, full length). Pure, unit-tested. */
export function next(t: Timer, d: Durations): Timer {
  if (t.phase === "focus") {
    const phase: Phase = t.round >= d.rounds ? "long" : "short";
    return { phase, round: t.round, endsAt: null, left: minutes(d, phase) };
  }
  const round = t.phase === "long" ? 1 : t.round + 1;
  return { phase: "focus", round, endsAt: null, left: minutes(d, "focus") };
}

export const remaining = (t: Timer, now: number) => (t.endsAt === null ? t.left : Math.max(0, t.endsAt - now));

/** Timers live outside React so they survive resizing and edit mode (not persisted). */
export const usePomodoro = create<{ timers: Record<string, Timer>; put: (id: string, t: Timer) => void }>()((set) => ({
  timers: {},
  put: (id, t) => set((s) => ({ timers: { ...s.timers, [id]: t } })),
}));

/** A finished focus round (Unix ms), for the Day Timeline. */
export interface FocusRound {
  start: number;
  end: number;
}

const LOG_KEY = "open-dock:focus-rounds";
const readLog = (): FocusRound[] => {
  try {
    const v = JSON.parse(localStorage.getItem(LOG_KEY) ?? "[]");
    return Array.isArray(v) ? v.filter((r) => typeof r?.start === "number" && typeof r?.end === "number") : [];
  } catch {
    return [];
  }
};

/** Focus rounds of the last two days, kept on this PC (browser storage). */
export const useFocusLog = create<{ rounds: FocusRound[]; add: (r: FocusRound) => void }>()((set, get) => ({
  rounds: readLog(),
  add(r) {
    const rounds = [...get().rounds.filter((x) => x.end > Date.now() - 2 * 86_400_000), r];
    set({ rounds });
    try {
      localStorage.setItem(LOG_KEY, JSON.stringify(rounds));
    } catch {
      // Storage blocked: the log lives for this session only.
    }
  },
}));

/** Two soft notes, so the end of a phase is noticed without being jarring. */
export function chime() {
  try {
    const ctx = new AudioContext();
    [880, 1318.5].forEach((f, i) => {
      const o = ctx.createOscillator();
      const g = ctx.createGain();
      o.type = "sine";
      o.frequency.value = f;
      const t0 = ctx.currentTime + i * 0.18;
      g.gain.setValueAtTime(0, t0);
      g.gain.linearRampToValueAtTime(0.18, t0 + 0.02);
      g.gain.exponentialRampToValueAtTime(0.001, t0 + 0.9);
      o.connect(g).connect(ctx.destination);
      o.start(t0);
      o.stop(t0 + 1);
    });
    setTimeout(() => void ctx.close(), 1600);
  } catch {
    // No audio device: the visual change is enough.
  }
}
