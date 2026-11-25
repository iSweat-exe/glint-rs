/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import { settingTexts } from "../../components/widget-kit/online/posthog.i18n";
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    ...settingTexts.fr,
    name: "Graphique PostHog",
    description: "Vos pages vues sur 14 jours selon PostHog, avec le total de la semaine et son évolution.",
    keywords: ["statistiques", "posthog", "pages vues", "graphique", "trafic"],
  },
  de: {
    ...settingTexts.de,
    name: "PostHog-Diagramm",
    description: "Deine Seitenaufrufe über 14 Tage laut PostHog, mit Wochensumme und Veränderung.",
    keywords: ["analytics", "posthog", "seitenaufrufe", "diagramm", "traffic"],
  },
  es: {
    ...settingTexts.es,
    name: "Gráfico de PostHog",
    description: "Tus páginas vistas durante 14 días según PostHog, con el total de la semana y su variación.",
    keywords: ["analítica", "posthog", "páginas vistas", "gráfico", "tráfico"],
  },
  it: {
    ...settingTexts.it,
    name: "Grafico PostHog",
    description: "Le tue visualizzazioni di pagina in 14 giorni secondo PostHog, con il totale della settimana e la sua variazione.",
    keywords: ["analytics", "posthog", "visualizzazioni", "grafico", "traffico"],
  },
};
