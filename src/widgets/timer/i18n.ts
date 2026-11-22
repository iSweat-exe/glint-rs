/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Minuteur",
    description: "Un compte à rebours qui démarre en un clic.",
    keywords: ["compte à rebours", "minutes", "alarme", "cuisine"],
    settings: { minutes: "Minutes" },
  },
  de: {
    name: "Timer",
    description: "Ein Countdown, der mit einem Klick startet.",
    keywords: ["countdown", "minuten", "wecker", "küche"],
    settings: { minutes: "Minuten" },
  },
  es: {
    name: "Temporizador",
    description: "Una cuenta atrás que empieza con un clic.",
    keywords: ["cuenta atrás", "minutos", "alarma", "cocina"],
    settings: { minutes: "Minutos" },
  },
  it: {
    name: "Timer",
    description: "Un conto alla rovescia che parte con un clic.",
    keywords: ["conto alla rovescia", "minuti", "sveglia", "cucina"],
    settings: { minutes: "Minuti" },
  },
};
