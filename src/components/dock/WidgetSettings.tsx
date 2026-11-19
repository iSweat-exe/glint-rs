import { useEffect, useState } from "react";
import { isTauri, secrets } from "../../lib/tauri";
import { refreshPolls } from "../widget-kit/usePoll";
import type { WidgetItem } from "../../store/layoutModel";
import { useLayout } from "../../store/layout";
import { getWidget } from "../../widgets/registry";
import { resolveSettings, type SettingField } from "../../widgets/types";
import { motion } from "motion/react";
import { motion as m } from "../../styles/tokens";
import g from "../gallery/Gallery.module.css";
import s from "./Popover.module.css";
import { PopUpButton } from "../ui/PopUpButton";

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
  if (f.type === "secret") return <SecretField field={f} />;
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
        <PopUpButton value={String(value)} options={f.options} onChange={onChange} label={f.label} />
      ) : f.type === "text" ? (
        <textarea
          className={`${s.input} ${s.textarea}`}
          rows={f.rows ?? 5}
          value={String(value ?? "")}
          placeholder={f.placeholder}
          spellCheck={false}
          onChange={(e) => onChange(e.target.value)}
        />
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

/** Write-only: the key goes to the Credential Manager and is never shown again. */
function SecretField({ field: f }: { field: Extract<SettingField, { type: "secret" }> }) {
  const [saved, setSaved] = useState<boolean | null>(null);
  const [draft, setDraft] = useState("");
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    if (isTauri) void secrets.has(f.secret).then(setSaved).catch(() => setSaved(false));
  }, [f.secret]);
  const save = async () => {
    if (!draft.trim()) return;
    try {
      await secrets.set(f.secret, draft.trim());
      setDraft("");
      setSaved(true);
      setError(null);
      refreshPolls();
    } catch (e) {
      setError(String(e));
    }
  };
  return (
    <label className={s.field}>
      <span className={s.fieldLabel}>
        {f.label}
        {saved && <span className={s.saved}> · saved</span>}
      </span>
      <span className={s.secretRow}>
        <input
          className={s.input}
          type="password"
          value={draft}
          placeholder={saved ? "Replace the saved key" : f.placeholder ?? "Paste the key"}
          spellCheck={false}
          autoComplete="off"
          disabled={!isTauri}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && void save()}
        />
        {draft ? (
          <button className={s.secretBtn} onClick={(e) => (e.preventDefault(), void save())}>
            Save
          </button>
        ) : saved ? (
          <button
            className={s.secretBtn}
            onClick={(e) => {
              e.preventDefault();
              void secrets.remove(f.secret).then(() => (setSaved(false), refreshPolls()));
            }}
          >
            Remove
          </button>
        ) : null}
      </span>
      {(error || f.help) && <span className={s.help}>{error ?? f.help}</span>}
    </label>
  );
}
