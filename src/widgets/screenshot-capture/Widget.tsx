import { Crop, Screen, Windows } from "../../components/widget-kit/tiles/icons";
import { Press } from "../../components/widget-kit/tiles/Press";
import { system } from "../../lib/tauri";
import type { SizeKey, WidgetProps } from "../types";
import s from "./styles.module.css";
import { messages } from "../../i18n";

export function CaptureView({ size, still }: { size: SizeKey; still?: boolean }) {
  return (
    <div className={`surface ${s.root} ${s[size]}`}>
      <Press still={still} className={`${s.btn} ${s.window}`} label={messages().widgets.captureWindow} onClick={() => void system.act("screenshot-window")}>
        <Windows size={18} />
      </Press>
      <Press still={still} className={`${s.btn} ${s.region}`} label={messages().widgets.captureRegion} onClick={() => void system.act("screenshot-region")}>
        <Crop size={18} />
      </Press>
      <Press still={still} className={`${s.btn} ${s.screen}`} label={messages().widgets.captureScreen} onClick={() => void system.act("screenshot-screen")}>
        <Screen size={18} />
      </Press>
    </div>
  );
}

export default function Widget({ size }: WidgetProps) {
  return <CaptureView size={size} />;
}
