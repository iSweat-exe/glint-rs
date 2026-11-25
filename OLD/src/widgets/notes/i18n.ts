/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Notes",
    description: "Votre dernière note, à un clic de l'édition.",
    keywords: ["mémo", "texte", "noter", "brouillon"],
    settings: { note: "Note (la première ligne est son titre)" },
    placeholders: { note: "Notes de réunion\nDiscuter du calendrier de lancement et désigner les responsables." },
  },
  de: {
    name: "Notizen",
    description: "Deine letzte Notiz, einen Klick vom Bearbeiten entfernt.",
    keywords: ["memo", "text", "notieren", "notizblock"],
    settings: { note: "Notiz (die erste Zeile ist der Titel)" },
    placeholders: { note: "Besprechungsnotizen\nZeitplan für den Launch besprechen und Verantwortliche festlegen." },
  },
  es: {
    name: "Notas",
    description: "Tu última nota, a un clic de editarla.",
    keywords: ["memo", "texto", "apuntar", "borrador"],
    settings: { note: "Nota (la primera línea es el título)" },
    placeholders: { note: "Notas de la reunión\nHablar del calendario de lanzamiento y asignar responsables." },
  },
  it: {
    name: "Note",
    description: "La tua ultima nota, a un clic dalla modifica.",
    keywords: ["memo", "testo", "appunti", "bozza"],
    settings: { note: "Nota (la prima riga è il titolo)" },
    placeholders: { note: "Note della riunione\nDiscutere il calendario del lancio e assegnare i responsabili." },
  },
};
