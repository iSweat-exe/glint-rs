import { ACCENT_NAMES, CHECKOUT, DOWNLOAD, FAQS, ISSUES, LOOK_ITEMS, PLAN, PRICE, RELEASES, STYLES, VERSION } from "./data";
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
  return (
    <section id="launcher" aria-labelledby="launcher-title" className="od-white od-sec">
      <div className="od-wrap">
        <div className="od-center">
          <div aria-label="Keyboard shortcut: Alt plus Space" role="img" className="od-keys" ref={keys}>
            <kbd className="od-key od-key-alt" data-key="alt">
              Alt
            </kbd>
            <span aria-hidden="true" style={{ fontSize: mobile ? 24 : 28, fontWeight: 300, color: "#86868B" }}>
              +
            </span>
            <kbd className="od-key od-key-space" data-key="space">
              Space
            </kbd>
          </div>
          <Reveal className="od-center">
            <h2 id="launcher-title" className="od-h2" style={{ maxWidth: "13ch" }}>
              Any app. Two keys away.
            </h2>
            <p className="od-lead" style={{ maxWidth: "40ch" }}>
              Press Alt + Space, type a few letters, hit Enter. The launcher opens in the same glass as the dock{mobile ? "." : ", and gets out of the way just as fast."}
            </p>
          </Reveal>
        </div>

        <div style={{ marginTop: mobile ? 36 : "clamp(48px, 6vw, 72px)", display: "flex", flexWrap: "wrap", alignItems: "stretch", gap: mobile ? 16 : 24 }}>
          <div style={{ flex: "1 1 340px", minWidth: 0, display: "flex", flexDirection: "column", gap: mobile ? 12 : 14 }}>
            <p style={{ margin: 0, fontSize: 15, fontWeight: 600 }}>Try it. Type “ca” or “te”.</p>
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
            caption={mobile ? "16:10 loop · no sound" : "The real launcher, in glass · 16:10 loop · no sound"}
            label="Placeholder for launcher.mp4: the Alt + Space launcher opening and launching an app"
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
  const segOn = (on: boolean, isLightBtn: boolean) =>
    on ? { background: isLightBtn ? "#FFFFFF" : "#34467A", boxShadow: isLightBtn ? "0 1px 3px rgba(0,0,0,0.12)" : "0 1px 3px rgba(0,0,0,0.4)" } : undefined;

  return (
    <section id="personalize" aria-labelledby="personalize-title" className="od-dark od-sec">
      <div className="od-wrap">
        <Reveal className="od-center od-center-m">
          <p className="od-eyebrow">Personalize</p>
          <h2 id="personalize-title" className="od-h2" style={{ maxWidth: "13ch" }}>
            Make it yours in seconds.
          </h2>
          <p className="od-lead" style={{ maxWidth: "44ch" }}>
            Three styles. Light and dark that fade into each other. Your accent color, everywhere.{mobile ? "" : " Drag widgets in from the gallery, and that's it."}
          </p>
        </Reveal>

        <div className="od-pstage" style={{ background: bg, color: fg, marginTop: mobile ? 32 : undefined }}>
          <div className="od-pbar">
            <div role="group" aria-label="Appearance" className="od-seg" style={{ background: light ? "#E3E3E8" : "#22325C", opacity: forced ? 0.5 : 1 }}>
              <button type="button" aria-pressed={light} disabled={forced} onClick={() => setLook({ theme: "light" })} style={segOn(light, true)}>
                Light
              </button>
              <button type="button" aria-pressed={!light} disabled={forced} onClick={() => setLook({ theme: "dark" })} style={segOn(!light, false)}>
                Dark
              </button>
            </div>
            <div className="od-accent-wrap" style={{ display: "flex", alignItems: "center", gap: 14, flexWrap: "wrap" }}>
              <span style={{ fontSize: mobile ? 13 : 14, fontWeight: 500, color: sub }}>Accent · {ACCENT_NAMES[look.accent]}</span>
              <div role="group" aria-label="Accent color" className="od-accents">
                {ACCENT_ORDER.map((id) => {
                  const hex = accents[id][look.theme];
                  const on = id === look.accent;
                  return (
                    <button key={id} className="od-swatch" type="button" aria-label={ACCENT_NAMES[id]} aria-pressed={on} onClick={() => setLook({ accent: id })}>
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

          <div className="od-styles" role="group" aria-label="Dock styles">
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
                    {st.name}
                    {st.pro && (
                      <span className="od-pro" style={{ background: fg, color: bg }}>
                        PRO
                      </span>
                    )}
                  </span>
                  <span className="od-style-desc" style={{ color: sub }}>
                    {st.desc}
                  </span>
                </button>
              );
            })}
          </div>
          <p className="od-pstage-note" style={{ margin: "14px 0 0", fontSize: 13, color: sub }}>
            Clear, light and dark, and the blue accent are free. Pro adds the Dark and White styles and every accent color. Change them here and the dock at the top of the page follows.
          </p>
        </div>

        <div className="od-three">
          {[
            ["Drag, drop, done.", "Pull widgets from the gallery straight onto the dock."],
            ["A soft switch.", "Light and dark cross-fade instead of snapping."],
            ["Every update included.", "New widgets and fixes arrive automatically, at no extra cost."],
          ].map(([t, d]) => (
            <div key={t}>
              <h3>{t}</h3>
              <p className="od-muted">{d}</p>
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
  return (
    <p className="od-buy-note">
      Secure checkout. The final price, with any VAT due in your country, is shown before you pay. By buying you accept the <a href="legal.html#terms">terms of sale</a> and
      ask for your key right away, which ends the 14-day right of withdrawal once it is sent. <a href="legal.html#withdrawal">Refunds</a> stay open after that.
    </p>
  );
}

const Dash = () => <span aria-label="Not included" role="img" className="od-dash" />;

export function Pricing({ mobile, platform }: { mobile: boolean; platform: Platform }) {
  return (
    <section id="pricing" aria-labelledby="pricing-title" className="od-white od-sec">
      <div className="od-wrap">
        <Reveal className="od-center od-center-m">
          <p className="od-eyebrow">Free vs Pro</p>
          <h2 id="pricing-title" className="od-h2" style={{ maxWidth: "13ch" }}>
            Free to start. Pro for life.
          </h2>
          <p className="od-lead" style={{ maxWidth: "42ch" }}>
            The dock, the glass and the launcher are free. Pro unlocks every widget and every style for {PRICE}, paid once{mobile ? "." : " and never again."}
          </p>
        </Reveal>

        {mobile ? (
          <>
            <Reveal className="od-plans" y={24}>
              <div className="od-plan">
                <p style={{ fontSize: 17, fontWeight: 600 }}>Free</p>
                <p style={{ marginTop: 6, fontSize: 34, lineHeight: 1, fontWeight: 700, letterSpacing: "-0.04em" }}>$0</p>
                <p style={{ marginTop: 6, fontSize: 12, color: "#6E6E73" }}>Forever</p>
              </div>
              <div className="od-plan od-plan-pro">
                <p style={{ fontSize: 17, fontWeight: 600 }}>Pro</p>
                <p style={{ marginTop: 6, fontSize: 34, lineHeight: 1, fontWeight: 700, letterSpacing: "-0.04em" }}>{PRICE}</p>
                <p style={{ marginTop: 6, fontSize: 12, color: "#A1A1A6" }}>Once, for life</p>
              </div>
            </Reveal>
            <table className="od-mtable">
              <caption className="od-sr">What's in Glint Free and Glint Pro</caption>
              <thead>
                <tr>
                  <th scope="col">Feature</th>
                  <th scope="col">Free</th>
                  <th scope="col">Pro</th>
                </tr>
              </thead>
              <tbody>
                {PLAN.map((r) => (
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
                Get Pro for {PRICE}
              </a>
              {platform.isWin ? (
                <a className="od-btn od-btn-navy od-btn-block-m" href={DOWNLOAD}>
                  Download free
                </a>
              ) : (
                <p style={{ margin: 0, fontSize: 13, lineHeight: 1.5, textAlign: "center", color: "#6E6E73" }}>
                  You can buy Pro from your phone. The key arrives by email, ready for your PC.
                </p>
              )}
              <BuyNote />
            </div>
          </>
        ) : (
          <>
            <Reveal className="od-table-wrap" amount={0.15}>
              <table className="od-table">
                <caption className="od-sr">What's in Glint Free and Glint Pro</caption>
                <thead>
                  <tr>
                    <th scope="col">Compare</th>
                    <th scope="col" style={{ width: "26%" }}>
                      <span className="od-plan-name">Free</span>
                      <span className="od-plan-price">$0</span>
                      <span className="od-plan-sub">Forever</span>
                      <a className="od-btn od-btn-sm od-btn-navy" href={DOWNLOAD} style={{ marginTop: 18 }}>
                        Download free
                      </a>
                    </th>
                    <th scope="col" style={{ width: "26%" }}>
                      <span className="od-plan-name">
                        Pro <span className="od-pro">LIFETIME</span>
                      </span>
                      <span className="od-plan-price">{PRICE}</span>
                      <span className="od-plan-sub">Once. No subscription.</span>
                      <a className="od-btn od-btn-sm" href={CHECKOUT} style={{ marginTop: 18 }}>
                        Get Pro
                      </a>
                    </th>
                  </tr>
                </thead>
                <tbody>
                  {PLAN.map((r) => (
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
          Start free. Go Pro in a minute.
        </h3>
        <RevealGroup stagger={0.1}>
        <ol className="od-howto">
          {[
            ["Download it free.", "A standard Windows installer. WebView2 is already part of Windows 11."],
            ["Get Pro when you want it.", `Pay ${PRICE} once. Your license key arrives by email, right away.`],
            ["Paste it. Done.", "Enter the key in Settings and everything unlocks. No reinstall."],
          ].map(([t, d], i) => (
            <RevealItem as="li" key={t}>
              <span className="od-howto-n">{i + 1}</span>
              <div>
                <h4>{t}</h4>
                <p>{d}</p>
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
  return (
    <section aria-labelledby="trust-title" className="od-grey od-sec-sm">
      <div className="od-wrap">
        <h2 id="trust-title" className="od-h2-sm" style={{ maxWidth: "16ch" }}>
          Light on your PC. Easy to leave.
        </h2>
        <RevealGroup stagger={0.1}>
        <ul className="od-trust">
          {[
            { t: "Free to start. Pro once.", d: `The free version is yours to keep. Pro is ${PRICE}, one time. No subscription, no ads.`, ico: <TagIco /> },
            {
              t: "Updates for life.",
              d: "New widgets and fixes install on their own, at no extra cost.",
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
              t: "Leaves no trace.",
              d: "Quit Glint and the Windows taskbar comes back exactly as it was.",
              ico: (
                <>
                  <path d="M9 14L4 9l5-5" />
                  <path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11" />
                </>
              ),
            },
          ].map((x) => (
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
  return (
    <section id="faq" aria-labelledby="faq-title" className="od-white od-sec-sm">
      <div className="od-wrap" style={{ display: "flex", flexWrap: "wrap", gap: mobile ? 24 : "32px 64px" }}>
        <div style={{ flex: "1 1 280px", minWidth: 0 }}>
          <h2 id="faq-title" className="od-h2-sm">
            Questions.
          </h2>
          {!mobile && (
            <p style={{ margin: "18px 0 0", maxWidth: "28ch", fontSize: 17, lineHeight: 1.5, color: "#6E6E73" }}>
              Something else? <a href={ISSUES}>Ask on GitHub</a>.
            </p>
          )}
        </div>
        <div className="od-acc-group" style={{ flex: "2 1 520px", minWidth: 0 }}>
          {FAQS.filter((f) => mobile || !f.mobileOnly).map((f) => (
            <details key={f.q} className="od-faq">
              <summary>
                {f.q}
                <span className="od-plus" aria-hidden="true" />
              </summary>
              <p>{f.a}</p>
            </details>
          ))}
          <details className="od-faq">
            <summary>
              I found a bug. Where do I report it?
              <span className="od-plus" aria-hidden="true" />
            </summary>
            <p>
              Open an issue on <a href={ISSUES}>GitHub</a>.
            </p>
          </details>
        </div>
      </div>
    </section>
  );
}

/* ───────── Final CTA ───────── */

export function Cta({ mobile, platform }: { mobile: boolean; platform: Platform }) {
  return (
    <section aria-labelledby="cta-title" className="od-dark od-cta">
      <Reveal className="od-wrap od-center">
        <span role="img" aria-label="Glint app icon" className="od-cta-icon">
          <Spark size={48} />
        </span>
        <h2 id="cta-title" className="od-h2" style={{ maxWidth: "13ch" }}>
          Start free tonight. Go Pro whenever.
        </h2>
        <p className="od-lead" style={{ marginTop: mobile ? 18 : 24, maxWidth: "38ch" }}>
          Try the whole dock for free. Unlock everything for {PRICE}, once.{mobile ? "" : " Quit any time and your taskbar comes right back."}
        </p>
        <div style={{ marginTop: mobile ? 28 : 36, display: "flex", flexDirection: "column", alignItems: mobile ? "stretch" : "center", gap: mobile ? 12 : 14, width: mobile ? "100%" : undefined }}>
          <div className={mobile ? undefined : "od-row-cta"} style={mobile ? { display: "flex", flexDirection: "column", gap: 12 } : undefined}>
            {platform.isWin ? (
              <a className="od-btn od-btn-block-m" href={DOWNLOAD}>
                <DownloadIco /> Download free
              </a>
            ) : (
              <button className="od-btn od-btn-block-m" type="button" onClick={sendLink}>
                Send me the link
              </button>
            )}
            <a href={CHECKOUT} className="od-link-cta" style={{ justifyContent: "center" }}>
              Get Pro for {PRICE} <span aria-hidden="true">&nbsp;›</span>
            </a>
          </div>
          <p className="od-fine" style={{ lineHeight: 1.6 }}>
            Requires Windows 11 · WebView2 included · Version {VERSION}
          </p>
        </div>
        {!mobile && (
          <div style={{ marginTop: 40, display: "flex", flexWrap: "wrap", justifyContent: "center", gap: "12px 36px", fontSize: 17, fontWeight: 500 }}>
            <a href={RELEASES} className="od-link-cta">
              Release notes <span aria-hidden="true">&nbsp;›</span>
            </a>
            <a href={ISSUES} className="od-link-cta">
              Report an issue <span aria-hidden="true">&nbsp;›</span>
            </a>
          </div>
        )}
      </Reveal>
    </section>
  );
}

/* ───────── Footer ───────── */

const LEGAL = "Not affiliated with Apple Inc. or Microsoft Corporation. Windows is a trademark of Microsoft Corporation.";

export function Footer({ mobile }: { mobile: boolean }) {
  if (mobile) {
    return (
      <footer className="od-footer">
        <div className="od-wrap" style={{ paddingTop: 28 }}>
          <ul style={{ flexDirection: "row", flexWrap: "wrap", gap: "4px 20px", paddingBottom: 16, borderBottom: "1px solid rgba(0,0,0,0.1)" }}>
            {[
              [CHECKOUT, "Get Pro"],
              [RELEASES, "Release notes"],
              [ISSUES, "Issues"],
              ["#faq", "FAQ"],
              ["legal.html", "Legal"],
            ].map(([h, l]) => (
              <li key={l}>
                <a href={h} style={{ display: "inline-flex", alignItems: "center", minHeight: 36 }}>
                  {l}
                </a>
              </li>
            ))}
          </ul>
          <p style={{ margin: "14px 0 0" }}>{LEGAL}</p>
          <p style={{ margin: "8px 0 0", fontWeight: 600, color: "#0D1B3E" }}>© 2026 · Glint {VERSION}</p>
        </div>
      </footer>
    );
  }
  const cols: [string, [string, string][]][] = [
    ["Product", [["#glass", "Clear Glass"], ["#widgets", "Widgets"], ["#launcher", "Launcher"], ["#personalize", "Personalize"]]],
    ["Get it", [[DOWNLOAD, "Download free"], [CHECKOUT, "Get Pro"], ["#pricing", "Free vs Pro"], [RELEASES, "Release notes"]]],
    ["Support", [["#faq", "FAQ"], [ISSUES, "Report an issue"]]],
    ["Legal", [["legal.html#imprint", "Legal notice"], ["legal.html#terms", "Terms of sale"], ["legal.html#withdrawal", "Refunds"], ["legal.html#privacy", "Privacy"]]],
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
          <p>{LEGAL}</p>
          <span style={{ fontWeight: 600, color: "#0D1B3E" }}>© 2026 · Glint {VERSION}</span>
        </div>
      </div>
    </footer>
  );
}

/* ───────── Pinned phone bar ───────── */

export function PinBar({ platform }: { platform: Platform }) {
  return (
    <div className="od-pin">
      <AppTile size={36} radius={10} spark={18} />
      <div style={{ flex: 1, minWidth: 0 }}>
        <p style={{ fontSize: 14, fontWeight: 600, color: "#0D1B3E" }}>Glint</p>
        <p style={{ fontSize: 12, color: "#6E6E73" }}>Free · Pro {PRICE} once</p>
      </div>
      {platform.isWin ? (
        <a className="od-pin-btn" href={DOWNLOAD}>
          Download free
        </a>
      ) : (
        <button className="od-pin-btn" type="button" onClick={sendLink}>
          Send link
        </button>
      )}
    </div>
  );
}
