import type { BluetoothDevice, BluetoothState } from "../../lib/tauri";

/** Same threshold as the Battery widgets. */
export const LOW = 20;

export type Empty = "loading" | "no-adapter" | "off" | "no-paired" | "none-connected";

/** Why there is nothing to show, or null when some device is connected. */
export function emptyReason(state: BluetoothState | null): Empty | null {
  if (!state) return "loading";
  if (state.radio === false) return "off";
  if (state.radio === null && !state.devices.length) return "no-adapter";
  if (!state.devices.length) return "no-paired";
  return state.devices.some((d) => d.connected) ? null : "none-connected";
}

export const EMPTY_LINE: Record<Empty, string> = {
  loading: "Reading…",
  "no-adapter": "No adapter",
  off: "Turned off",
  "no-paired": "No devices paired",
  "none-connected": "Nothing connected",
};

/**
 * Connected devices worth a slot. One slot: the emptiest battery, the one to
 * charge next. Several: devices that report a level come first, keeping the
 * stable by-name order from Rust so slots don't swap as levels move.
 */
export function pick(devices: BluetoothDevice[], slots: number): BluetoothDevice[] {
  const on = devices.filter((d) => d.connected);
  if (slots === 1) {
    const withLevel = on.filter((d) => d.battery !== null).sort((a, b) => a.battery! - b.battery!);
    return (withLevel.length ? withLevel : on).slice(0, 1);
  }
  return [...on.filter((d) => d.battery !== null), ...on.filter((d) => d.battery === null)].slice(0, slots);
}

export const levelText = (d: BluetoothDevice) => (d.battery === null ? "—" : `${d.battery}%`);

/** Green, or red at 20% and below. */
export const levelColor = (d: BluetoothDevice) => (d.battery !== null && d.battery <= LOW ? "var(--sys-red)" : "var(--sys-green)");
