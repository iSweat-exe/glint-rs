/**
 * Smart home bridge to Rust (src-tauri/src/home). The page only names devices
 * by id and asks for on/off or a brightness; Rust holds the addresses and
 * tokens and talks to Home Assistant and the Hue bridge on the LAN.
 */
import { invoke } from "../../../lib/tauri";
import { fmt, strings } from "../../../i18n";
import { percent } from "../../../i18n/intl";
import { ui } from "../../dock/panels/homePanel.i18n";

export type HomeSource = "ha" | "hue";
export type DeviceKind = "light" | "plug" | "switch" | "sensor" | "binary";

export interface HomeDevice {
  /** "ha:light.kitchen" or "hue:<uuid>". */
  id: string;
  source: HomeSource;
  name: string;
  kind: DeviceKind;
  on: boolean | null;
  /** 0..100 while a dimmable light is on. */
  brightness: number | null;
  dimmable: boolean;
  controllable: boolean;
  value: string | null;
  unit: string | null;
  reachable: boolean;
}

export interface HomeSnapshot {
  devices: HomeDevice[];
  errors: { source: HomeSource; message: string }[];
}

export interface HomeStatus {
  ha: string | null;
  hue: { ip: string; bridgeId: string; name: string } | null;
}

export interface FoundBridge {
  ip: string;
  bridgeId: string | null;
  name: string;
}

export interface Change {
  on?: boolean;
  /** 0 turns the light off. */
  brightness?: number;
}

export const home = {
  status: () => invoke<HomeStatus>("home_status"),
  /** Every device of the connected services, or only `ids`. Fails with "unconfigured" when nothing is connected. */
  devices: (ids?: string[]) => invoke<HomeSnapshot>("home_devices", { ids: ids ?? null }),
  set: (id: string, change: Change) => invoke<void>("home_set", { id, change }),
  /** Without a token, keeps the saved one (same address only). */
  connectHa: (url: string, token?: string) => invoke<HomeStatus>("home_ha_connect", { url, token: token || null }),
  discoverHue: () => invoke<FoundBridge[]>("home_hue_discover"),
  /** One attempt; rejects with "press" until the bridge's button is pressed. */
  pairHue: (ip: string) => invoke<HomeStatus>("home_hue_pair", { ip }),
  forget: (service: HomeSource) => invoke<HomeStatus>("home_forget", { service }),
};

export const SOURCE_NAME: Record<HomeSource, string> = { ha: "Home Assistant", hue: "Hue" };

/** The widget's chosen devices (instance settings), in the order chosen. */
export function chosenIds(settings: Record<string, unknown>): string[] {
  const v = settings.devices;
  return Array.isArray(v) ? v.filter((x): x is string => typeof x === "string" && /^(ha|hue):/.test(x)) : [];
}

// ---- changes the user just made ---------------------------------------------

/**
 * A change wins over readings for this long: the next poll may still carry
 * the old state, and the dock and the panel must not flicker back.
 */
export const HOLD = 10_000;

type Held = Record<string, Change & { at: number }>;
let held: Held = {};
const listeners = new Set<() => void>();

export function holdChange(id: string, change: Change, now = Date.now()) {
  held = { ...held, [id]: { ...held[id], ...change, at: now } };
  listeners.forEach((l) => l());
}

export function dropChange(id: string) {
  if (!(id in held)) return;
  const { [id]: _, ...rest } = held;
  held = rest;
  listeners.forEach((l) => l());
}

export const subscribeHeld = (l: () => void) => (listeners.add(l), () => void listeners.delete(l));
export const getHeld = () => held;

/** The last reading with the user's recent changes on top. */
export function withHeld(devices: HomeDevice[], h: Held, now: number): HomeDevice[] {
  return devices.map((d) => {
    const c = h[d.id];
    if (!c || now - c.at > HOLD) return d;
    let on = c.on ?? d.on;
    let brightness = d.brightness;
    if (c.brightness !== undefined) {
      on = c.brightness > 0;
      brightness = c.brightness > 0 ? c.brightness : null;
    } else if (on === false) brightness = null;
    else if (on && d.on === false && d.dimmable) brightness = brightness ?? 100;
    return { ...d, on, brightness };
  });
}

/** Every device seen this session, so one whose service is down keeps its name. */
const lastSeen = new Map<string, HomeDevice>();

/**
 * Chosen devices in the chosen order. A device whose service failed shows
 * as offline under its last known name; one the service no longer lists
 * stays as a "missing" gap (so the user sees it went away).
 */
export function pick(snapshot: HomeSnapshot, ids: string[]): (HomeDevice | { id: string; missing: true })[] {
  const byId = new Map(snapshot.devices.map((d) => [d.id, d]));
  snapshot.devices.forEach((d) => lastSeen.set(d.id, d));
  const down = new Set(snapshot.errors.map((e) => e.source));
  return ids.map((id) => {
    const d = byId.get(id);
    if (d) return d;
    const source = id.split(":")[0] as HomeSource;
    const known = lastSeen.get(id);
    if (down.has(source)) return { ...(known ?? { ...SAMPLE[0]!, id, source, name: "Unavailable", kind: "light" as const }), on: null, brightness: null, reachable: false };
    return { id, missing: true as const };
  });
}

/** One line for a device's state ("On · 60%", "21.5 °C", "Open", "Offline"). */
export function stateText(d: HomeDevice): string {
  const t = strings(ui);
  if (!d.reachable) return t.offline;
  if (d.kind === "sensor") return d.value === null ? "—" : d.unit ? `${d.value} ${d.unit}` : d.value;
  if (d.kind === "binary") return d.value ?? "—";
  if (d.on === null) return t.unknown;
  if (!d.on) return t.off;
  return d.brightness !== null && d.dimmable ? percent(d.brightness / 100) : t.on;
}

/** Plain words for a Rust error, by service. */
export function homeError(source: HomeSource | null, message: string): string {
  const t = strings(ui);
  if (message === "unconfigured") return t.connectFirst;
  if (message === "press") return t.pressBridge;
  return message || fmt(t.cantReach, { name: source ? SOURCE_NAME[source] : t.yourDevices });
}

// ---- browser preview ---------------------------------------------------------

export const SAMPLE: HomeDevice[] = [
  { id: "hue:desk", source: "hue", name: "Desk", kind: "light", on: true, brightness: 64, dimmable: true, controllable: true, value: null, unit: null, reachable: true },
  { id: "ha:light.living_room", source: "ha", name: "Living room", kind: "light", on: false, brightness: null, dimmable: true, controllable: true, value: null, unit: null, reachable: true },
  { id: "ha:switch.coffee", source: "ha", name: "Coffee maker", kind: "plug", on: true, brightness: null, dimmable: false, controllable: true, value: null, unit: null, reachable: true },
  { id: "ha:sensor.temp", source: "ha", name: "Bedroom", kind: "sensor", on: null, brightness: null, dimmable: false, controllable: false, value: "20.5", unit: "°C", reachable: true },
  { id: "ha:binary_sensor.door", source: "ha", name: "Front door", kind: "binary", on: false, brightness: null, dimmable: false, controllable: false, value: "Closed", unit: null, reachable: true },
];
