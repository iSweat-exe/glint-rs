import { AppImage } from "../../components/dock/AppIcon";
import { apps, isTauri } from "../../lib/tauri";
import type { ProcessRow } from "../../data/types";
import { Press } from "../../components/widget-kit/tiles/Press";
import s from "../top-cpu/styles.module.css";
import { logged } from "../../lib/log";
import { messages } from "../../i18n";

export interface TopRow extends Pick<ProcessRow, "name" | "path" | "value"> {
  /** Sample colour shown instead of the app's icon (gallery). */
  color?: string;
}

export function TopView({ rows, format, still, empty }: { rows: TopRow[]; format: (v: number) => string; still?: boolean; empty: string }) {
  const open = () => {
    if (isTauri) void apps.activate({ name: "Task Manager", path: "taskmgr.exe" }).catch(logged("open Task Manager"));
  };
  return (
    <Press still={still} className={`surface ${s.root}`} label={messages().widgets.openTaskManager} onClick={open}>
      {rows.length === 0 && <span className={s.empty}>{empty}</span>}
      {rows.map((r) => (
        <span key={r.path || r.name} className={s.row}>
          {r.color ? <span className={s.swatch} style={{ background: r.color }} /> : <AppImage path={r.path} name={r.name} className={s.icon} />}
          <span className={s.name}>{r.name}</span>
          <span className={`${s.value} tnum`}>{format(r.value)}</span>
        </span>
      ))}
    </Press>
  );
}

export const pct = (v: number) => (v >= 10 ? `${Math.round(v)}%` : `${v.toFixed(1)}%`);
export const bytes = (v: number) => (v >= 1e9 ? `${(v / 1e9).toFixed(1)} GB` : `${Math.round(v / 1e6)} MB`);
