import { useLayout } from "../store/layout";
import { DEFAULT_SOUNDS, type SoundSettings } from "../store/layoutModel";
import { useUi } from "../store/ui";

/**
 * Interface sounds, synthesised with Web Audio (no files to ship): short,
 * soft blips in the spirit of macOS UI feedback. Off by default.
 */
export type SoundId = "open" | "close" | "tick" | "add" | "remove" | "edit";

let ctx: AudioContext | null = null;

function audio(): AudioContext | null {
  if (typeof AudioContext === "undefined") return null;
  ctx ??= new AudioContext();
  if (ctx.state === "suspended") void ctx.resume();
  return ctx;
}

export function soundSettings(): SoundSettings {
  return { ...DEFAULT_SOUNDS, ...useLayout.getState().settings.sounds };
}

/** One enveloped oscillator note. */
function note(a: AudioContext, out: AudioNode, at: number, freq: number, to: number, dur: number, type: OscillatorType, peak: number) {
  const osc = a.createOscillator();
  const gain = a.createGain();
  osc.type = type;
  osc.frequency.setValueAtTime(freq, at);
  osc.frequency.exponentialRampToValueAtTime(to, at + dur);
  gain.gain.setValueAtTime(0.0001, at);
  gain.gain.exponentialRampToValueAtTime(peak, at + 0.006);
  gain.gain.exponentialRampToValueAtTime(0.0001, at + dur);
  osc.connect(gain).connect(out);
  osc.start(at);
  osc.stop(at + dur + 0.02);
}

/** Plays a sound now, at `volume` (defaults to the user's setting). Ignores `enabled`. */
export function playSound(id: SoundId, volume = soundSettings().volume) {
  const a = audio();
  if (!a || volume <= 0) return;
  const master = a.createGain();
  master.gain.value = Math.min(1, volume) * 0.5;
  master.connect(a.destination);
  const t = a.currentTime + 0.005;
  switch (id) {
    case "open":
      note(a, master, t, 620, 880, 0.09, "sine", 0.5);
      break;
    case "close":
      note(a, master, t, 820, 520, 0.08, "sine", 0.4);
      break;
    case "tick":
      note(a, master, t, 1500, 1300, 0.025, "triangle", 0.35);
      break;
    case "add":
      note(a, master, t, 660, 660, 0.09, "sine", 0.45);
      note(a, master, t + 0.07, 990, 990, 0.14, "sine", 0.4);
      break;
    case "remove":
      note(a, master, t, 300, 140, 0.12, "sine", 0.6);
      break;
    case "edit":
      note(a, master, t, 520, 520, 0.06, "triangle", 0.3);
      note(a, master, t + 0.05, 780, 780, 0.09, "triangle", 0.3);
      break;
  }
}

function play(id: SoundId, group: keyof Pick<SoundSettings, "panels" | "editMode" | "items">) {
  const s = soundSettings();
  if (s.enabled && s[group]) playSound(id, s.volume);
}

/** Listens to the stores and plays the matching sound. Returns the unsubscribe. */
export function startSounds(): () => void {
  const offUi = useUi.subscribe((u, p) => {
    const open = (x: typeof u) => !!x.popover || !!x.menu || x.settingsOpen || x.galleryOpen;
    if (open(u) && (!open(p) || u.popover?.anchorId !== p.popover?.anchorId)) play("open", "panels");
    else if (!open(u) && open(p)) play("close", "panels");
    if (u.editMode !== p.editMode) play("edit", "editMode");
  });
  const offLayout = useLayout.subscribe((l, p) => {
    // Hydration and first-run seeding are not user actions.
    if (!p.hydrated || !l.hydrated || l.seeded !== p.seeded) return;
    if (l.items.length > p.items.length) play("add", "items");
    else if (l.items.length < p.items.length) play("remove", "items");
  });
  return () => {
    offUi();
    offLayout();
  };
}
