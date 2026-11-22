/** Pieces shared by the legal texts of every language (bodies/*.tsx). */
import type { ReactNode } from "react";
import type { SiteMessages } from "../i18n";

export type LegalToc = SiteMessages["legal"]["toc"];

/** A value from details.ts; placeholders in [brackets] are boxed so they can't be missed. */
export function V({ children }: { children: string }) {
  return /^\[.*\]$/.test(children) ? <span className="od-slot">{children}</span> : <>{children}</>;
}

export function Section({ id, title, children }: { id: string; title: string; children: ReactNode }) {
  return (
    <section id={id} className="od-legal-sec" aria-labelledby={id + "-t"}>
      <h2 id={id + "-t"}>{title}</h2>
      {children}
    </section>
  );
}
