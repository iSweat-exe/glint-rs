import { useEffect, useState } from "react";
import { isTauri, secrets, system } from "../../lib/tauri";
import { refreshPolls } from "../widget-kit/usePoll";
import type { WidgetItem } from "../../store/layoutModel";
import { useLayout } from "../../store/layout";
import { allWidgets, getWidget } from "../../widgets/registry";
import { resolveSettings, sharedKey, type SettingField, type SizeKey } from "../../widgets/types";
import { motion } from "motion/react";
import { PopUpButton } from "../ui/PopUpButton";
import { motion as m } from "../../styles/tokens";
import g from "../gallery/Gallery.module.css";
import s from "./Popover.module.css";
import { log } from "../../lib/log";
import { fmt, messages } from "../../i18n";
import { useLocalizedManifest, widgetName } from "../../widgets/i18n";

/** Form generated from a widget's `settingsSchema` (opened with the gear in edit mode). */
export function WidgetSettings({ item }: { item: WidgetItem }) {
  const set = useLayout((l) => l.setWidgetSettings);
  const setSettings = useLayout((l) => l.setSettings);
  const shared = useLayout((l) => l.settings.shared);
  const english = getWidget(item.widgetId)?.manifest;
  const man = useLocalizedManifest(english);
  if (!english || !man?.settingsSchema?.length) return null;
  const values = resolveSettings(man, item.settings, shared);
  const put = (f: SettingField, v: unknown) => {
    const name = sharedKey(f);
    if (name) setSettings({ shared: { ...useLayout.getState().settings.shared, [name]: v } });
    else set(item.instanceId, { [f.key]: v });
  };

  return (
    <div className={`${s.body} ${s.settings}`}>
      <div className={s.title}>{man.name}</div>
      {man.settingsSchema.map((f) => (
        <Field key={f.key} field={f} size={item.size} value={values[f.key]} onChange={(v) => put(f, v)} />
      ))}
      {man.settingsSchema.some((f) => sharedKey(f) || f.type === "secret") && (
        <p className={s.sharedNote}>{fmt(messages().widgetSettings.sharedNote, { service: english.name.replace(/\s.*$/, "") })}</p>
      )}
    </div>
  );
}

function Field({ field: f, size, value, onChange }: { field: SettingField; size: SizeKey; value: unknown; onChange: (v: unknown) => void }) {
  if (f.type === "secret") return <SecretField field={f} />;
  if (f.type === "widgets") return <WidgetListField field={f} size={size} value={Array.isArray(value) ? (value as string[]) : f.default} onChange={onChange} />;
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

/** Widgets a widget stack can hold at its size (not another stack, not the Apps block). */
function stackable(size: SizeKey) {
  return allWidgets
    .filter((w) => w.implemented && w.manifest.sizes[size] && w.manifest.id !== "smart-stack" && w.manifest.id !== "apps")
    .sort((a, b) => widgetName(a.manifest.id).localeCompare(widgetName(b.manifest.id)));
}

/** The pages of a widget stack: reorder, remove, add any widget that fits. */
function WidgetListField({ field: f, size, value, onChange }: { field: Extract<SettingField, { type: "widgets" }>; size: SizeKey; value: string[]; onChange: (v: unknown) => void }) {
  const fits = stackable(size);
  const pages = value.filter((id) => fits.some((w) => w.manifest.id === id));
  const move = (i: number, d: -1 | 1) => {
    const next = [...pages];
    [next[i], next[i + d]] = [next[i + d]!, next[i]!];
    onChange(next);
  };
  const free = fits.filter((w) => !pages.includes(w.manifest.id));
  return (
    <div className={s.field}>
      <span className={s.fieldLabel}>{f.label}</span>
      <ol className={s.stackList}>
        {pages.map((id, i) => (
          <li key={id} className={s.stackRow}>
            <span className={s.stackName}>{widgetName(id)}</span>
            <button className={s.stackBtn} aria-label={messages().widgetSettings.moveUp} disabled={i === 0} onClick={() => move(i, -1)}>
              ↑
            </button>
            <button className={s.stackBtn} aria-label={messages().widgetSettings.moveDown} disabled={i === pages.length - 1} onClick={() => move(i, 1)}>
              ↓
            </button>
            <button className={s.stackBtn} aria-label={messages().common.remove} disabled={pages.length <= 1} onClick={() => onChange(pages.filter((p) => p !== id))}>
              ✕
            </button>
          </li>
        ))}
      </ol>
      {free.length > 0 && (
        <PopUpButton
          value=""
          placeholder={messages().widgetSettings.add}
          label={messages().widgetSettings.addLabel}
          options={free.map((w) => ({ value: w.manifest.id, label: widgetName(w.manifest.id) }))}
          onChange={(id) => onChange([...pages, id])}
        />
      )}
    </div>
  );
}

/** Write-only: the key goes to the Credential Manager and is never shown again. */
function SecretField({ field: f }: { field: Extract<SettingField, { type: "secret" }> }) {
  const [saved, setSaved] = useState<boolean | null>(null);
  const [draft, setDraft] = useState("");
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    if (isTauri) void secrets.has(f.secret).then(setSaved).catch((e) => {
      log.warn(`secret ${f.secret}`, e);
      setSaved(false);
    });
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
        {saved && <span className={s.saved}>{messages().widgetSettings.saved}</span>}
      </span>
      <span className={s.secretRow}>
        <input
          className={s.input}
          type="password"
          value={draft}
          placeholder={saved ? messages().widgetSettings.replaceKey : f.placeholder ?? messages().widgetSettings.pasteKey}
          spellCheck={false}
          autoComplete="off"
          disabled={!isTauri}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && void save()}
        />
        {draft ? (
          <button className={s.secretBtn} onClick={(e) => (e.preventDefault(), void save())}>
            {messages().widgetSettings.save}
          </button>
        ) : saved ? (
          <button
            className={s.secretBtn}
            onClick={(e) => {
              e.preventDefault();
              void secrets.remove(f.secret).then(() => (setSaved(false), refreshPolls()));
            }}
          >
            {messages().common.remove}
          </button>
        ) : null}
      </span>
      {(error || f.help) && <span className={s.help}>{error ?? f.help}</span>}
      {f.link && (
        <button
          type="button"
          className={s.helpLink}
          disabled={!isTauri}
          onClick={(e) => {
            // Inside the label: keep the click from focusing the input instead.
            e.preventDefault();
            void system.open(f.link!.url).catch((err) => setError(String(err)));
          }}
        >
          {f.link.label} ↗
        </button>
      )}
    </label>
  );
}
