/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Plausible",
    description: "Les visiteurs de la semaine selon Plausible, avec la tendance.",
    keywords: ["statistiques", "visiteurs", "trafic", "web"],
    settings: { site: "Site", key: "Clé d'API Stats" },
    help: { key: "Plausible > Account settings > API keys." },
  },
  de: {
    name: "Plausible",
    description: "Besucher dieser Woche laut Plausible, mit Trend.",
    keywords: ["analytics", "besucher", "traffic", "web"],
    settings: { site: "Website", key: "Stats-API-Schlüssel" },
    help: { key: "Plausible > Account settings > API keys." },
  },
  es: {
    name: "Plausible",
    description: "Visitantes de esta semana según Plausible, con la tendencia.",
    keywords: ["analítica", "visitantes", "tráfico", "web"],
    settings: { site: "Sitio", key: "Clave de la API de Stats" },
    help: { key: "Plausible > Account settings > API keys." },
  },
  it: {
    name: "Plausible",
    description: "I visitatori di questa settimana secondo Plausible, con l'andamento.",
    keywords: ["analytics", "visitatori", "traffico", "web"],
    settings: { site: "Sito", key: "Chiave API Stats" },
    help: { key: "Plausible > Account settings > API keys." },
  },
};
