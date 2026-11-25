/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Tâches",
    description: "Votre prochaine tâche ouverte avec un anneau de progression ; cochez-la depuis le dock.",
    keywords: ["tâches", "à faire", "liste", "checklist", "rappels"],
    settings: { items: "Tâches, une par ligne" },
    placeholders: { items: "Acheter du lait\nAppeler Sam" },
  },
  de: {
    name: "Aufgaben",
    description: "Deine nächste offene Aufgabe mit Fortschrittsring; hak sie im Dock ab.",
    keywords: ["aufgaben", "to-do", "checkliste", "liste", "erinnerungen"],
    settings: { items: "Aufgaben, eine pro Zeile" },
    placeholders: { items: "Milch kaufen\nSam anrufen" },
  },
  es: {
    name: "Tareas",
    description: "Tu próxima tarea pendiente con un anillo de progreso; márcala desde el dock.",
    keywords: ["tareas", "pendientes", "lista", "checklist", "recordatorios"],
    settings: { items: "Tareas, una por línea" },
    placeholders: { items: "Comprar leche\nLlamar a Sam" },
  },
  it: {
    name: "Promemoria",
    description: "La tua prossima attività aperta con un anello di avanzamento; spuntala dal dock.",
    keywords: ["attività", "da fare", "checklist", "elenco", "promemoria"],
    settings: { items: "Attività, una per riga" },
    placeholders: { items: "Comprare il latte\nChiamare Sam" },
  },
};
