/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Horloge et météo",
    description: "L'heure sur rouge, la date sur noir, la température actuelle.",
    keywords: ["heure", "date", "température"],
    settings: { format: "Format de l'heure" },
    options: { format: { "12h": "12 heures", "24h": "24 heures" } },
  },
  de: {
    name: "Uhr und Wetter",
    description: "Uhrzeit auf Rot, Datum auf Schwarz, aktuelle Temperatur.",
    keywords: ["uhrzeit", "datum", "temperatur"],
    settings: { format: "Zeitformat" },
    options: { format: { "12h": "12 Stunden", "24h": "24 Stunden" } },
  },
  es: {
    name: "Reloj y tiempo",
    description: "La hora sobre rojo, la fecha sobre negro, la temperatura actual.",
    keywords: ["hora", "fecha", "temperatura"],
    settings: { format: "Formato de hora" },
    options: { format: { "12h": "12 horas", "24h": "24 horas" } },
  },
  it: {
    name: "Orologio e meteo",
    description: "L'ora sul rosso, la data sul nero, la temperatura attuale.",
    keywords: ["ora", "data", "temperatura"],
    settings: { format: "Formato dell'ora" },
    options: { format: { "12h": "12 ore", "24h": "24 ore" } },
  },
};
