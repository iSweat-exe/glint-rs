import { AnimatePresence, motion } from "motion/react";
import { forwardRef, useEffect, useRef, useState, useSyncExternalStore, type ReactNode } from "react";
import { MAGNIFY_DEFAULT, MAGNIFY_MAX, MAGNIFY_MIN } from "../../lib/magnify";
import { aiUsage, appStats, autostart, claude, glassStats, invoke, isTauri, shell, type AppStats, type ClaudeAccount, type GlassStats } from "../../lib/tauri";
import { refreshSource } from "../../data/store";
import { useUpdates } from "../../lib/updates";
import { useBarMetrics } from "../../lib/useBarMetrics";
import {
  DOCK_PRESETS,
  dockStyleOf,
  GLASS_FPS_DISPLAY,
  GLASS_FPS_OPTIONS,
  glassFpsOf,
  matchingPreset,
  type DockEdge,
  type DockItem,
  type DockPreset,
  type DockStyle,
  CLAUDE_CONSENT_VERSION,
  claudeLiveAllowed,
} from "../../store/layoutModel";
import { getWidget } from "../../widgets/registry";
import { useWidgetData } from "../../data/useWidgetData";
import type { SizeKey } from "../../widgets/types";
import { useLayout } from "../../store/layout";
import { useUi } from "../../store/ui";
import { ACCENT_ORDER as MAC_ACCENTS, dockStyles, motion as m, radii, type BarSize } from "../../styles/tokens";
import { GlassLayer } from "../dock/GlassLayer";
import { ConfigSection } from "./ConfigSection";
import { gpuFailure, gpuStatus, subscribeGpu } from "../../glass/gpu";
import { GLASS_DEFAULTS, GLASS_RANGES, glassTuningOf, type GlassTuning, TINTED } from "../../glass/settings";
import g from "./Gallery.module.css";
import s from "./SettingsPanel.module.css";
import { getLastCrash, log, logged, openLogsFolder } from "../../lib/log";
import { useIsDark } from "../../lib/useIsDark";
import { fmt, isLocale, LOCALE_NAMES, LOCALES, messages, rich, useMessages } from "../../i18n";
import { number, percent, unit } from "../../i18n/intl";
import { getSystemLocale } from "../../i18n/system";
import { PopUpButton } from "../ui/PopUpButton";
import { announce, radioGroupKeys, useDialogFocus } from "../../lib/a11y";
import { useActiveWallpaperAccent } from "../../lib/wallpaperAccent";

type PageId = "appearance" | "dock" | "general";

/* ---- sidebar icons: white glyph on a coloured squircle, System Settings style ---- */

const Glyph = ({ bg, children }: { bg: string; children: ReactNode }) => (
  <span className={s.glyph} style={{ background: bg }} aria-hidden>
    <svg viewBox="0 0 20 20" width="14" height="14" fill="none" stroke="#fff" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round">
      {children}
    </svg>
  </span>
);

const PAGES: { id: PageId; icon: ReactNode }[] = [
  {
    id: "appearance",
    icon: (
      <Glyph bg="linear-gradient(180deg,#3d9bff,#0a6cf0)">
        <circle cx="10" cy="10" r="6.2" />
        <path d="M10 3.8a6.2 6.2 0 0 1 0 12.4Z" fill="#fff" stroke="none" />
      </Glyph>
    ),
  },
  {
    id: "dock",
    icon: (
      <Glyph bg="linear-gradient(180deg,#5b8cff,#3554e0)">
        <rect x="3" y="11" width="14" height="5" rx="1.8" />
        <path d="M6.5 8.2v.01M10 8.2v.01M13.5 8.2v.01" strokeWidth="2.4" />
      </Glyph>
    ),
  },
  {
    id: "general",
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
      <div className={g.segmented} role="radiogroup" aria-label={label} onKeyDown={radioGroupKeys}>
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

/**
 * The capture's real numbers, so a frame rate can be checked: captures per
 * second (capped by the setting, lowered when idle), and frames the page
 * received (only when something behind the glass changed).
 */
function GlassMeter() {
  const [st, setSt] = useState<GlassStats | null>(null);
  const gpu = useSyncExternalStore(subscribeGpu, gpuStatus);
  const t = useMessages().settings.meter;
  const renderer = gpu === "ready" ? t.gpu : gpu === "failed" ? fmt(t.gpuFailed, { reason: String(gpuFailure() ?? "") }) : gpu === "starting" ? t.gpuStarting : t.svg;
  useEffect(() => {
    let alive = true;
    const read = () => void glassStats().then((v) => alive && setSt(v)).catch(() => {});
    read();
    const t = setInterval(read, 1000);
    return () => {
      alive = false;
      clearInterval(t);
    };
  }, []);
  return (
    <div className={s.row}>
      <span className="tnum">
        {t.measured}
        <small>
          {st && st.grabs > 0
            ? fmt(t.stats, { grabs: Math.round(st.grabs), frames: Math.round(st.frames), ms: number(st.grabMs, { minimumFractionDigits: 1, maximumFractionDigits: 1 }), kb: Math.round(st.frameKb), w: st.width, h: st.height, backend: st.backend })
            : fmt(t.noCaptures, { phase: st?.phase ?? "starting" })}
          {st?.error ? fmt(t.lastError, { error: st.error }) : ""}
          {fmt(t.renderer, { renderer })}
        </small>
      </span>
    </div>
  );
}

/* ---- Appearance ---- */

const STYLE_ORDER: DockStyle[] = ["white", "black", "clear"];
const ACCENT_ORDER = MAC_ACCENTS;

function AppearancePage() {
  const settings = useLayout((l) => l.settings);
  const set = useLayout((l) => l.setSettings);
  const style = dockStyleOf(settings);
  const accent = settings.accent ?? "blue";
  const t = useMessages().settings;
  const c = useMessages().common;
  const fromWallpaper = !!settings.accentFromWallpaper;
  const wallpaperAccent = useActiveWallpaperAccent();

  return (
    <>
      <Section title={t.theme} hint={style === "clear" ? t.themeHintClear : t.themeHint}>
        <div className={s.styles} role="radiogroup" aria-label={t.theme} onKeyDown={radioGroupKeys}>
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
              <span className={s.styleLabel}>{t.styles[id]}</span>
            </button>
          ))}
        </div>
      </Section>

      {style === "clear" && <GlassSection />}

      {style === "clear" && (
        <Section title={t.refresh} hint={t.refreshHint}>
          <div className={s.card}>
            <Segmented<string>
              id="glass-fps"
              label={t.frameRate}
              value={String(glassFpsOf(settings))}
              options={[["auto", c.auto], ...GLASS_FPS_OPTIONS.map((v): [string, string] => [String(v), v === GLASS_FPS_DISPLAY ? t.display : fmt(t.fps, { n: v })])]}
              onChange={(v) => set({ glassFps: v === "auto" ? undefined : Number(v) })}
            />
            {isTauri && <GlassMeter />}
          </div>
        </Section>
      )}

      <Section title={t.color} hint={t.colorHintWallpaper}>
        <div className={s.card}>
          <Toggle
            label={t.accentWallpaper}
            hint={!isTauri ? t.claude.worksInApp : !fromWallpaper ? t.accentWallpaperOff : wallpaperAccent ? t.accentWallpaperOn : t.accentWallpaperNone}
            on={fromWallpaper}
            onChange={(v) => set({ accentFromWallpaper: v })}
          />
          <div className={s.row}>
            <span>{t.accentColor}</span>
            <div className={s.swatches} role="radiogroup" aria-label={t.accentColor} onKeyDown={radioGroupKeys}>
              <AnimatePresence initial={false}>
                {wallpaperAccent && (
                  <motion.button
                    key="wallpaper"
                    role="radio"
                    aria-checked
                    aria-label={t.fromWallpaper}
                    title={t.fromWallpaper}
                    className={`${s.swatch} ${s.swatchWall}`}
                    style={{ background: "var(--accent-wallpaper)" }}
                    initial={{ scale: 0, opacity: 0 }}
                    animate={{ scale: 1, opacity: 1 }}
                    exit={{ scale: 0, opacity: 0 }}
                    transition={m.springBouncy}
                  >
                    <span className={s.swatchDot} />
                  </motion.button>
                )}
              </AnimatePresence>
              {ACCENT_ORDER.map((id) => (
                <button
                  key={id}
                  role="radio"
                  aria-checked={!wallpaperAccent && accent === id}
                  aria-label={t.accents[id]}
                  title={t.accents[id]}
                  className={s.swatch}
                  style={{ background: `var(--accent-${id})` }}
                  onClick={() => set({ accent: id, accentFromWallpaper: false })}
                >
                  <AnimatePresence>
                    {!wallpaperAccent && accent === id && (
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

/* ---- Clear Glass ---- */

/** The glass, as a person tunes it: only the four choices that read as choices. */
function GlassSection() {
  const raw = useLayout((l) => l.settings.glass);
  const set = useLayout((l) => l.setSettings);
  const t = glassTuningOf({ glass: raw });
  const g2 = useMessages().settings.glass;
  const c = useMessages().common;
  const gpu = useSyncExternalStore(subscribeGpu, gpuStatus) === "ready";
  const changed = (Object.keys(GLASS_DEFAULTS) as (keyof GlassTuning)[]).some((k) => t[k] !== GLASS_DEFAULTS[k]);
  const put = (k: keyof GlassTuning, v: number) => set({ glass: { ...raw, [k]: v } });
  const isDark = useIsDark();
  const reset = (k: keyof GlassTuning) => put(k, GLASS_DEFAULTS[k]);
  const slider = (k: keyof GlassTuning, label: string, display: string, hint?: string, disabled?: boolean) => (
    <Slider
      label={label}
      hint={hint}
      {...GLASS_RANGES[k]}
      value={t[k]}
      display={display}
      disabled={disabled}
      onChange={(v) => put(k, v)}
      onDoubleClick={() => reset(k)}
    />
  );
  return (
    <Section
      title={g2.title}
      hint={g2.hint}
      action={
        changed && (
          <button className={s.reset} onClick={() => set({ glass: undefined })}>
            {c.reset}
          </button>
        )
      }
    >
      <div className={s.card}>
        <Segmented<"clear" | "tinted">
          id="glass-look"
          label={g2.look}
          value={t.tint > 0 ? "tinted" : "clear"}
          options={[
            ["clear", g2.clear],
            ["tinted", g2.tinted],
          ]}
          onChange={(v) => put("tint", v === "clear" ? 0 : t.tint > 0 ? t.tint : TINTED)}
        />
        {slider(
          "tint",
          g2.tint,
          t.tint === 0 ? g2.clear : percent(t.tint),
          isDark ? g2.tintHintDark : g2.tintHintLight,
        )}
        {slider("refraction", g2.refraction, percent(t.refraction), g2.refractionHint)}
        {slider("frost", g2.frost, t.frost === 0 ? g2.clear : `${number(t.frost)} px`, g2.frostHint)}
        {slider(
          "dispersion",
          g2.fringe,
          t.dispersion === 0 ? c.off : percent(t.dispersion / GLASS_RANGES.dispersion.max),
          gpu ? g2.fringeHint : g2.needsGpu,
          !gpu,
        )}
        {slider("rim", g2.rim, percent(t.rim), g2.rimHint)}
      </div>
    </Section>
  );
}

/* ---- Dock ---- */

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
  const c = useMessages().common;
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
        title={onDoubleClick ? c.doubleClickReset : undefined}
      />
      <span className={`${s.sliderValue} tnum`}>{display}</span>
    </label>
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
  const t = useMessages();
  const names: Record<string, { name: string; description: string } | undefined> = t.settings.presets.items;
  return (
    <Section
      title={t.settings.presets.title}
      hint={t.settings.presets.hint}
      action={
        undo && (
          <button
            className={s.reset}
            onClick={() => {
              restore(undo);
              setUndo(null);
            }}
          >
            {t.common.undo}
          </button>
        )
      }
    >
      <div className={s.presets} role="radiogroup" aria-label={t.settings.presets.title} onKeyDown={radioGroupKeys}>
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
            <span className={s.presetName}>{(names[p.id] ?? p).name}</span>
            <span className={s.presetText}>{(names[p.id] ?? p).description}</span>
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
  const t = useMessages().settings;
  return (
    <Section title={t.magnification} hint={t.magnificationHint}>
      <div className={s.card}>
        <Toggle label={t.magnification} on={mag.enabled} onChange={(v) => set({ magnification: { ...mag, enabled: v } })} />
        <Slider
          label={t.size}
          min={MAGNIFY_MIN}
          max={MAGNIFY_MAX}
          step={0.05}
          value={mag.size}
          display={percent(mag.size)}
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
  const t = useMessages().settings;
  return (
    <>
      <LayoutPresets />
      <Section title={t.sizePosition}>
        <div className={s.card}>
          <Segmented<BarSize>
            id="size"
            label={t.barSize}
            value={bar.size}
            options={[
              ["small", t.small],
              ["normal", t.normal],
              ["full", t.full],
            ]}
            onChange={(v) => set({ barSize: v })}
          />
          <Segmented<DockEdge>
            id="pos"
            label={t.position}
            value={settings.position ?? "bottom"}
            options={[
              ["bottom", t.bottom],
              ["top", t.top],
            ]}
            onChange={(v) => set({ position: v })}
          />
        </div>
      </Section>
      <MagnificationSection />
      <Section title={t.editing}>
        <div className={s.card}>
          <Toggle label={t.wiggle} hint={t.wiggleHint} on={settings.wiggle} onChange={(v) => set({ wiggle: v })} />
        </div>
      </Section>
    </>
  );
}

/* ---- General ---- */

/** Why the live usage failed, in plain words; `renew` when a fresh sign-in fixes it. */
function explainLiveError(err: string): { text: string; renew?: boolean } {
  const t = messages().settings.claude;
  if (/429|rate/i.test(err)) return { text: t.rateLimited };
  if (/refused|expired|401|403/i.test(err)) return { text: t.refused, renew: true };
  if (/request failed/i.test(err)) return { text: t.unreachable };
  return { text: err.charAt(0).toUpperCase() + err.slice(1) };
}

const PLAN_LABEL: Record<string, string> = { pro: "Claude Pro", max: "Claude Max", team: "Claude Team", enterprise: "Claude Enterprise", free: "Claude Free" };

/**
 * Claude, in one row: who is signed in and one button for the next step.
 * Sign in opens Claude Code (its first run signs in, a later run renews an
 * expired sign-in). Connecting asks for explicit consent first (what is read,
 * where it goes); without it Glint never opens Claude Code's credentials.
 */
function ClaudeSection() {
  const consented = useLayout((l) => (l.settings.claudeConsent ?? 0) >= CLAUDE_CONSENT_VERSION);
  const on = useLayout((l) => claudeLiveAllowed(l.settings));
  const set = useLayout((l) => l.setSettings);
  const { data } = useWidgetData("ai-usage");
  const [account, setAccount] = useState<ClaudeAccount | null>(null);
  const [waiting, setWaiting] = useState(false);
  const [asking, setAsking] = useState(false);
  const t = useMessages().settings.claude;
  const c = useMessages().common;

  // Read while Settings shows it, so signing in in Claude Code shows up here.
  useEffect(() => {
    if (!isTauri) return;
    let alive = true;
    const read = () =>
      void claude
        .account(consented)
        .then((a) => alive && setAccount(a))
        .catch(logged("claude account"));
    read();
    const t = setInterval(read, waiting ? 2000 : 8000);
    return () => {
      alive = false;
      clearInterval(t);
    };
  }, [waiting, consented]);

  // Back from Claude Code with a fresh sign-in: connect without another
  // click if the user already agreed, otherwise ask now.
  useEffect(() => {
    if (waiting && account?.signedIn && !account.expired) {
      setWaiting(false);
      if (consented) {
        set({ claudeLive: true });
        void aiUsage.setLive(true).then(() => refreshSource("ai-usage"));
      } else {
        setAsking(true);
      }
    }
  }, [waiting, account, set, consented]);

  const signIn = () => {
    setWaiting(true);
    void claude.signIn().catch((e) => {
      log.warn("claude sign-in", e);
      setWaiting(false);
    });
  };
  const allow = () => {
    setAsking(false);
    set({ claudeConsent: CLAUDE_CONSENT_VERSION, claudeLive: true });
  };
  // Disconnecting also withdraws consent: the next Connect asks again.
  const disconnect = () => set({ claudeLive: false, claudeConsent: undefined });
  const lim = data?.claude?.limits;
  const err = on ? data?.claude?.liveError : undefined;
  const pct = (v: { usedPercent: number } | null | undefined) => (v ? percent(v.usedPercent / 100) : "—");

  let title: string;
  let detail: string;
  let action: ReactNode = null;
  if (!isTauri) {
    title = "Claude";
    detail = t.worksInApp;
  } else if (!account) {
    title = "Claude";
    detail = t.looking;
  } else if (!account.installed) {
    title = t.notInstalled;
    detail = t.install;
  } else if (!account.signedIn || account.expired) {
    title = account.expired ? t.expired : t.notSignedIn;
    detail = waiting ? t.finish : account.expired ? t.openToRenew : t.signInOnce;
    action = (
      <button className={s.primary} disabled={waiting} onClick={signIn}>
        {waiting ? t.waiting : account.expired ? t.renew : t.signIn}
      </button>
    );
  } else {
    title = account.name || account.email || t.signedIn;
    const plan = PLAN_LABEL[account.plan ?? ""] ?? "Claude";
    const why = err ? explainLiveError(err) : null;
    detail = !on
      ? t.connectToShow
      : why
        ? why.text
        : lim?.source === "anthropic"
          ? fmt(t.usage, { plan, five: pct(lim.fiveHour), week: pct(lim.sevenDay) })
          : fmt(t.connecting, { plan });
    action = why?.renew ? (
      <button className={s.primary} disabled={waiting} onClick={signIn}>
        {waiting ? t.waiting : t.renew}
      </button>
    ) : on ? (
      <button className={s.secondary} onClick={disconnect}>
        {t.disconnect}
      </button>
    ) : asking ? null : (
      <button className={s.primary} onClick={() => setAsking(true)}>
        {t.connect}
      </button>
    );
  }

  return (
    <Section title="Claude" hint={t.hint}>
      <div className={s.card}>
        <div className={s.row}>
          <span className={s.account}>
            <span className={s.avatar} aria-hidden>
              {(account?.name || account?.email || "C").charAt(0).toUpperCase()}
            </span>
            <span>
              {title}
              <small className={err ? s.err : undefined}>{detail}</small>
            </span>
          </span>
          {action}
        </div>
        {asking && (
          <div className={s.consent} role="group" aria-labelledby="claude-consent-title">
            <p id="claude-consent-title" className={s.consentTitle}>
              {t.consentTitle}
            </p>
            <ul className={s.consentList}>
              <li>{rich(t.consentToken, { path: <code key="path">~/.claude/.credentials.json</code> })}</li>
              <li>{t.consentSend}</li>
              <li>{t.consentNever}</li>
              <li>{t.consentEndpoint}</li>
            </ul>
            <div className={s.consentActions}>
              <button className={s.secondary} onClick={() => setAsking(false)}>
                {c.cancel}
              </button>
              <button className={s.primary} onClick={allow}>
                {t.allow}
              </button>
            </div>
          </div>
        )}
      </div>
    </Section>
  );
}

/** Start with Windows: the per-user startup entry, as Task Manager lists it. */
function StartupRow() {
  const [on, setOn] = useState<boolean | null>(null);
  const t = useMessages().settings;
  useEffect(() => {
    void autostart.get().then(setOn).catch(() => setOn(false));
  }, []);
  return (
    <Toggle
      label={t.startup}
      hint={t.startupHint}
      on={!!on}
      onChange={(v) => {
        setOn(v);
        void autostart.set(v).then(setOn).catch(() => setOn(!v));
      }}
    />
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
  const t = useMessages().settings.updates;
  const line =
    u.status === "checking"
      ? t.checking
      : u.status === "available"
        ? fmt(t.available, { version: u.info?.version ?? "" })
        : u.status === "downloading"
          ? pct === null
            ? t.downloading
            : fmt(t.downloadingPct, { pct: percent(pct / 100) })
          : u.status === "installing"
            ? t.installing
            : u.status === "upToDate"
              ? t.upToDate
              : u.status === "error"
                ? t.failed
                : t.auto;

  return (
    <Section title={t.title}>
      <div className={s.card}>
        <div className={s.row}>
          <span>
            {fmt(t.version, { version: u.current ?? (isTauri ? "" : t.preview) })}
            <small className={u.status === "error" ? s.err : u.status === "available" ? s.accentText : undefined} title={u.error ?? undefined}>
              {line}
            </small>
          </span>
          {u.status === "available" ? (
            <button className={s.primary} onClick={() => void u.install()}>
              {t.install}
            </button>
          ) : (
            <button className={s.secondary} disabled={!isTauri || busy} onClick={() => void u.check(true)}>
              {busy ? t.checkingShort : t.checkNow}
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

/**
 * What Glint costs on this machine, measured live (app + WebView2
 * processes): numbers anyone can check before quoting them.
 */
function PerformanceSection() {
  const [stats, setStats] = useState<AppStats | null>(null);
  const [busy, setBusy] = useState(false);
  const measure = () => {
    setBusy(true);
    void appStats()
      .then(setStats)
      .catch(() => setStats(null))
      .finally(() => setBusy(false));
  };
  useEffect(measure, []);
  const mb = stats ? Math.round(stats.memoryBytes / (1024 * 1024)) : null;
  const t = useMessages().settings.perf;
  return (
    <Section title={t.title} hint={t.hint}>
      <div className={s.card}>
        <div className={s.row}>
          <span className="tnum">
            {stats?.startupMs != null ? fmt(t.onScreen, { ms: stats.startupMs }) : t.startup}
            <small>
              {stats
                ? fmt(t.line, { mb: unit(mb ?? 0, "megabyte"), cpu: percent(stats.cpuPercent / 100, 1), n: stats.processes }) + (stats.reactionMs != null ? fmt(t.hides, { ms: stats.reactionMs }) : "")
                : busy
                  ? t.measuring
                  : t.failed}
            </small>
          </span>
          <button className={s.secondary} disabled={busy} onClick={measure}>
            {busy ? t.measuring : t.measure}
          </button>
        </div>
      </div>
    </Section>
  );
}

/** Where the log file is, and what happened if the last run crashed. */
function DiagnosticsSection() {
  const crash = getLastCrash();
  const t = useMessages().settings.diag;
  return (
    <Section title={t.title} hint={t.hint}>
      <div className={s.card}>
        <div className={s.row}>
          <span>
            {t.logs}
            <small className={crash ? s.err : undefined}>{crash ? fmt(t.crashed, { crash }) : t.logsHint}</small>
          </span>
          <button className={s.secondary} onClick={() => void openLogsFolder()}>
            {t.openFolder}
          </button>
        </div>
      </div>
    </Section>
  );
}

/** Whether Alt+Space reached us, or another app (PowerToys Run…) holds it. */
function LauncherRow() {
  const [state, setState] = useState<string>("pending");
  const t = useMessages();
  useEffect(() => {
    void invoke<string>("launcher_hotkey").then(setState).catch(() => setState("taken"));
  }, []);
  return (
    <div className={s.row}>
      <span>
        {t.settings.launcher}
        <small>{state === "taken" ? t.settings.hotkeyTaken : t.settings.hotkeyHint}</small>
      </span>
      {state !== "taken" && (
        <button className={s.secondary} onClick={() => useUi.getState().set({ settingsOpen: false, launcherOpen: true })}>
          {t.common.open}
        </button>
      )}
    </div>
  );
}

/** Interface language: Windows' by default, or one picked here. */
function LanguageSection() {
  const pref = useLayout((l) => l.settings.language ?? "system");
  const set = useLayout((l) => l.setSettings);
  const t = useMessages().settings;
  const options = [
    { value: "system", label: fmt(t.languageSystem, { name: LOCALE_NAMES[getSystemLocale()] }) },
    ...LOCALES.map((l) => ({ value: l, label: LOCALE_NAMES[l] })),
  ];
  return (
    <Section title={t.language} hint={t.languageHint}>
      <div className={s.card}>
        <div className={s.row}>
          <span>{t.language}</span>
          <PopUpButton label={t.language} value={pref} options={options} onChange={(v) => set({ language: isLocale(v) ? v : "system" })} />
        </div>
      </div>
    </Section>
  );
}

function GeneralPage() {
  const settings = useLayout((l) => l.settings);
  const set = useLayout((l) => l.setSettings);
  const t = useMessages().settings;
  return (
    <>
      <LanguageSection />
      <Section title={t.behavior}>
        <div className={s.card}>
          {isTauri && <StartupRow />}
          <Toggle label={t.replaceTaskbar} hint={t.replaceTaskbarHint} on={settings.hideNativeTaskbar} onChange={(v) => set({ hideNativeTaskbar: v })} />
          <Toggle
            label={t.reserve}
            hint={settings.reserveSpace ? t.reserveOn : t.reserveOff}
            on={!!settings.reserveSpace}
            onChange={(v) => set({ reserveSpace: v })}
          />
          <Toggle label={t.follow} hint={t.followHint} on={settings.followScreen} onChange={(v) => set({ followScreen: v })} />
          {isTauri && <LauncherRow />}
        </div>
      </Section>
      <ClaudeSection />
      <ConfigSection />
      <UpdatesSection />
      {isTauri && <PerformanceSection />}
      {isTauri && <DiagnosticsSection />}
      {isTauri && (
        <button className={s.quit} onClick={() => void shell.quit()}>
          {t.quit}
        </button>
      )}
    </>
  );
}

const PAGE_VIEW: Record<PageId, () => ReactNode> = {
  appearance: AppearancePage,
  dock: DockPage,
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
    // The new page's heading is out of focus: say which page is showing.
    announce(fmt(messages().settings.pageAnnounce, { page: messages().settings.pages[p] }));
  };
  const View = PAGE_VIEW[page];
  const t = useMessages().settings;
  const el = useRef<HTMLDivElement | null>(null);
  const open = useUi((u) => u.settingsOpen);
  useDialogFocus(el, { open });

  return (
    <motion.div
      ref={(n) => {
        el.current = n;
        if (typeof ref === "function") ref(n);
        else if (ref) ref.current = n;
      }}
      role="dialog"
      aria-labelledby="settings-title"
      tabIndex={-1}
      inert={!open}
      className={s.panel}
      data-shape-radius={radii.dock}
      data-shape-live
      style={{ ...(top ? { top: offset } : { bottom: offset }), maxHeight: `calc(100vh - ${offset + 16}px)`, transformOrigin: top ? "50% 0%" : "50% 100%" }}
      initial={{ opacity: 0, y: top ? -10 : 10, scale: 0.98 }}
      animate={{ opacity: 1, y: 0, scale: 1 }}
      exit={{ opacity: 0, y: top ? -8 : 8, scale: 0.98, transition: { duration: m.duration.fast, ease: m.ease } }}
      transition={m.springGentle}
      onContextMenu={(e) => e.preventDefault()}
    >
      <GlassLayer radius={radii.dock} />

      <aside className={s.sidebar}>
        <h1 id="settings-title">{t.title}</h1>
        <nav className={s.nav} aria-label={t.nav}>
          {PAGES.map((p) => (
            <button key={p.id} className={`${s.navItem} ${page === p.id ? s.navOn : ""}`} aria-current={page === p.id ? "page" : undefined} onClick={() => go(p.id)}>
              {page === p.id && <motion.span layoutId="settings-nav-pill" className={s.navPill} transition={m.spring} />}
              {p.icon}
              <span>{t.pages[p.id]}</span>
            </button>
          ))}
        </nav>
      </aside>

      <main className={s.main}>
        <header className={s.header}>
          <h2>{t.pages[page]}</h2>
          <button className={s.close} onClick={close} aria-label={t.closeSettings}>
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
