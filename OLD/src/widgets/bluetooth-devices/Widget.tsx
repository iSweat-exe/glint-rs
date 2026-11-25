import { usePoll } from "../../components/widget-kit/usePoll";
import { logged } from "../../lib/log";
import { bluetooth, isTauri, radios } from "../../lib/tauri";
import type { WidgetProps } from "../types";
import { DEMO } from "./preview";
import { BluetoothView } from "./view";

/**
 * Battery levels move by a percent every few minutes, and each read may ask a
 * device over the air: once a minute is plenty, and still catches a headset
 * being switched on soon enough.
 */
const EVERY = 60_000;

const openSettings = () => void radios.openSettings("ms-settings:bluetooth").catch(logged("open Bluetooth settings"));

export default function Widget({ size }: WidgetProps) {
  const { data } = usePoll(isTauri ? "bluetooth-devices" : null, bluetooth.devices, EVERY);
  // The browser preview has no Bluetooth: show the demo devices instead.
  if (!isTauri) return <BluetoothView size={size} state={DEMO} />;
  return <BluetoothView size={size} state={data ?? null} onSettings={openSettings} />;
}
