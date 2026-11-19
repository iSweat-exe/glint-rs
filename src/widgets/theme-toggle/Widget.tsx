import { Moon, Sun } from "../../components/widget-kit/tiles/icons";
import { Press } from "../../components/widget-kit/tiles/Press";
import { useWidgetData } from "../../data/useWidgetData";
import { system } from "../../lib/tauri";
import type { SizeKey, WidgetProps } from "../types";
import s from "./styles.module.css";

export function ThemeToggleView({ size, light, onToggle, still }: { size: SizeKey; light: boolean; onToggle?: () => void; still?: boolean }) {
  return (
    <div className={`surface ${s.root} ${s[size]}`}>
      <Press still={still} className={s.pill} label={light ? "Switch to dark mode" : "Switch to light mode"} onClick={onToggle}>
        <span className={`${s.knob} ${light ? s.on : ""}`}>
          <Sun size={16} />
        </span>
        <span className={`${s.knob} ${light ? "" : s.on}`}>
          <Moon size={15} />
        </span>
      </Press>
      {size !== "small" && (
        <span className={s.text}>
          <strong>{light ? "Light" : "Dark"}</strong>
          <span>Windows theme</span>
        </span>
      )}
    </div>
  );
}

export default function Widget({ size }: WidgetProps) {
  const { data } = useWidgetData("controls");
  return <ThemeToggleView size={size} light={data?.theme === "light"} onToggle={() => void system.act("theme-toggle")} />;
}
