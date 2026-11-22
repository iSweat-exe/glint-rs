import { CHECKOUT, DOWNLOAD, ISSUES, LOOK_ITEMS, PLAN_FREE, RELEASES, STYLES } from "./data";
import { useSite } from "./i18n/react";
import { sendLink, type Platform } from "./hooks";
import { AppTile, Check, DownloadIco, Ico, Spark, TagIco } from "./icons";
import { Media } from "./Top";
import { motion } from "motion/react";
import { Reveal, RevealGroup, RevealItem, usePressKeys } from "./motion";
import { RealLauncher, Scope, WidgetStrip } from "./real/lazy";
import { setLook, useLook } from "./look";
import { ACCENT_ORDER, accents, dockStyles } from "../../src/styles/tokens";

/* ───────── Launcher ───────── */

export function Launcher({ mobile }: { mobile: boolean }) {
  const keys = usePressKeys();
  const { t, f } = useSite();
  const l = t.launcher;
  return (
    <section id="launcher" aria-labelledby="launcher-title" className="od-white od-sec">
      <div className="od-wrap">
        <div className="od-center">
          <div aria-label={l.keys} role="img" className="od-keys" ref={keys}>
            <kbd className="od-key od-key-alt" data-key="alt">
              {l.alt}
            </kbd>
            <span aria-hidden="true" style={{ fontSize: mobile ? 24 : 28, fontWeight: 300, color: "#86868B" }}>
              +
            </span>
            <kbd className="od-key od-key-space" data-key="space">
              {l.space}
            </kbd>
          </div>
          <Reveal className="od-center">
            <h2 id="launcher-title" className="od-h2" style={{ maxWidth: "13ch" }}>
              {l.title}
            </h2>
            <p className="od-lead" style={{ maxWidth: "40ch" }}>
              {mobile ? l.lead : l.leadLong}
            </p>
          </Reveal>
        </div>

        <div style={{ marginTop: mobile ? 36 : "clamp(48px, 6vw, 72px)", display: "flex", flexWrap: "wrap", alignItems: "stretch", gap: mobile ? 16 : 24 }}>
          <div style={{ flex: "1 1 340px", minWidth: 0, display: "flex", flexDirection: "column", gap: mobile ? 12 : 14 }}>
            <p style={{ margin: 0, fontSize: 15, fontWeight: 600 }}>{l.tryIt}</p>
            {/* Opens like the real launcher: a slight scale up from where it sits, no slide. */}
            <motion.div
              style={{ flex: 1, display: "flex", flexDirection: "column" }}
              initial={{ opacity: 0, scale: 0.94 }}
              whileInView={{ opacity: 1, scale: 1 }}
              viewport={{ once: true, amount: 0.4 }}
              transition={{ type: "spring", bounce: 0, visualDuration: 0.5, delay: 0.1 }}
            >
              <RealLauncher />
            </motion.div>
          </div>
          <Media
            file="launcher.mp4"
            caption={mobile ? t.media.loop : l.caption}
            label={f(t.media.placeholder, { file: "launcher.mp4", alt: l.mediaAlt })}
            ratio={mobile ? "16 / 10" : undefined}
            style={{ flex: "1.6 1 460px", minWidth: 0, minHeight: mobile ? undefined : 320 }}
          />
        </div>
      </div>
    </section>
  );
}

/* ───────── Personalize ───────── */

export function Personalize({ mobile }: { mobile: boolean }) {
  const look = useLook();
  const forced = dockStyles[look.style].theme !== null;
  const light = look.theme === "light";
  const bg = light ? "#F4F5F9" : "#16264F";
  const fg = light ? "#0D1B3E" : "#F4F5F9";
  const sub = light ? "#5E5E63" : "#A1A1A6";
  const accentHex = accents[look.accent][look.theme];
  const { t, f } = useSite();
  const p = t.personalize;
  const segOn = (on: boolean, isLightBtn: boolean) =>
    on ? { background: isLightBtn ? "#FFFFFF" : "#34467A", boxShadow: isLightBtn ? "0 1px 3px rgba(0,0,0,0.12)" : "0 1px 3px rgba(0,0,0,0.4)" } : undefined;

  return (
    <section id="personalize" aria-labelledby="personalize-title" className="od-dark od-sec">
      <div className="od-wrap">
        <Reveal className="od-center od-center-m">
          <p className="od-eyebrow">{p.eyebrow}</p>
          <h2 id="personalize-title" className="od-h2" style={{ maxWidth: "13ch" }}>
            {p.title}
          </h2>
          <p className="od-lead" style={{ maxWidth: "44ch" }}>
            {mobile ? p.lead : p.leadLong}
          </p>
        </Reveal>

        <div className="od-pstage" style={{ background: bg, color: fg, marginTop: mobile ? 32 : undefined }}>
          <div className="od-pbar">
            <div role="group" aria-label={p.appearance} className="od-seg" style={{ background: light ? "#E3E3E8" : "#22325C", opacity: forced ? 0.5 : 1 }}>
              <button type="button" aria-pressed={light} disabled={forced} onClick={() => setLook({ theme: "light" })} style={segOn(light, true)}>
                {p.light}
              </button>
              <button type="button" aria-pressed={!light} disabled={forced} onClick={() => setLook({ theme: "dark" })} style={segOn(!light, false)}>
                {p.dark}
              </button>
            </div>
            <div className="od-accent-wrap" style={{ display: "flex", alignItems: "center", gap: 14, flexWrap: "wrap" }}>
              <span style={{ fontSize: mobile ? 13 : 14, fontWeight: 500, color: sub }}>{f(p.accent, { name: p.accents[look.accent] })}</span>
              <div role="group" aria-label={p.accentColor} className="od-accents">
                {ACCENT_ORDER.map((id) => {
                  const hex = accents[id][look.theme];
                  const on = id === look.accent;
                  return (
                    <button key={id} className="od-swatch" type="button" aria-label={p.accents[id]} aria-pressed={on} onClick={() => setLook({ accent: id })}>
                      <span style={{ background: hex, boxShadow: on ? `0 0 0 2px ${bg}, 0 0 0 4px ${hex}` : "none" }} />
                    </button>
                  );
                })}
              </div>
            </div>
          </div>

          {/* The real dock widgets, drawn in the chosen style, theme and accent. */}
          <Scope className={"gk-wall od-pwall od-scroll" + (light ? " gk-wall-warm" : "")}>
            <WidgetStrip prefix="look" live items={LOOK_ITEMS} zoom={mobile ? 0.8 : 1.15} />
          </Scope>

          <div className="od-styles" role="group" aria-label={p.dockStyles}>
            {STYLES.map((st) => {
              const on = st.id === look.style;
              return (
                <button
                  key={st.id}
                  className="od-style od-style-real"
                  type="button"
                  aria-pressed={on}
                  onClick={() => setLook({ style: st.id })}
                  style={{ boxShadow: on ? `0 0 0 2px ${accentHex}` : `inset 0 0 0 1px ${light ? "rgba(0,0,0,0.12)" : "rgba(255,255,255,0.16)"}` }}
                >
                  <span className="od-style-name">
                    {p.styles[st.id].name}
                    {st.pro && (
                      <span className="od-pro" style={{ background: fg, color: bg }}>
                        {t.widgets.pro}
                      </span>
                    )}
                  </span>
                  <span className="od-style-desc" style={{ color: sub }}>
                    {p.styles[st.id].desc}
                  </span>
                </button>
              );
            })}
          </div>
          <p className="od-pstage-note" style={{ margin: "14px 0 0", fontSize: 13, color: sub }}>
            {p.note}
          </p>
        </div>

        <div className="od-three">
          {p.three.map((x) => (
            <div key={x.t}>
              <h3>{x.t}</h3>
              <p className="od-muted">{x.d}</p>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}

/* ───────── Pricing ───────── */

/** Shown next to the buy buttons, as EU consumer law asks: total price, terms, withdrawal. */
function BuyNote() {
  const { t, r } = useSite();
  const p = t.pricing;
  return (
    <p className="od-buy-note">
      {r(p.buyNote, {
        terms: (
          <a key="terms" href="legal.html#terms">
            {p.termsLink}
          </a>
        ),
        refunds: (
          <a key="refunds" href="legal.html#withdrawal">
            {p.refundsLink}
          </a>
        ),
      })}
    </p>
  );
}

function Dash() {
  const { t } = useSite();
  return <span aria-label={t.pricing.notIncluded} role="img" className="od-dash" />;
}

export function Pricing({ mobile, platform }: { mobile: boolean; platform: Platform }) {
  const { t, f } = useSite();
  const p = t.pricing;
  const plan = p.plan.map((row, i) => ({ ...row, free: PLAN_FREE[i] ?? false }));
  return (
    <section id="pricing" aria-labelledby="pricing-title" className="od-white od-sec">
      <div className="od-wrap">
        <Reveal className="od-center od-center-m">
          <p className="od-eyebrow">{p.eyebrow}</p>
          <h2 id="pricing-title" className="od-h2" style={{ maxWidth: "13ch" }}>
            {p.title}
          </h2>
          <p className="od-lead" style={{ maxWidth: "42ch" }}>
            {f(mobile ? p.lead : p.leadLong)}
          </p>
        </Reveal>

        {mobile ? (
          <>
            <Reveal className="od-plans" y={24}>
              <div className="od-plan">
                <p style={{ fontSize: 17, fontWeight: 600 }}>{p.free}</p>
                <p style={{ marginTop: 6, fontSize: 34, lineHeight: 1, fontWeight: 700, letterSpacing: "-0.04em" }}>{p.zero}</p>
                <p style={{ marginTop: 6, fontSize: 12, color: "#6E6E73" }}>{p.forever}</p>
              </div>
              <div className="od-plan od-plan-pro">
                <p style={{ fontSize: 17, fontWeight: 600 }}>{p.pro}</p>
                <p style={{ marginTop: 6, fontSize: 34, lineHeight: 1, fontWeight: 700, letterSpacing: "-0.04em" }}>{f("{price}")}</p>
                <p style={{ marginTop: 6, fontSize: 12, color: "#A1A1A6" }}>{p.onceForLife}</p>
              </div>
            </Reveal>
            <table className="od-mtable">
              <caption className="od-sr">{p.caption}</caption>
              <thead>
                <tr>
                  <th scope="col">{p.feature}</th>
                  <th scope="col">{p.free}</th>
                  <th scope="col">{p.pro}</th>
                </tr>
              </thead>
              <tbody>
                {plan.map((r) => (
                  <tr key={r.feature}>
                    <th scope="row">
                      {r.feature}
                      {r.note && <span className="od-note">{r.note}</span>}
                    </th>
                    <td>{r.free ? <Check color="#0D1B3E" size={20} /> : <Dash />}</td>
                    <td>
                      <Check color="#2A5BDF" size={20} />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
            <div style={{ marginTop: 24, display: "flex", flexDirection: "column", gap: 10 }}>
              <a className="od-btn od-btn-block-m" href={CHECKOUT}>
                {f(p.getProFor)}
              </a>
              {platform.isWin ? (
                <a className="od-btn od-btn-navy od-btn-block-m" href={DOWNLOAD}>
                  {p.downloadFree}
                </a>
              ) : (
                <p style={{ margin: 0, fontSize: 13, lineHeight: 1.5, textAlign: "center", color: "#6E6E73" }}>
                  {p.buyFromPhone}
                </p>
              )}
              <BuyNote />
            </div>
          </>
        ) : (
          <>
            <Reveal className="od-table-wrap" amount={0.15}>
              <table className="od-table">
                <caption className="od-sr">{p.caption}</caption>
                <thead>
                  <tr>
                    <th scope="col">{p.compare}</th>
                    <th scope="col" style={{ width: "26%" }}>
                      <span className="od-plan-name">{p.free}</span>
                      <span className="od-plan-price">{p.zero}</span>
                      <span className="od-plan-sub">{p.forever}</span>
                      <a className="od-btn od-btn-sm od-btn-navy" href={DOWNLOAD} style={{ marginTop: 18 }}>
                        {p.downloadFree}
                      </a>
                    </th>
                    <th scope="col" style={{ width: "26%" }}>
                      <span className="od-plan-name">
                        {p.pro} <span className="od-pro">{p.lifetime}</span>
                      </span>
                      <span className="od-plan-price">{f("{price}")}</span>
                      <span className="od-plan-sub">{p.noSub}</span>
                      <a className="od-btn od-btn-sm" href={CHECKOUT} style={{ marginTop: 18 }}>
                        {p.getPro}
                      </a>
                    </th>
                  </tr>
                </thead>
                <tbody>
                  {plan.map((r) => (
                    <tr key={r.feature}>
                      <th scope="row">
                        {r.feature}
                        {r.note && <span className="od-note">{r.note}</span>}
                      </th>
                      <td>{r.free ? <Check color="#0D1B3E" /> : <Dash />}</td>
                      <td>
                        <Check color="#2A5BDF" />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </Reveal>
            <BuyNote />
          </>
        )}

        <h3 className="od-h3" style={{ marginTop: mobile ? 56 : "clamp(80px, 10vw, 120px)", fontSize: mobile ? 26 : undefined }}>
          {p.howTitle}
        </h3>
        <RevealGroup stagger={0.1}>
        <ol className="od-howto">
          {p.how.map((x, i) => (
            <RevealItem as="li" key={x.t}>
              <span className="od-howto-n">{i + 1}</span>
              <div>
                <h4>{x.t}</h4>
                <p>{f(x.d)}</p>
              </div>
            </RevealItem>
          ))}
        </ol>
        </RevealGroup>
      </div>
    </section>
  );
}

/* ───────── Light & reversible ───────── */

export function Trust() {
  const { t, f } = useSite();
  return (
    <section aria-labelledby="trust-title" className="od-grey od-sec-sm">
      <div className="od-wrap">
        <h2 id="trust-title" className="od-h2-sm" style={{ maxWidth: "16ch" }}>
          {t.trust.title}
        </h2>
        <RevealGroup stagger={0.1}>
        <ul className="od-trust">
          {[
            { ico: <TagIco /> },
            {
              ico: (
                <>
                  <path d="M20 11a8 8 0 0 0-14.3-4.9L4 8" />
                  <path d="M4 4v4h4" />
                  <path d="M4 13a8 8 0 0 0 14.3 4.9L20 16" />
                  <path d="M20 20v-4h-4" />
                </>
              ),
            },
            {
              ico: (
                <>
                  <path d="M9 14L4 9l5-5" />
                  <path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11" />
                </>
              ),
            },
          ].map((x, i) => ({ ...x, t: t.trust.items[i]?.t ?? "", d: f(t.trust.items[i]?.d ?? "") })).map((x) => (
            <RevealItem as="li" key={x.t}>
              <Ico size={32} style={{ color: "#0D1B3E" }}>
                {x.ico}
              </Ico>
              <div>
                <h3>{x.t}</h3>
                <p>{x.d}</p>
              </div>
            </RevealItem>
          ))}
        </ul>
        </RevealGroup>
      </div>
    </section>
  );
}

/* ───────── FAQ ───────── */

export function FaqSection({ mobile }: { mobile: boolean }) {
  const { t, f, r } = useSite();
  const q = t.faq;
  const github = (label: string) => (
    <a key="github" href={ISSUES}>
      {label}
    </a>
  );
  return (
    <section id="faq" aria-labelledby="faq-title" className="od-white od-sec-sm">
      <div className="od-wrap" style={{ display: "flex", flexWrap: "wrap", gap: mobile ? 24 : "32px 64px" }}>
        <div style={{ flex: "1 1 280px", minWidth: 0 }}>
          <h2 id="faq-title" className="od-h2-sm">
            {q.title}
          </h2>
          {!mobile && (
            <p style={{ margin: "18px 0 0", maxWidth: "28ch", fontSize: 17, lineHeight: 1.5, color: "#6E6E73" }}>
              {r(q.else, { github: github(q.askGithub) })}
            </p>
          )}
        </div>
        <div className="od-acc-group" style={{ flex: "2 1 520px", minWidth: 0 }}>
          {q.items.filter((x) => mobile || !x.mobileOnly).map((x) => (
            <details key={x.q} className="od-faq">
              <summary>
                {x.q}
                <span className="od-plus" aria-hidden="true" />
              </summary>
              <p>{f(x.a)}</p>
            </details>
          ))}
          <details className="od-faq">
            <summary>
              {q.bugQ}
              <span className="od-plus" aria-hidden="true" />
            </summary>
            <p>{r(q.bugA, { github: github("GitHub") })}</p>
          </details>
        </div>
      </div>
    </section>
  );
}

/* ───────── Final CTA ───────── */

export function Cta({ mobile, platform }: { mobile: boolean; platform: Platform }) {
  const { t, f } = useSite();
  const c = t.cta;
  return (
    <section aria-labelledby="cta-title" className="od-dark od-cta">
      <Reveal className="od-wrap od-center">
        <span role="img" aria-label={t.hero.appIcon} className="od-cta-icon">
          <Spark size={48} />
        </span>
        <h2 id="cta-title" className="od-h2" style={{ maxWidth: "13ch" }}>
          {c.title}
        </h2>
        <p className="od-lead" style={{ marginTop: mobile ? 18 : 24, maxWidth: "38ch" }}>
          {f(mobile ? c.lead : c.leadLong)}
        </p>
        <div style={{ marginTop: mobile ? 28 : 36, display: "flex", flexDirection: "column", alignItems: mobile ? "stretch" : "center", gap: mobile ? 12 : 14, width: mobile ? "100%" : undefined }}>
          <div className={mobile ? undefined : "od-row-cta"} style={mobile ? { display: "flex", flexDirection: "column", gap: 12 } : undefined}>
            {platform.isWin ? (
              <a className="od-btn od-btn-block-m" href={DOWNLOAD}>
                <DownloadIco /> {t.hero.downloadFree}
              </a>
            ) : (
              <button className="od-btn od-btn-block-m" type="button" onClick={sendLink}>
                {t.hero.sendLink}
              </button>
            )}
            <a href={CHECKOUT} className="od-link-cta" style={{ justifyContent: "center" }}>
              {f(t.hero.getProFor)} <span aria-hidden="true">&nbsp;›</span>
            </a>
          </div>
          <p className="od-fine" style={{ lineHeight: 1.6 }}>
            {f(c.fine)}
          </p>
        </div>
        {!mobile && (
          <div style={{ marginTop: 40, display: "flex", flexWrap: "wrap", justifyContent: "center", gap: "12px 36px", fontSize: 17, fontWeight: 500 }}>
            <a href={RELEASES} className="od-link-cta">
              {t.nav.releaseNotes} <span aria-hidden="true">&nbsp;›</span>
            </a>
            <a href={ISSUES} className="od-link-cta">
              {c.reportIssue} <span aria-hidden="true">&nbsp;›</span>
            </a>
          </div>
        )}
      </Reveal>
    </section>
  );
}

/* ───────── Footer ───────── */

export function Footer({ mobile }: { mobile: boolean }) {
  const { t, f } = useSite();
  const ft = t.footer;
  const copyright = f("© 2026 · Glint {version}");
  if (mobile) {
    return (
      <footer className="od-footer">
        <div className="od-wrap" style={{ paddingTop: 28 }}>
          <ul style={{ flexDirection: "row", flexWrap: "wrap", gap: "4px 20px", paddingBottom: 16, borderBottom: "1px solid rgba(0,0,0,0.1)" }}>
            {[
              [CHECKOUT, t.nav.getPro],
              [RELEASES, t.nav.releaseNotes],
              [ISSUES, ft.issues],
              ["#faq", t.nav.faq],
              ["legal.html", ft.legalPage],
            ].map(([h, l]) => (
              <li key={l}>
                <a href={h} style={{ display: "inline-flex", alignItems: "center", minHeight: 36 }}>
                  {l}
                </a>
              </li>
            ))}
          </ul>
          <p style={{ margin: "14px 0 0" }}>{ft.legal}</p>
          <p style={{ margin: "8px 0 0", fontWeight: 600, color: "#0D1B3E" }}>{copyright}</p>
        </div>
      </footer>
    );
  }
  const cols: [string, [string, string][]][] = [
    [ft.product, [["#glass", t.nav.glass], ["#widgets", t.nav.widgets], ["#launcher", t.nav.launcher], ["#personalize", t.nav.personalize]]],
    [ft.getIt, [[DOWNLOAD, t.hero.downloadFree], [CHECKOUT, t.nav.getPro], ["#pricing", t.nav.pricing], [RELEASES, t.nav.releaseNotes]]],
    [ft.support, [["#faq", t.nav.faq], [ISSUES, t.cta.reportIssue]]],
    [ft.legalPage, [["legal.html#imprint", ft.legalNotice], ["legal.html#terms", ft.terms], ["legal.html#withdrawal", ft.refunds], ["legal.html#privacy", ft.privacy]]],
  ];
  return (
    <footer className="od-footer">
      <div className="od-wrap" style={{ paddingTop: 40, paddingBottom: 40 }}>
        <div className="od-footer-cols">
          {cols.map(([title, links]) => (
            <div key={title}>
              <p>{title}</p>
              <ul>
                {links.map(([h, l]) => (
                  <li key={l}>
                    <a href={h}>{l}</a>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </div>
        <div className="od-footer-base">
          <p>{ft.legal}</p>
          <span style={{ fontWeight: 600, color: "#0D1B3E" }}>{copyright}</span>
        </div>
      </div>
    </footer>
  );
}

/* ───────── Pinned phone bar ───────── */

export function PinBar({ platform }: { platform: Platform }) {
  const { t, f } = useSite();
  return (
    <div className="od-pin">
      <AppTile size={36} radius={10} spark={18} />
      <div style={{ flex: 1, minWidth: 0 }}>
        <p style={{ fontSize: 14, fontWeight: 600, color: "#0D1B3E" }}>Glint</p>
        <p style={{ fontSize: 12, color: "#6E6E73" }}>{f(t.pin.line)}</p>
      </div>
      {platform.isWin ? (
        <a className="od-pin-btn" href={DOWNLOAD}>
          {t.hero.downloadFree}
        </a>
      ) : (
        <button className="od-pin-btn" type="button" onClick={sendLink}>
          {t.pin.sendLink}
        </button>
      )}
    </div>
  );
}
