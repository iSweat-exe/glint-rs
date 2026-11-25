import { useState, type CSSProperties } from "react";
import { DOWNLOAD, FEATURE_FILES, NAV, RELEASES } from "./data";
import { useSite } from "./i18n/react";
import { LanguageMenu } from "./LanguageMenu";
import { sendLink, type Platform } from "./hooks";
import { AppTile, DownloadIco, GlassIco, GridIco, Ico, KeyboardIco, MailIco, PlayIco, TagIco, Wordmark } from "./icons";
import { HeroDock, Scope, WidgetStrip, type StripItem } from "./real/lazy";
import { motion } from "motion/react";
import { DockArrival, HeroStage, Reveal, RevealGroup, RevealItem, ScrollWords, useSlideIn } from "./motion";

/** Stand-in for a video or image that isn't shot yet. */
export function Media({ file, caption, label, ratio, play = true, style }: { file: string; caption?: string; label: string; ratio?: string; play?: boolean; style?: CSSProperties }) {
  return (
    <div className="od-media" role="img" aria-label={label} style={{ aspectRatio: ratio, ...style }}>
      {play && <PlayIco />}
      <span className="od-media-file">{file}</span>
      {caption && <span className="od-media-cap">{caption}</span>}
    </div>
  );
}

/* ───────── Nav ───────── */

export function Nav({ mobile }: { mobile: boolean }) {
  const [open, setOpen] = useState(false);
  const close = () => setOpen(false);
  const { t } = useSite();
  return (
    <header className="od-header">
      <nav aria-label={t.nav.main} className="od-wrap od-nav">
        <a href="#top" className="od-logo" onClick={close}>
          <AppTile size={30} radius={9} spark={16} />
          <span className="od-sr">Glint</span>
          <Wordmark />
        </a>
        <div className="od-navlinks">
          {NAV.map((n) => (
            <a key={n.href} href={n.href}>
              {t.nav[n.key]}
            </a>
          ))}
        </div>
        <div className="od-navright">
          <LanguageMenu page="index" />
          <a href="#pricing" onClick={close}>
            {t.nav.getPro}
          </a>
          {/* Shown on Windows only, by CSS (html.not-win), so the prerendered HTML fits every visitor. */}
          <span className="od-v od-v-win">
            <a className="od-btn od-btn-sm" href={DOWNLOAD}>
              {t.nav.download}
            </a>
          </span>
          <button type="button" className="od-burger" aria-expanded={open} aria-controls="od-menu" aria-label={open ? t.nav.closeMenu : t.nav.openMenu} onClick={() => setOpen(!open)}>
            <Ico size={22}>{open ? <path d="M6 6l12 12M18 6L6 18" /> : <path d="M4 8h16M4 16h16" />}</Ico>
          </button>
        </div>
      </nav>
      {mobile && open && (
        <div id="od-menu" className="od-menu">
          <ul>
            {NAV.map((n) => (
              <li key={n.href}>
                <a href={n.href} onClick={close}>
                  {t.nav[n.key]}
                </a>
              </li>
            ))}
            <li>
              <a href={RELEASES}>{t.nav.releaseNotes}</a>
            </li>
          </ul>
        </div>
      )}
    </header>
  );
}

/* ───────── Hero ───────── */

/**
 * Above the fold everything is decided in CSS, not in React: every variant
 * (Windows or not, desktop or phone) is in the prerendered HTML and the right
 * one shows before the first paint (.od-v-* in landing.css, html.not-win set
 * in index.html). React hydrates it as is, so the largest paint never moves.
 */
export function Hero({ platform }: { platform: Platform }) {
  const { t, f } = useSite();
  const h = t.hero;
  const proLink = (
    <a href="#pricing" className="od-link-cta">
      {f(h.getProFor)} <span aria-hidden="true">›</span>
    </a>
  );
  return (
    <section aria-labelledby="hero-title" className="od-white od-hero">
      <div className="od-wrap od-center">
        <AppTile size={88} radius={24} spark={44} className="od-appicon od-in" label={h.appIcon} />
        <p className="od-hero-kicker od-in">{h.kicker}</p>
        <h1 id="hero-title" className="od-h1 od-in od-in2">
          {h.title}
        </h1>
        <p className="od-hero-sub od-in od-in3">{h.sub}</p>

        <div className="od-hero-cta od-in od-in4">
          <div className="od-v od-v-win">
            <div className="od-v od-v-d">
              <div className="od-row-cta">
                <a className="od-btn" href={DOWNLOAD}>
                  <DownloadIco /> {h.downloadFree}
                </a>
                {proLink}
              </div>
            </div>
            <div className="od-v od-v-m">
              <a className="od-btn od-btn-block-m" href={DOWNLOAD}>
                <DownloadIco /> {h.downloadFree}
              </a>
            </div>
            <p className="od-fine">{f(h.version)}</p>
            <div className="od-v od-v-m">{proLink}</div>
          </div>
          <div className="od-v od-v-other">
            <div className="od-v od-v-d">
              <div style={{ display: "flex", flexDirection: "column", alignItems: "center", gap: 16 }}>
                <p style={{ margin: 0, fontSize: 21, fontWeight: 600, letterSpacing: "-0.015em" }}>{h.available}</p>
                <p style={{ margin: 0, maxWidth: "36ch", fontSize: 15, lineHeight: 1.45, color: "#6E6E73" }}>{h.notOnWindows}</p>
                <button className="od-btn" type="button" onClick={sendLink}>
                  <MailIco /> {h.sendLink}
                </button>
                {proLink}
              </div>
            </div>
            <div className="od-v od-v-m">
              <div className="od-elsewhere">
                <p style={{ margin: 0, fontSize: 17, fontWeight: 600, letterSpacing: "-0.01em" }}>{h.available}</p>
                <p style={{ margin: 0, fontSize: 14, lineHeight: 1.45, color: "#6E6E73" }}>{h.sendYourself}</p>
                <button className="od-btn od-btn-block-m" type="button" onClick={sendLink}>
                  <MailIco /> {h.sendLink}
                </button>
              </div>
              {proLink}
            </div>
          </div>
          <p className="od-fine">{f(h.fine)}</p>
          {platform.isWin10 && <p className="od-fine">{h.win10}</p>}
        </div>

        <HeroStage className="od-stage" label={h.stage}>
          <div className="od-win">
            <div className="od-win-bar">
              <span style={{ width: 10, height: 1.5, background: "#8E8E93", display: "block" }} />
              <span style={{ width: 9, height: 9, border: "1.5px solid #8E8E93", display: "block" }} />
              <span
                style={{
                  width: 10,
                  height: 10,
                  display: "block",
                  background:
                    "linear-gradient(45deg, transparent 44%, #8E8E93 44%, #8E8E93 56%, transparent 56%), linear-gradient(-45deg, transparent 44%, #8E8E93 44%, #8E8E93 56%, transparent 56%)",
                }}
              />
            </div>
            <div className="od-win-body">
              <span style={{ width: "52%" }} />
              <span style={{ width: "84%" }} />
              <span style={{ width: "76%" }} />
              <span className="od-hide-m" style={{ width: "62%" }} />
            </div>
          </div>
          <DockArrival>
            <HeroDock />
          </DockArrival>
        </HeroStage>

        <RevealGroup className="od-highlights" amount={0.4}>
          {[
            { href: "#glass", ico: <GlassIco /> },
            { href: "#widgets", ico: <GridIco /> },
            { href: "#launcher", ico: <KeyboardIco /> },
            { href: "#pricing", ico: <TagIco /> },
          ].map((x, i) => (
            <RevealItem key={x.href} y={16}>
              <a className="od-hl" href={x.href}>
                <Ico size={30}>{x.ico}</Ico>
                <b>{h.highlights[i]?.t}</b>
                <small>{f(h.highlights[i]?.s ?? "")}</small>
              </a>
            </RevealItem>
          ))}
        </RevealGroup>
      </div>
    </section>
  );
}

/* ───────── Clear Glass ───────── */

/** Icons of the three steps, in the order of `glass.steps` in the dictionary. */
const STEP_ICONS = [
  {
    ico: (
      <>
        <rect x="3" y="4" width="18" height="12" rx="2" />
        <path d="M8 20h8M12 16v4" />
        <path d="M7 12l3-3 2 2 3-3 2 2" />
      </>
    ),
  },
  {
    ico: (
      <>
        <path d="M3 12h4" />
        <path d="M7 12c3-4 7-4 10 0c-3 4-7 4-10 0z" />
        <path d="M17 12l4-3M17 12h4M17 12l4 3" />
      </>
    ),
  },
  {
    ico: (
      <>
        <circle cx="12" cy="12" r="4" />
        <path d="M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4" />
      </>
    ),
  },
];

export function Glass() {
  const { t, f } = useSite();
  const g = t.glass;
  const steps = STEP_ICONS.map((s, i) => ({ ...s, title: g.steps[i]?.title ?? "", text: g.steps[i]?.text ?? "" }));
  return (
    <section id="glass" aria-labelledby="glass-title" className="od-dark od-sec">
      <div className="od-wrap">
        <Reveal>
          <p className="od-eyebrow">{g.eyebrow}</p>
          <h2 id="glass-title" className="od-h2" style={{ maxWidth: "14ch" }}>
            {g.title}
          </h2>
        </Reveal>
        <ScrollWords
          className="od-lead od-lead-light"
          style={{ maxWidth: "40ch" }}
          text={g.lead}
        />
        <Reveal amount={0.2}>
          <Media
            file="glass-refraction.mp4"
            caption={g.caption}
            label={f(t.media.placeholder, { file: "glass-refraction.mp4", alt: g.mediaAlt })}
            ratio="16 / 9"
            style={{ marginTop: "clamp(32px, 6vw, 72px)" }}
          />
        </Reveal>
        <Reveal>
          <h3 className="od-h3" style={{ marginTop: "clamp(56px, 8vw, 96px)", fontSize: "clamp(26px, 3.4vw, 40px)" }}>
            {g.how}
          </h3>
        </Reveal>
        <RevealGroup stagger={0.12}>
        <ol className="od-steps">
          {steps.map((s, i) => (
            <li key={s.title} style={{ display: "contents" }}>
              {i > 0 && (
                <span className="od-arrow" aria-hidden="true">
                  <Ico size={22}>
                    <path d="M5 12h14M13 6l6 6-6 6" />
                  </Ico>
                </span>
              )}
              <RevealItem className="od-step">
                <Ico size={36} className="od-step-ico">
                  {s.ico}
                </Ico>
                <p className="od-step-title">{s.title}</p>
                <p className="od-step-text">{s.text}</p>
              </RevealItem>
            </li>
          ))}
        </ol>
        </RevealGroup>
      </div>
    </section>
  );
}

/* ───────── Widgets ───────── */

// The real widgets (src/widgets), in their gallery previews.
const SHOWCASE_A: StripItem[] = [{ id: "clock-weather", size: "medium" }, { id: "now-playing", size: "large" }, { id: "claude-usage", size: "large" }];
const SHOWCASE_B: StripItem[] = [{ id: "weather-hourly", size: "large" }, { id: "crypto", size: "large" }, { id: "osu-profile", size: "medium" }];

// Running for real in the visitor's browser.
// Labels: `widgets.live` in the dictionary, same order.
const LIVE: StripItem[] = [
  { id: "clock-weather", size: "medium" },
  { id: "day-progress", size: "medium" },
  { id: "pomodoro", size: "large" },
  { id: "timer", size: "large" },
];
export function Widgets({ mobile }: { mobile: boolean }) {
  const slide = useSlideIn();
  const { t, f } = useSite();
  const w = t.widgets;
  const groups = w.groups.map((g) => ({ title: g.title, items: g.items.map((n) => (n.startsWith("*") ? { name: n.slice(1), pro: true } : { name: n, pro: false })) }));
  return (
    <section id="widgets" aria-labelledby="widgets-title" className="od-grey od-sec">
      <div className="od-wrap">
        <Reveal className="od-center od-center-m">
          <p className="od-eyebrow">{w.eyebrow}</p>
          <h2 id="widgets-title" className="od-h2" style={{ maxWidth: mobile ? undefined : "15ch" }}>
            {w.title}
          </h2>
          <p className="od-lead" style={{ maxWidth: "42ch" }}>
            {w.lead}
          </p>
        </Reveal>

        <Scope className="gk-wall od-showcase od-scroll" style={{ marginTop: mobile ? 32 : "clamp(48px, 6vw, 72px)" }}>
          <div className="od-showcase-row" ref={slide.ref}>
            <motion.div style={{ x: slide.left, opacity: slide.fade }}>
              <WidgetStrip prefix="row1" items={SHOWCASE_A} />
            </motion.div>
            <motion.div style={{ x: slide.right, opacity: slide.fade }}>
              <WidgetStrip prefix="row2" items={SHOWCASE_B} />
            </motion.div>
          </div>
        </Scope>
        <ul aria-label={w.shown} className="od-chips" style={mobile ? { gap: "4px 14px", fontSize: 13 } : undefined}>
          {w.chips.map((c) => (
            <li key={c}>{c}</li>
          ))}
        </ul>

        <div className="od-split" style={{ marginTop: mobile ? 56 : "clamp(80px, 10vw, 128px)", gap: mobile ? 20 : undefined }}>
          <Reveal style={{ flex: "1 1 300px", minWidth: 0 }}>
            <h3 className="od-h3" style={{ fontSize: mobile ? 28 : "clamp(32px, 4vw, 48px)", lineHeight: 1.08, letterSpacing: "-0.035em" }}>
              {w.panelTitle}
            </h3>
            <p style={{ margin: mobile ? "12px 0 0" : "18px 0 0", maxWidth: "36ch", fontSize: mobile ? 17 : 19, lineHeight: 1.5, color: "#6E6E73" }}>
              {mobile ? w.panelText : w.panelTextLong}
            </p>
          </Reveal>
          <Reveal delay={0.1} amount={0.2} style={{ flex: "1.6 1 460px", minWidth: 0 }}>
            <Media
              file="panel-open.mp4"
              caption={mobile ? t.media.loop : t.media.loopPoster}
              label={f(t.media.placeholder, { file: "panel-open.mp4", alt: w.panelAlt })}
              ratio="16 / 10"
            />
          </Reveal>
        </div>

        <div style={{ marginTop: mobile ? 56 : "clamp(80px, 10vw, 128px)" }}>
          <div style={{ display: "flex", flexWrap: "wrap", alignItems: "baseline", justifyContent: "space-between", gap: "8px 24px" }}>
            <h3 className="od-h3">{w.liveTitle}</h3>
            <p style={{ margin: 0, fontSize: 15, color: "#6E6E73" }}>{mobile ? w.liveMobile : w.liveDesktop}</p>
          </div>
          <RevealGroup className="od-scroll od-cards" stagger={0.09}>
            {LIVE.map((item, i) => (
              <RevealItem className="od-live" key={item.id} y={40}>
                <span className="od-card-label">{w.live[i]}</span>
                <Scope className="gk-wall od-live-wall">
                  <WidgetStrip prefix="live" items={[item]} live bare zoom={mobile ? 1.15 : 1.34} />
                </Scope>
              </RevealItem>
            ))}
          </RevealGroup>
        </div>

        <div className="od-dir">
          <h3 className="od-h3">{w.moreTitle}</h3>
          <p style={{ margin: "14px 0 0", maxWidth: "56ch", fontSize: mobile ? 15 : 17, lineHeight: 1.5, color: "#6E6E73" }}>
            {mobile ? w.moreText : w.moreTextLong}
          </p>
          {mobile ? (
            <div className="od-acc-group" style={{ marginTop: 20 }}>
              {groups.map((g) => (
                <details key={g.title} className="od-faq">
                  <summary>
                    <span>
                      {g.title} <span style={{ fontWeight: 500, color: "#6E6E73" }}>· {g.items.length}</span>
                    </span>
                    <span className="od-plus" aria-hidden="true" />
                  </summary>
                  <ul className="od-dir-list" style={{ margin: "0 0 18px", gap: 8, fontSize: 15 }}>
                    {g.items.map((it) => (
                      <li key={it.name}>
                        <span>{it.name}</span>
                        {it.pro && <span className="od-pro">{w.pro}</span>}
                      </li>
                    ))}
                  </ul>
                </details>
              ))}
            </div>
          ) : (
            <div className="od-dir-grid">
              {groups.map((g) => (
                <div key={g.title}>
                  <p className="od-dir-title">{g.title}</p>
                  <ul className="od-dir-list">
                    {g.items.map((it) => (
                      <li key={it.name}>
                        <span>{it.name}</span>
                        {it.pro && <span className="od-pro">{w.pro}</span>}
                      </li>
                    ))}
                  </ul>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </section>
  );
}

/* ───────── Behavior ───────── */

export function Behavior({ mobile }: { mobile: boolean }) {
  const [active, setActive] = useState(0);
  const { t, f } = useSite();
  const b = t.behavior;
  const features = b.features.map((x, i) => ({ ...x, file: FEATURE_FILES[i] ?? "" }));
  const cur = features[active] ?? features[0]!;
  return (
    <section id="behavior" aria-labelledby="behavior-title" className="od-dark od-sec">
      <div className="od-wrap">
        <Reveal>
          <p className="od-eyebrow">{b.eyebrow}</p>
          <h2 id="behavior-title" className="od-h2" style={{ maxWidth: "14ch" }}>
            {b.title}
          </h2>
          <p className="od-lead" style={{ maxWidth: "40ch" }}>
            {b.lead}
          </p>
        </Reveal>

        {mobile ? (
          <div className="od-tabs" style={{ marginTop: 32 }}>
            {features.map((feat, i) => {
              const on = i === active;
              return (
                <div key={feat.title}>
                  <button className="od-tab" type="button" aria-expanded={on} onClick={() => setActive(i)}>
                    <span className="od-tab-title">
                      {feat.title}
                      <span aria-hidden="true" style={{ fontSize: 20, fontWeight: 300, color: "#86868B" }}>
                        {on ? "−" : "+"}
                      </span>
                    </span>
                  </button>
                  {on && (
                    <div style={{ padding: "0 0 22px" }}>
                      <p style={{ margin: 0, fontSize: 16, lineHeight: 1.5, color: "#A1A1A6" }}>{feat.text}</p>
                      <Media file={feat.file} label={f(t.media.placeholder, { file: feat.file, alt: feat.alt })} ratio="16 / 10" style={{ marginTop: 16 }} />
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        ) : (
          <div style={{ marginTop: "clamp(48px, 6vw, 72px)", display: "flex", flexWrap: "wrap", alignItems: "flex-start", gap: "40px 64px" }}>
            <div role="tablist" aria-label={b.tabs} className="od-tabs">
              {features.map((f, i) => {
                const on = i === active;
                return (
                  <button key={f.title} className="od-tab" type="button" role="tab" aria-selected={on} onClick={() => setActive(i)}>
                    <span className="od-tab-title">{f.title}</span>
                    {on && (
                      <motion.span
                        className="od-tab-text"
                        initial={{ opacity: 0, y: -6 }}
                        animate={{ opacity: 1, y: 0 }}
                        transition={{ type: "spring", bounce: 0, visualDuration: 0.35 }}
                      >
                        {f.text}
                      </motion.span>
                    )}
                  </button>
                );
              })}
            </div>
            <Reveal delay={0.1} amount={0.2} style={{ flex: "1.7 1 480px", minWidth: 0 }}>
              {/* A soft cross-fade between behaviors, never a hard cut. */}
              <motion.div key={cur.file} initial={{ opacity: 0, scale: 0.98 }} animate={{ opacity: 1, scale: 1 }} transition={{ type: "spring", bounce: 0, visualDuration: 0.45 }}>
                <Media file={cur.file} caption={t.media.loopPoster} label={f(t.media.placeholder, { file: cur.file, alt: cur.alt })} ratio="16 / 10" />
              </motion.div>
            </Reveal>
          </div>
        )}

        <ul className="od-perks">
          {[
            {
              ico: (
                <>
                  <rect x="4" y="4" width="16" height="12" rx="3" />
                  <circle cx="12" cy="20" r="1.2" />
                </>
              ),
            },
            { ico: <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /> },
            { ico: <path d="M12 4v16M7 9l5-5 5 5M7 15l5 5 5-5" /> },
          ].map((x, i) => ({ ...x, b: b.perks[i]?.b ?? "", s: b.perks[i]?.s ?? "" })).map((p) => (
            <li key={p.b}>
              <Ico size={mobile ? 24 : 26} style={{ flex: "none", color: "#F4F5F9" }}>
                {p.ico}
              </Ico>
              <div>
                <b>{p.b}</b>
                {mobile ? " " : null}
                <span>{p.s}</span>
              </div>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}
