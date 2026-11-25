import { useWidgetData } from "../../data/useWidgetData";
import { system } from "../../lib/tauri";
import type { SizeKey, WidgetProps } from "../types";
import { Press } from "../../components/widget-kit/tiles/Press";
import s from "./styles.module.css";
import { messages } from "../../i18n";

export function LanguageView({ size, code, name, still }: { size: SizeKey; code: string; name: string; still?: boolean }) {
  return (
    <Press still={still} className={`surface ${s.root} ${s[size]}`} label={messages().widgets.switchLayout} onClick={() => void system.act("language-next")}>
      <span className={s.code}>{code}</span>
      {size !== "small" && <span className={s.name}>{name}</span>}
    </Press>
  );
}

export default function Widget({ size }: WidgetProps) {
  const { data } = useWidgetData("controls");
  return <LanguageView size={size} code={data?.language ?? "—"} name={data?.languageName ?? ""} />;
}
