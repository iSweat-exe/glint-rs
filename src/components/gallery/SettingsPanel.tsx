import { AnimatePresence, motion } from "motion/react";
import { forwardRef, useEffect, useState, type ReactNode } from "react";
import { resolveTuning, TUNING_DEFAULTS, TUNING_FIELDS, type TuningField } from "../../glass/tuning";
import { MAGNIFY_DEFAULT, MAGNIFY_MAX, MAGNIFY_MIN } from "../../lib/magnify";
import { playSound, soundSettings } from "../../lib/sounds";
import { isTauri, shell } from "../../lib/tauri";
import { useUpdates } from "../../lib/updates";
import { useBarMetrics } from "../../lib/useBarMetrics";
import {
  DEFAULT_SOUNDS,
  DOCK_PRESETS,
  dockStyleOf,
  GLASS_FPS_OPTIONS,
  GLASS_VSYNC,
  glassFpsOf,
  matchingPreset,
  type Accent,
  type DockEdge,
  type DockItem,
  type DockPreset,
  type DockStyle,
  type SoundSettings,
} from "../../store/layoutModel";
import { getWidget } from "../../widgets/registry";
import { useWidgetData } from "../../data/useWidgetData";
import type { SizeKey } from "../../widgets/types";
import { useLayout } from "../../store/layout";
import { useUi } from "../../store/ui";
import { ACCENT_ORDER as MAC_ACCENTS, dockStyles, motion as m, radii, readingGlass, type BarSize } from "../../styles/tokens";
import { GlassLayer } from "../dock/GlassLayer";
import g from "./Gallery.module.css";
import s from "./SettingsPanel.module.css";

type PageId = "appearance" | "dock" | "sounds" | "general";

/* ---- sidebar icons: white glyph on a coloured squircle, System Settings style ---- */

const Glyph = ({ bg, children }: { bg: string; children: ReactNode }) => (
  <span className={s.glyph} style={{ background: bg }} aria-hidden>
    <svg viewBox="0 0 20 20" width="14" height="14" fill="none" stroke="#fff" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round">
      {children}
    </svg>
  </span>
);

const PAGES: { id: PageId; label: string; icon: ReactNode }[] = [
  {
    id: "appearance",
    label: "Appearance",
    icon: (
      <Glyph bg="linear-gradient(180deg,#3d9bff,#0a6cf0)">
        <circle cx="10" cy="10" r="6.2" />
        <path d="M10 3.8a6.2 6.2 0 0 1 0 12.4Z" fill="#fff" stroke="none" />
      </Glyph>
    ),
  },
  {
    id: "dock",
    label: "Dock",
    icon: (
      <Glyph bg="linear-gradient(180deg,#5b8cff,#3554e0)">
        <rect x="3" y="11" width="14" height="5" rx="1.8" />
        <path d="M6.5 8.2v.01M10 8.2v.01M13.5 8.2v.01" strokeWidth="2.4" />
      </Glyph>
    ),
  },
  {
    id: "sounds",
    label: "Sounds",
    icon: (
      <Glyph bg="linear-gradient(180deg,#ff5f7a,#e8264a)">
        <path d="M4 8v4h2.6L10 15V5L6.6 8Z" fill="#fff" />
        <path d="M13 7.5a3.4 3.4 0 0 1 0 5M15.2 5.6a6 6 0 0 1 0 8.8" />
      </Glyph>
    ),
  },
  {
    id: "general",
    label: "General",
    icon: (
      <Glyph bg="linear-gradient(180deg,#a0a0a8,#6e6e76)">
        <circle cx="10" cy="10" r="2.4" />
        <path d="M10 3.2v2M10 14.8v2M3.2 10h2M14.8 10h2M5.2 5.2l1.4 1.4M13.4 13.4l1.4 1.4M5.2 14.8l1.4-1.4M13.4 6.6l1.4-1.4" />
      </Glyph>
    ),
  },
];

/** Page kept between openings (for this run). */
let lastPage: PageId = "appearance";

/* ---- controls ---- */

function Segmented<T extends string>({ label, value, options, onChange, id }: { label: string; value: T; options: [T, string][]; onChange: (v: T) => void; id: string }) {
  return (
    <div className={s.row}>
      <span>{label}</span>
      <div className={g.segmented} role="radiogroup" aria-label={label}>
        {options.map(([v, text]) => (
          <button key={v} role="radio" aria-checked={value === v} className={value === v ? g.segOn : undefined} onClick={() => onChange(v)}>
            {value === v && <motion.span layoutId={`settings-seg-${id}`} className={g.segPill} transition={m.spring} />}
            <span>{text}</span>
          </button>
        ))}
      </div>
    </div>
  );
}

function Toggle({ label, hint, on, onChange, disabled }: { label: string; hint?: string; on: boolean; onChange: (v: boolean) => void; disabled?: boolean }) {
  return (
    <div className={`${s.row} ${disabled ? s.disabled : ""}`}>
      <span>
        {label}
        {hint && <small>{hint}</small>}
      </span>
      <button role="switch" aria-checked={on} aria-label={label} disabled={disabled} className={`${g.switch} ${on ? g.switchOn : ""}`} onClick={() => onChange(!on)}>
        <motion.span layout transition={m.spring} className={g.knob} />
      </button>
    </div>
  );
}

function Section({ title, action, children, hint }: { title: string; action?: ReactNode; children: ReactNode; hint?: ReactNode }) {
  return (
    <section className={s.section}>
      <div className={s.sectionHead}>
        <h3>{title}</h3>
        {action}
      </div>
      {children}
      {hint && <p className={s.hint}>{hint}</p>}
    </section>
  );
}

/* ---- Appearance ---- */

const STYLE_ORDER: DockStyle[] = ["black", "white", "liquid", "ios", "midnight"];
const ACCENT_ORDER: readonly Accent[] = MAC_ACCENTS;

function AppearancePage() {
  const settings = useLayout((l) => l.settings);
  const set = useLayout((l) => l.setSettings);
  const style = dockStyleOf(settings);
  const fixed = dockStyles[style].theme;
  const accent = settings.accent ?? "blue";

  return (
    <>
      <Section
        title="Dock style"
        hint={fixed ? `${dockStyles[style].label} always uses ${fixed} mode.` : "Glass refracts whatever is behind the dock. iOS is the clear variant."}
      >
        <div className={s.styles} role="radiogroup" aria-label="Dock style">
          {STYLE_ORDER.map((id) => (
            <button
              key={id}
              role="radio"
              aria-checked={style === id}
              className={`${s.style} ${style === id ? s.styleOn : ""}`}
              onClick={() => set({ dockStyle: id, material: dockStyles[id].material })}
            >
              <span className={`${s.thumb} ${s[`thumb_${id}`]}`}>
                {style === id && <motion.span layoutId="settings-style-ring" className={s.ring} transition={m.spring} />}
                <i />
                <i />
                <i />
              </span>
              <span className={s.styleLabel}>{dockStyles[id].label}</span>
            </button>
          ))}
        </div>
      </Section>

      {!fixed && (
        <Section title="Mode">
          <div className={s.card}>
            <Segmented<"system" | "light" | "dark">
              id="theme"
              label="Appearance"
              value={settings.theme}
              options={[
                ["system", "Auto"],
                ["light", "Light"],
                ["dark", "Dark"],
              ]}
              onChange={(v) => set({ theme: v })}
            />
          </div>
        </Section>
      )}

      <Section title="Color" hint="Switches, sliders, progress and every selection wear it.">
        <div className={s.card}>
          <div className={s.row}>
            <span>Accent color</span>
            <div className={s.swatches} role="radiogroup" aria-label="Accent color">
              {ACCENT_ORDER.map((id) => (
                <button
                  key={id}
                  role="radio"
                  aria-checked={accent === id}
                  aria-label={id}
                  title={id.charAt(0).toUpperCase() + id.slice(1)}
                  className={s.swatch}
                  style={{ background: `var(--accent-${id})` }}
                  onClick={() => set({ accent: id })}
                >
                  <AnimatePresence>
                    {accent === id && (
                      <motion.span key="dot" className={s.swatchDot} initial={{ scale: 0 }} animate={{ scale: 1 }} exit={{ scale: 0 }} transition={m.springBouncy} />
                    )}
                  </AnimatePresence>
                </button>
              ))}
            </div>
          </div>
        </div>
      </Section>
    </>
  );
}

/* ---- Dock ---- */

function fmt(f: TuningField, v: number) {
  const digits = f.step >= 1 ? 0 : f.step >= 0.1 ? 1 : f.step >= 0.01 ? 2 : 3;
  return `${v.toFixed(digits)}${f.unit ?? ""}`;
}

function Slider({ label, hint, min, max, step, value, onChange, onDoubleClick, display, disabled }: {
  label: string;
  hint?: string;
  min: number;
  max: number;
  step: number;
  value: number;
  onChange: (v: number) => void;
  onDoubleClick?: () => void;
  display: string;
  disabled?: boolean;
}) {
  return (
    <label className={`${s.slider} ${disabled ? s.disabled : ""}`}>
      <span className={s.sliderText}>
        {label}
        {hint && <small>{hint}</small>}
      </span>
      <input
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        disabled={disabled}
        style={{ ["--p" as string]: `${((value - min) / (max - min)) * 100}%` }}
        onChange={(e) => onChange(Number(e.target.value))}
        onDoubleClick={onDoubleClick}
        title={onDoubleClick ? "Double-click to reset" : undefined}
      />
      <span className={`${s.sliderValue} tnum`}>{display}</span>
    </label>
  );
}

/** One slider per Liquid Glass parameter, applied live; Reset restores the defaults. */
function GlassTuningSection() {
  const raw = useLayout((l) => l.settings.glass);
  const set = useLayout((l) => l.setSettings);
  const fps = useLayout((l) => glassFpsOf(l.settings));
  const t = resolveTuning(raw);
  const changed = TUNING_FIELDS.some((f) => t[f.key] !== TUNING_DEFAULTS[f.key]);
  return (
    <Section
      title="Liquid Glass"
      action={
        <button className={s.reset} disabled={!changed} onClick={() => set({ glass: undefined })}>
          Reset
        </button>
      }
    >
      <div className={s.card}>
        <Segmented<string>
          id="glass-fps"
          label="Frame rate"
          value={String(fps)}
          options={GLASS_FPS_OPTIONS.map((v) => [String(v), v === GLASS_VSYNC ? "VSync" : `${v} fps`])}
          onChange={(v) => set({ glassFps: Number(v) })}
        />
      </div>
      <p className={s.hint}>How often the live backdrop refreshes. VSync follows your screen's refresh rate for the smoothest result; lower rates use less CPU and battery.</p>
      <div className={s.card}>
        {TUNING_FIELDS.map((f) => (
          <Slider
            key={f.key}
            label={f.label}
            hint={f.hint}
            min={f.min}
            max={f.max}
            step={f.step}
            value={t[f.key]}
            display={fmt(f, t[f.key])}
            onChange={(v) => set({ glass: { ...raw, [f.key]: v } })}
            onDoubleClick={() => set({ glass: { ...raw, [f.key]: TUNING_DEFAULTS[f.key] } })}
          />
        ))}
      </div>
    </Section>
  );
}

/* ---- default layouts ---- */

const implemented = (id: string) => !!getWidget(id)?.implemented;
const unitsOf = (id: string, size: SizeKey) => getWidget(id)?.manifest.sizes[size]?.w ?? 1;

/** Schematic dock: widgets as tiles sized by their grid units, apps as three icons. */
function PresetThumb({ preset }: { preset: DockPreset }) {
  const tiles = (list: DockPreset["leading"]) =>
    list.filter(([id]) => implemented(id)).map(([id, size], i) => <b key={`${id}-${i}`} style={{ flexGrow: unitsOf(id, size) }} />);
  const trailing = tiles(preset.trailing);
  return (
    <span className={s.presetDock} aria-hidden>
      {tiles(preset.leading)}
      <i />
      <i />
      <i />
      {trailing.length > 0 && <em />}
      {trailing}
    </span>
  );
}

/** Ready-made docks. Applying one keeps your apps; Undo puts the previous dock back. */
function LayoutPresets() {
  const items = useLayout((l) => l.items);
  const apply = useLayout((l) => l.applyPreset);
  const restore = useLayout((l) => l.restoreItems);
  const [undo, setUndo] = useState<DockItem[] | null>(null);
  const current = matchingPreset(items, implemented);
  return (
    <Section
      title="Default layouts"
      hint="Your apps and folders stay where they are; only the widgets around them change."
      action={
        undo && (
          <button
            className={s.reset}
            onClick={() => {
              restore(undo);
              setUndo(null);
            }}
          >
            Undo
          </button>
        )
      }
    >
      <div className={s.presets} role="radiogroup" aria-label="Default layouts">
        {DOCK_PRESETS.map((p) => (
          <button
            key={p.id}
            role="radio"
            aria-checked={current === p.id}
            className={`${s.preset} ${current === p.id ? s.presetOn : ""}`}
            onClick={() => {
              if (current === p.id) return;
              const before = apply(p.id);
              setUndo((u) => u ?? before);
            }}
          >
            <span className={s.presetArt}>
              {current === p.id && <motion.span layoutId="settings-preset-ring" className={s.ring} transition={m.spring} />}
              <PresetThumb preset={p} />
            </span>
            <span className={s.presetName}>{p.name}</span>
            <span className={s.presetText}>{p.description}</span>
          </button>
        ))}
      </div>
    </Section>
  );
}

/** macOS Dock magnification: on/off and how large icons get under the cursor. */
function MagnificationSection() {
  const raw = useLayout((l) => l.settings.magnification);
  const set = useLayout((l) => l.setSettings);
  const mag = { ...MAGNIFY_DEFAULT, ...raw };
  return (
    <Section title="Magnification" hint="Icons grow as the pointer passes over them. Widgets keep their size and move aside.">
      <div className={s.card}>
        <Toggle label="Magnification" on={mag.enabled} onChange={(v) => set({ magnification: { ...mag, enabled: v } })} />
        <Slider
          label="Size"
          min={MAGNIFY_MIN}
          max={MAGNIFY_MAX}
          step={0.05}
          value={mag.size}
          display={`${Math.round(mag.size * 100)}%`}
          disabled={!mag.enabled}
          onChange={(v) => set({ magnification: { ...mag, size: v } })}
          onDoubleClick={() => set({ magnification: { ...mag, size: MAGNIFY_DEFAULT.size } })}
        />
      </div>
    </Section>
  );
}

function DockPage() {
  const settings = useLayout((l) => l.settings);
  const set = useLayout((l) => l.setSettings);
  const bar = useBarMetrics();
  const glassy = dockStyles[dockStyleOf(settings)].material === "liquid";
  return (
    <>
      <LayoutPresets />
      <Section title="Size and position">
        <div className={s.card}>
          <Segmented<BarSize>
            id="size"
            label="Bar size"
            value={bar.size}
            options={[
              ["small", "Small"],
              ["normal", "Normal"],
              ["full", "Full"],
            ]}
            onChange={(v) => set({ barSize: v })}
          />
          <Segmented<DockEdge>
            id="pos"
            label="Position"
            value={settings.position ?? "bottom"}
            options={[
              ["bottom", "Bottom"],
              ["top", "Top"],
            ]}
            onChange={(v) => set({ position: v })}
          />
        </div>
      </Section>
      <MagnificationSection />
      <Section title="Editing">
        <div className={s.card}>
          <Toggle label="Wiggle in edit mode" hint="Items jiggle while you rearrange them" on={settings.wiggle} onChange={(v) => set({ wiggle: v })} />
        </div>
      </Section>
      {glassy && <GlassTuningSection />}
    </>
  );
}

/* ---- Sounds ---- */

function SoundsPage() {
  const raw = useLayout((l) => l.settings.sounds);
  const set = useLayout((l) => l.setSettings);
  const snd: SoundSettings = { ...DEFAULT_SOUNDS, ...raw };
  const put = (patch: Partial<SoundSettings>) => set({ sounds: { ...raw, ...patch } });

  return (
    <>
      <Section title="Interface" hint="Short, quiet sounds made on the fly. Nothing plays for notifications or apps.">
        <div className={s.card}>
          <Toggle
            label="Play interface sounds"
            hint="When panels open, items move, and so on"
            on={snd.enabled}
            onChange={(v) => {
              put({ enabled: v });
              if (v) playSound("open", snd.volume);
            }}
          />
          <Slider
            label="Volume"
            min={0}
            max={1}
            step={0.05}
            value={snd.volume}
            display={`${Math.round(snd.volume * 100)}%`}
            disabled={!snd.enabled}
            onChange={(v) => {
              put({ volume: v });
              playSound("tick", v);
            }}
          />
        </div>
      </Section>
      <Section title="Play a sound for">
        <div className={s.card}>
          {(
            [
              ["panels", "Panels opening and closing", "Folders, menus, Settings, the gallery", "open"],
              ["editMode", "Edit mode", "Entering and leaving it", "edit"],
              ["items", "Adding and removing items", "Apps and widgets in the dock", "add"],
            ] as const
          ).map(([key, label, hint, sample]) => (
            <Toggle
              key={key}
              label={label}
              hint={hint}
              disabled={!snd.enabled}
              on={snd[key]}
              onChange={(v) => {
                put({ [key]: v });
                if (v) playSound(sample, soundSettings().volume);
              }}
            />
          ))}
        </div>
      </Section>
    </>
  );
}

/* ---- General ---- */

/** Opt-in live plan usage for the Claude widgets, with the reason when it fails. */
function ClaudeSection() {
  const on = useLayout((l) => !!l.settings.claudeLive);
  const set = useLayout((l) => l.setSettings);
  const { data } = useWidgetData("ai-usage");
  const lim = data?.claude?.limits;
  const error = on ? data?.claude?.liveError : null;
  const status = !on
    ? null
    : error
      ? error
      : lim?.source === "anthropic" && lim.updatedAt
        ? `Updated ${new Date(lim.updatedAt).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" })}`
        : "Waiting for the first reading…";
  return (
    <Section
      title="Claude"
      hint="Uses your Claude Code sign-in to ask Anthropic for your 5-hour and weekly usage, like Claude Desktop does. The token stays on this PC and only goes to api.anthropic.com. Off: Open Dock reads Claude Code's local files only."
    >
      <div className={s.card}>
        <Toggle label="Live plan usage" hint={status ?? "5-hour and weekly percentages, every 2 minutes"} on={on} onChange={(v) => set({ claudeLive: v })} />
      </div>
    </Section>
  );
}

/** Version, check button, and install with progress. */
function UpdatesSection() {
  const u = useUpdates();
  useEffect(() => {
    if (isTauri && !u.current) void useUpdates.getState().check();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const busy = u.status === "checking" || u.status === "downloading" || u.status === "installing";
  const pct = u.progress === null ? null : Math.round(u.progress * 100);
  const line =
    u.status === "checking"
      ? "Checking for updates…"
      : u.status === "available"
        ? `Version ${u.info?.version} is available`
        : u.status === "downloading"
          ? pct === null
            ? "Downloading…"
            : `Downloading… ${pct}%`
          : u.status === "installing"
            ? "Installing, Open Dock will restart…"
            : u.status === "upToDate"
              ? "Open Dock is up to date"
              : u.status === "error"
                ? "Couldn't check for updates"
                : "Checks automatically every 6 hours";

  return (
    <Section title="Updates">
      <div className={s.card}>
        <div className={s.row}>
          <span>
            Open Dock {u.current ?? (isTauri ? "" : "(preview)")}
            <small className={u.status === "error" ? s.err : u.status === "available" ? s.accentText : undefined} title={u.error ?? undefined}>
              {line}
            </small>
          </span>
          {u.status === "available" ? (
            <button className={s.primary} onClick={() => void u.install()}>
              Install & Restart
            </button>
          ) : (
            <button className={s.secondary} disabled={!isTauri || busy} onClick={() => void u.check(true)}>
              {busy ? "Checking…" : "Check Now"}
            </button>
          )}
        </div>
        {(u.status === "downloading" || u.status === "installing") && (
          <div className={s.progress}>
            <span style={{ width: pct === null ? "30%" : `${pct}%` }} className={pct === null ? s.indeterminate : undefined} />
          </div>
        )}
        {u.status === "available" && u.info?.notes && <p className={s.notes}>{u.info.notes}</p>}
      </div>
    </Section>
  );
}

function GeneralPage() {
  const settings = useLayout((l) => l.settings);
  const set = useLayout((l) => l.setSettings);
  return (
    <>
      <Section title="Behavior">
        <div className={s.card}>
          <Toggle label="Replace Windows taskbar" hint="Hidden while the dock runs, restored on exit" on={settings.hideNativeTaskbar} onChange={(v) => set({ hideNativeTaskbar: v })} />
          <Toggle label="Follow the active screen" hint="Push the cursor against a screen's edge" on={settings.followScreen} onChange={(v) => set({ followScreen: v })} />
        </div>
      </Section>
      <ClaudeSection />
      <UpdatesSection />
      {isTauri && (
        <button className={s.quit} onClick={() => void shell.quit()}>
          Quit Open Dock
        </button>
      )}
    </>
  );
}

const PAGE_VIEW: Record<PageId, () => ReactNode> = {
  appearance: AppearancePage,
  dock: DockPage,
  sounds: SoundsPage,
  general: GeneralPage,
};

/** Dock settings, opened from the right-click menu: sidebar of pages + content. */
export const SettingsPanel = forwardRef<HTMLDivElement>(function SettingsPanel(_, ref) {
  const top = useLayout((l) => l.settings.position === "top");
  const bar = useBarMetrics();
  const [page, setPage] = useState<PageId>(lastPage);
  const offset = bar.bottom + bar.height + 10;
  const close = () => useUi.getState().set({ settingsOpen: false });
  const go = (p: PageId) => {
    lastPage = p;
    setPage(p);
  };
  const View = PAGE_VIEW[page];
  const current = PAGES.find((p) => p.id === page)!;

  return (
    <motion.div
      ref={ref}
      className={s.panel}
      data-shape-radius={radii.dock}
      style={{ ...(top ? { top: offset } : { bottom: offset }), maxHeight: `calc(100vh - ${offset + 16}px)`, transformOrigin: top ? "50% 0%" : "50% 100%" }}
      initial={{ opacity: 0, y: top ? -10 : 10, scale: 0.98 }}
      animate={{ opacity: 1, y: 0, scale: 1 }}
      exit={{ opacity: 0, y: top ? -8 : 8, scale: 0.98, transition: { duration: m.duration.fast, ease: m.ease } }}
      transition={m.springGentle}
      onContextMenu={(e) => e.preventDefault()}
    >
      <GlassLayer radius={radii.dock} look={readingGlass} />

      <aside className={s.sidebar}>
        <h1>Settings</h1>
        <nav className={s.nav} aria-label="Settings pages">
          {PAGES.map((p) => (
            <button key={p.id} className={`${s.navItem} ${page === p.id ? s.navOn : ""}`} aria-current={page === p.id ? "page" : undefined} onClick={() => go(p.id)}>
              {page === p.id && <motion.span layoutId="settings-nav-pill" className={s.navPill} transition={m.spring} />}
              {p.icon}
              <span>{p.label}</span>
            </button>
          ))}
        </nav>
      </aside>

      <main className={s.main}>
        <header className={s.header}>
          <h2>{current.label}</h2>
          <button className={s.close} onClick={close} aria-label="Close settings">
            <svg viewBox="0 0 24 24" width="12" height="12" stroke="currentColor" strokeWidth="2.6" strokeLinecap="round" aria-hidden>
              <path d="M6 6l12 12M18 6 6 18" />
            </svg>
          </button>
        </header>
        <div className={s.scroll}>
          <AnimatePresence mode="wait" initial={false}>
            <motion.div
              key={page}
              className={s.page}
              initial={{ opacity: 0, y: 6 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, transition: { duration: 0.08 } }}
              transition={{ duration: m.duration.base, ease: m.ease }}
            >
              <View />
            </motion.div>
          </AnimatePresence>
        </div>
      </main>
    </motion.div>
  );
});
