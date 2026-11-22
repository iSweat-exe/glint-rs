/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Aujourd'hui",
    description: "Jour, date, heure et météo dans une seule tuile.",
    keywords: ["date", "jour", "heure", "horloge", "météo", "température"],
    settings: { format: "Format de l'heure" },
    options: { format: { "12h": "12 heures", "24h": "24 heures" } },
  },
  de: {
    name: "Heute",
    description: "Wochentag, Datum, Uhrzeit und Wetter in einer Kachel.",
    keywords: ["datum", "tag", "uhrzeit", "uhr", "wetter", "temperatur"],
    settings: { format: "Zeitformat" },
    options: { format: { "12h": "12 Stunden", "24h": "24 Stunden" } },
  },
  es: {
    name: "Hoy",
    description: "Día de la semana, fecha, hora y tiempo en un solo mosaico.",
    keywords: ["fecha", "día", "hora", "reloj", "tiempo", "temperatura"],
    settings: { format: "Formato de hora" },
    options: { format: { "12h": "12 horas", "24h": "24 horas" } },
  },
  it: {
    name: "Oggi",
    description: "Giorno della settimana, data, ora e meteo in un solo riquadro.",
    keywords: ["data", "giorno", "ora", "orologio", "meteo", "temperatura"],
    settings: { format: "Formato dell'ora" },
    options: { format: { "12h": "12 ore", "24h": "24 ore" } },
  },
};
