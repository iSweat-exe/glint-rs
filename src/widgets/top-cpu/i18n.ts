/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Top processeur",
    description: "Les trois apps qui utilisent le plus le processeur en ce moment ; un clic ouvre le Gestionnaire des tâches.",
    keywords: ["processus", "gestionnaire des tâches", "charge", "utilisation"],
  },
  de: {
    name: "Top-CPU",
    description: "Die drei Apps mit der höchsten CPU-Last gerade; ein Klick öffnet den Task-Manager.",
    keywords: ["prozesse", "task-manager", "auslastung", "nutzung"],
  },
  es: {
    name: "Top CPU",
    description: "Las tres apps que más CPU usan ahora; un clic abre el Administrador de tareas.",
    keywords: ["procesos", "administrador de tareas", "carga", "uso"],
  },
  it: {
    name: "Top CPU",
    description: "Le tre app che usano più CPU in questo momento; un clic apre Gestione attività.",
    keywords: ["processi", "gestione attività", "carico", "utilizzo"],
  },
};
