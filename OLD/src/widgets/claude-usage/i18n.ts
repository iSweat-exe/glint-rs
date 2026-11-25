/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Utilisation de Claude",
    description: "Jetons Claude Code : session de 5 heures en cours, 7 derniers jours, modèle le plus utilisé. Lu dans les journaux locaux.",
    keywords: ["claude", "anthropic", "jetons", "session", "forfait", "code"],
  },
  de: {
    name: "Claude-Nutzung",
    description: "Claude-Code-Tokens: aktuelle 5-Stunden-Sitzung, letzte 7 Tage, meistgenutztes Modell. Aus lokalen Protokollen gelesen.",
    keywords: ["claude", "anthropic", "tokens", "sitzung", "tarif", "code"],
  },
  es: {
    name: "Uso de Claude",
    description: "Tokens de Claude Code: sesión de 5 horas actual, últimos 7 días, modelo más usado. Leído de los registros locales.",
    keywords: ["claude", "anthropic", "tokens", "sesión", "plan", "code"],
  },
  it: {
    name: "Utilizzo di Claude",
    description: "Token di Claude Code: sessione di 5 ore in corso, ultimi 7 giorni, modello più usato. Letto dai log locali.",
    keywords: ["claude", "anthropic", "token", "sessione", "piano", "code"],
  },
};
