/**
 * The two pages, as React trees. Shared by the browser entries (main.tsx,
 * legal/Legal.tsx) and by the build-time prerender (ssr.tsx), so the HTML
 * shipped and the HTML React expects when it takes over are the same.
 */
import { StrictMode, type ComponentType } from "react";
import { MotionConfig } from "motion/react";
import { Behavior, Glass, Hero, Nav, Widgets } from "./Top";
import { Cta, FaqSection, Footer, Launcher, Personalize, PinBar, Pricing, Trust } from "./Bottom";
import { useIsMobile, usePlatform } from "./hooks";
import { ISSUES } from "./data";
import { AppTile, Wordmark } from "./icons";
import { SELLER, UPDATED } from "./legal/details";
import { V, type LegalToc } from "./legal/parts";
import { LanguageMenu } from "./LanguageMenu";
import { SiteLocale, useSite } from "./i18n/react";
import type { Locale } from "./i18n";
import BodyEn from "./legal/bodies/en";
import BodyFr from "./legal/bodies/fr";
import BodyDe from "./legal/bodies/de";
import BodyEs from "./legal/bodies/es";
import BodyIt from "./legal/bodies/it";

function Landing() {
  const mobile = useIsMobile();
  const platform = usePlatform();
  return (
    <div className="od">
      <Nav mobile={mobile} />
      <main id="top">
        <Hero platform={platform} />
        <Glass />
        <Widgets mobile={mobile} />
        <Behavior mobile={mobile} />
        <Launcher mobile={mobile} />
        <Personalize mobile={mobile} />
        <Pricing mobile={mobile} platform={platform} />
        <Trust />
        <FaqSection mobile={mobile} />
        <Cta mobile={mobile} platform={platform} />
      </main>
      <Footer mobile={mobile} />
      {mobile && <PinBar platform={platform} />}
    </div>
  );
}

const BODIES: Record<Locale, ComponentType<{ toc: LegalToc }>> = { en: BodyEn, fr: BodyFr, de: BodyDe, es: BodyEs, it: BodyIt };

function LegalPage() {
  const { t, f, r, locale } = useSite();
  const l = t.legal;
  const Body = BODIES[locale];
  const updated = new Intl.DateTimeFormat(locale, { dateStyle: "long" }).format(new Date(`${UPDATED}T12:00:00`));
  return (
    <div className="od">
      <header className="od-header">
        <nav aria-label={t.nav.main} className="od-wrap od-nav">
          <a href="./" className="od-logo">
            <AppTile size={30} radius={9} spark={16} />
            <span className="od-sr">Glint</span>
            <Wordmark />
          </a>
          <div className="od-navright">
            <LanguageMenu page="legal" />
            <a href="./">{l.back}</a>
          </div>
        </nav>
      </header>

      <main className="od-wrap od-legal">
        <h1>{l.title}</h1>
        <p className="od-legal-meta">{f(l.updated, { date: updated })}</p>
        {l.reviewNotice && (
          <p className="od-legal-review" role="note">
            {l.reviewNotice}
          </p>
        )}
        <nav aria-label={l.onPage} className="od-legal-toc">
          {(Object.keys(l.toc) as (keyof LegalToc)[]).map((id) => (
            <a key={id} href={"#" + id}>
              {l.toc[id]}
            </a>
          ))}
        </nav>

        <Body toc={l.toc} />

        <p className="od-legal-meta">
          {r(l.questions, {
            email: <V key="email">{SELLER.email}</V>,
            github: (
              <a key="github" href={ISSUES}>
                GitHub
              </a>
            ),
          })}
        </p>
      </main>

      <footer className="od-footer">
        <div className="od-wrap od-footer-base" style={{ paddingTop: 24, paddingBottom: 32 }}>
          <p>{t.footer.legal}</p>
          <span style={{ fontWeight: 600, color: "#0D1B3E" }}>{f("© 2026 · Glint {version}")}</span>
        </div>
      </footer>
    </div>
  );
}

/** `locale`: the page's language, from its address (see i18n/index.ts). */
export function LandingTree({ locale }: { locale: Locale }) {
  return (
    <StrictMode>
      <SiteLocale locale={locale}>
        {/* Reduce Motion (OS setting): movement becomes fades, everywhere on the page. */}
        <MotionConfig reducedMotion="user">
          <Landing />
        </MotionConfig>
      </SiteLocale>
    </StrictMode>
  );
}

export function LegalTree({ locale }: { locale: Locale }) {
  return (
    <StrictMode>
      <SiteLocale locale={locale}>
        <LegalPage />
      </SiteLocale>
    </StrictMode>
  );
}
