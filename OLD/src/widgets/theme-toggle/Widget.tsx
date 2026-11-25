import { Moon, Sun } from "../../components/widget-kit/tiles/icons";
import { Press } from "../../components/widget-kit/tiles/Press";
import { useWidgetData } from "../../data/useWidgetData";
import { system } from "../../lib/tauri";
import type { SizeKey, WidgetProps } from "../types";
import s from "./styles.module.css";
import { messages } from "../../i18n";

export function ThemeToggleView({ size, light, onToggle, still }: { size: SizeKey; light: boolean; onToggle?: () => void; still?: boolean }) {
  return (
    <div className={`surface ${s.root} ${s[size]}`}>
      <Press still={still} className={s.pill} label={light ? messages().widgets.toDark : messages().widgets.toLight} onClick={onToggle}>
        <span className={`${s.knob} ${light ? s.on : ""}`}>
          <Sun size={16} />
        </span>
        <span className={`${s.knob} ${light ? "" : s.on}`}>
          <Moon size={15} />
        </span>
      </Press>
      {size !== "small" && (
        <span className={s.text}>
          <strong>{light ? messages().widgets.light : messages().widgets.dark}</strong>
          <span>{messages().widgets.windowsTheme}</span>
        </span>
      )}
    </div>
  );
}

export default function Widget({ size }: WidgetProps) {
  const { data } = useWidgetData("controls");
  return <ThemeToggleView size={size} light={data?.theme === "light"} onToggle={() => void system.act("theme-toggle")} />;
}
