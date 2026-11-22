/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Dub",
    description: "Les clics sur vos liens Dub cette semaine.",
    keywords: ["liens", "clics", "liens courts", "statistiques"],
    settings: { key: "Clé d'API" },
    help: { key: "Dub > Settings > API keys (accès en lecture aux statistiques)." },
  },
  de: {
    name: "Dub",
    description: "Klicks auf deine Dub-Links in dieser Woche.",
    keywords: ["links", "klicks", "kurzlinks", "analytics"],
    settings: { key: "API-Schlüssel" },
    help: { key: "Dub > Settings > API keys (Lesezugriff auf Analytics)." },
  },
  es: {
    name: "Dub",
    description: "Clics en tus enlaces de Dub esta semana.",
    keywords: ["enlaces", "clics", "enlaces cortos", "analítica"],
    settings: { key: "Clave de API" },
    help: { key: "Dub > Settings > API keys (acceso de lectura a la analítica)." },
  },
  it: {
    name: "Dub",
    description: "I clic sui tuoi link Dub questa settimana.",
    keywords: ["link", "clic", "link brevi", "analytics"],
    settings: { key: "Chiave API" },
    help: { key: "Dub > Settings > API keys (accesso in lettura alle analytics)." },
  },
};
