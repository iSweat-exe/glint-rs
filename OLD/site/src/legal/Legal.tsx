import { createRoot, hydrateRoot } from "react-dom/client";
import "@fontsource-variable/inter/opsz.css";
import "../landing.css";
import { LegalTree } from "../pages";
import { localeOfPath } from "../i18n";

const locale = localeOfPath(location.pathname);

const root = document.getElementById("root")!;
// Production HTML is prerendered with React (site/scripts/prerender.mjs): take it over
// instead of painting the page twice. In dev, render from scratch.
if (root.firstElementChild)
  hydrateRoot(root, <LegalTree locale={locale} />, {
    // The real dock and widgets are left for the browser on purpose (real/lazy.tsx);
    // React reports each such boundary (#419). Expected: don't log it as an error.
    onRecoverableError(error) {
      const msg = error instanceof Error ? error.message : String(error);
      if (msg.includes("#419") || msg.includes("could not finish this Suspense boundary")) return;
      console.error(error);
    },
  });
else createRoot(root).render(<LegalTree locale={locale} />);

// Offline page: a tiny service worker serves site/public/offline.html when the network is gone.
if (import.meta.env.PROD && "serviceWorker" in navigator) {
  window.addEventListener("load", () => void navigator.serviceWorker.register("/sw.js").catch(() => {}));
}
