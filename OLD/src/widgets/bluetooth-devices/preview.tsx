import type { BluetoothState } from "../../lib/tauri";
import type { WidgetProps } from "../types";
import { BluetoothView } from "./view";

export const DEMO: BluetoothState = {
  radio: true,
  devices: [
    { id: "headphones", name: "Headphones", kind: "headphones", connected: true, battery: 72 },
    { id: "mouse", name: "Mouse", kind: "mouse", connected: true, battery: 18 },
    { id: "controller", name: "Controller", kind: "gamepad", connected: true, battery: 45 },
  ],
};

export default function Preview({ size }: WidgetProps) {
  return <BluetoothView size={size} state={DEMO} still />;
}
