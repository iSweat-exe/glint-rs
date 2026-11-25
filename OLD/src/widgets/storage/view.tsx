import { bytes } from "../../components/widget-kit/format";
import s from "./styles.module.css";
import { messages } from "../../i18n";

/** Bar colour by fill: green, then orange, then red when nearly full. */
function tone(used: number) {
  if (used >= 0.9) return s.red;
  if (used >= 0.75) return s.orange;
  return s.green;
}

export function StorageView({ free, total }: { free: number | null; total: number | null }) {
  const f = free !== null ? bytes(free) : null;
  const used = free !== null && total ? 1 - free / total : 0;
  return (
    <div className={`surface ${s.root}`}>
      <div className={s.line}>
        <span className={`${s.value} tnum`}>{f ? `${f.value} ${f.unit}` : "—"}</span>
        <span className={s.free}>{messages().widgets.free}</span>
      </div>
      <div className={s.track}>
        <div className={`${s.fill} ${tone(used)}`} style={{ width: `${Math.max(2, used * 100)}%` }} />
      </div>
    </div>
  );
}
