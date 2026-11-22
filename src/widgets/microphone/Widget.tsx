import { Headphones, Mic } from "../../components/widget-kit/tiles/icons";
import { Press } from "../../components/widget-kit/tiles/Press";
import { useWidgetData } from "../../data/useWidgetData";
import { system } from "../../lib/tauri";
import type { SizeKey, WidgetProps } from "../types";
import s from "./styles.module.css";
import { messages } from "../../i18n";

export function MicrophoneView({ size, micMuted, soundMuted, still }: { size: SizeKey; micMuted: boolean; soundMuted: boolean; still?: boolean }) {
  return (
    <div className={`surface ${s.root} ${s[size]}`}>
      <Press still={still} className={`${s.btn} ${micMuted ? s.off : ""}`} label={micMuted ? messages().widgets.unmuteMic : messages().widgets.muteMic} onClick={() => void system.act("mute-mic")}>
        <Mic size={22} off={micMuted} />
      </Press>
      <Press still={still} className={`${s.btn} ${soundMuted ? s.off : ""}`} label={soundMuted ? messages().widgets.unmuteSound : messages().widgets.muteSound} onClick={() => void system.act("mute-output")}>
        <Headphones size={22} off={soundMuted} />
      </Press>
    </div>
  );
}

export default function Widget({ size }: WidgetProps) {
  const { data } = useWidgetData("controls");
  return <MicrophoneView size={size} micMuted={!!data?.micMuted} soundMuted={!!data?.output?.muted} />;
}
