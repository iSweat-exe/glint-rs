import type { WidgetItem } from "../../store/layoutModel";
import { useLayout } from "../../store/layout";
import { getWidget } from "../../widgets/registry";
import { resolveSettings, type SettingField } from "../../widgets/types";
import { motion } from "motion/react";
import { motion as m } from "../../styles/tokens";
import g from "../gallery/Gallery.module.css";
import s from "./Popover.module.css";

/** Form generated from a widget's `settingsSchema` (opened with the gear in edit mode). */
export function WidgetSettings({ item }: { item: WidgetItem }) {
  const set = useLayout((l) => l.setWidgetSettings);
  const man = getWidget(item.widgetId)?.manifest;
  if (!man?.settingsSchema?.length) return null;
  const values = resolveSettings(man, item.settings);
  const put = (key: string, v: unknown) => set(item.instanceId, { [key]: v });

  return (
    <div className={`${s.body} ${s.settings}`}>
      <div className={s.title}>{man.name}</div>
      {man.settingsSchema.map((f) => (
        <Field key={f.key} field={f} value={values[f.key]} onChange={(v) => put(f.key, v)} />
      ))}
    </div>
  );
}

function Field({ field: f, value, onChange }: { field: SettingField; value: unknown; onChange: (v: unknown) => void }) {
  // Booleans are a macOS switch on the label's row, not a bare checkbox.
  if (f.type === "boolean") {
    const on = Boolean(value);
    return (
      <div className={s.switchRow}>
        <span className={s.fieldLabel}>{f.label}</span>
        <button role="switch" aria-checked={on} aria-label={f.label} className={`${g.switch} ${on ? g.switchOn : ""}`} onClick={() => onChange(!on)}>
          <motion.span layout transition={m.spring} className={g.knob} />
        </button>
      </div>
    );
  }
  return (
    <label className={s.field}>
      <span className={s.fieldLabel}>{f.label}</span>
      {f.type === "number" ? (
        <input
          className={s.input}
          type="number"
          value={Number(value)}
          min={f.min}
          max={f.max}
          step={f.step ?? 1}
          onChange={(e) => {
            const n = Number(e.target.value);
            if (Number.isFinite(n)) onChange(Math.min(f.max ?? Infinity, Math.max(f.min ?? -Infinity, n)));
          }}
        />
      ) : f.type === "select" ? (
        <select className={s.input} value={String(value)} onChange={(e) => onChange(e.target.value)}>
          {f.options.map((o) => (
            <option key={o.value} value={o.value}>
              {o.label}
            </option>
          ))}
        </select>
      ) : (
        <input
          className={s.input}
          type="text"
          value={String(value ?? "")}
          placeholder={f.placeholder}
          spellCheck={false}
          onChange={(e) => onChange(e.target.value)}
        />
      )}
    </label>
  );
}
