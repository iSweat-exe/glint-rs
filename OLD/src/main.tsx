import "./lib/migrateStorage";
// Inter with its optical-size axis: Text cut at small sizes, Display cut at large ones, like SF Pro.
import "@fontsource-variable/inter/opsz.css";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "./App";
import "./styles/global.css";
import "./styles/stage.css";
import "./styles/a11y.css";
import { applyTokens } from "./styles/tokens";
import { installGlobalErrorLogging, loadLastCrash } from "./lib/log";

installGlobalErrorLogging();
void loadLastCrash();
applyTokens();

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
