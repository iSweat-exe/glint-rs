/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Utilisation de Codex",
    description: "Limites du forfait Codex (% utilisé, réinitialisation) d'après ses journaux de session locaux.",
    keywords: ["codex", "openai", "limites", "forfait", "débit"],
  },
  de: {
    name: "Codex-Nutzung",
    description: "Codex-Tariflimits (genutzte %, Zurücksetzung) aus den lokalen Sitzungsprotokollen.",
    keywords: ["codex", "openai", "limits", "tarif", "rate"],
  },
  es: {
    name: "Uso de Codex",
    description: "Límites del plan de Codex (% usado, reinicio) a partir de sus registros de sesión locales.",
    keywords: ["codex", "openai", "límites", "plan", "tasa"],
  },
  it: {
    name: "Utilizzo di Codex",
    description: "Limiti del piano Codex (% usata, azzeramento) dai suoi log di sessione locali.",
    keywords: ["codex", "openai", "limiti", "piano", "frequenza"],
  },
};
