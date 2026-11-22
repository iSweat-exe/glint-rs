/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Calendrier",
    description: "Votre prochain événement et dans combien de temps il commence. Collez les liens iCal de vos agendas Google, Outlook ou iCloud.",
    keywords: ["événements", "agenda", "réunion", "google agenda", "outlook", "icloud", "ical", "ics"],
    settings: { urls: "Liens iCal (un par ligne ou séparés par des virgules)" },
  },
  de: {
    name: "Kalender",
    description: "Dein nächster Termin und wie bald er beginnt. Füge die iCal-Links deiner Google-, Outlook- oder iCloud-Kalender ein.",
    keywords: ["termine", "agenda", "besprechung", "google kalender", "outlook", "icloud", "ical", "ics"],
    settings: { urls: "iCal-Links (einer pro Zeile oder durch Kommas getrennt)" },
  },
  es: {
    name: "Calendario",
    description: "Tu próximo evento y cuánto falta para que empiece. Pega los enlaces iCal de tus calendarios de Google, Outlook o iCloud.",
    keywords: ["eventos", "agenda", "reunión", "google calendar", "outlook", "icloud", "ical", "ics"],
    settings: { urls: "Enlaces iCal (uno por línea o separados por comas)" },
  },
  it: {
    name: "Calendario",
    description: "Il tuo prossimo evento e tra quanto inizia. Incolla i link iCal dei tuoi calendari Google, Outlook o iCloud.",
    keywords: ["eventi", "agenda", "riunione", "google calendar", "outlook", "icloud", "ical", "ics"],
    settings: { urls: "Link iCal (uno per riga o separati da virgole)" },
  },
};
