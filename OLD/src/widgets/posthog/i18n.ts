/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import { settingTexts } from "../../components/widget-kit/online/posthog.i18n";
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    ...settingTexts.fr,
    name: "PostHog",
    description: "Les visiteurs uniques de la semaine selon PostHog, avec la tendance.",
    keywords: ["statistiques", "posthog", "visiteurs", "trafic", "produit"],
  },
  de: {
    ...settingTexts.de,
    name: "PostHog",
    description: "Eindeutige Besucher dieser Woche laut PostHog, mit Trend.",
    keywords: ["analytics", "posthog", "besucher", "traffic", "produkt"],
  },
  es: {
    ...settingTexts.es,
    name: "PostHog",
    description: "Visitantes únicos de esta semana según PostHog, con la tendencia.",
    keywords: ["analítica", "posthog", "visitantes", "tráfico", "producto"],
  },
  it: {
    ...settingTexts.it,
    name: "PostHog",
    description: "I visitatori unici di questa settimana secondo PostHog, con l'andamento.",
    keywords: ["analytics", "posthog", "visitatori", "traffico", "prodotto"],
  },
};
