/** Build-time prerender entry (site/scripts/prerender.mjs): each page as HTML. */
import { renderToString } from "react-dom/server";
import { LandingTree, LegalTree } from "./pages";

export const render = {
  "index.html": () => renderToString(<LandingTree />),
  "legal.html": () => renderToString(<LegalTree />),
};
