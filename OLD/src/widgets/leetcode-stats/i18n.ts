/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Statistiques LeetCode",
    description: "Problèmes résolus et votre série.",
    keywords: ["leetcode", "algorithmes", "programmation", "série", "entretien"],
    settings: { user: "Nom d'utilisateur LeetCode" },
    placeholders: { user: "votrenom" },
  },
  de: {
    name: "LeetCode-Statistik",
    description: "Gelöste Aufgaben und deine Serie.",
    keywords: ["leetcode", "algorithmen", "programmieren", "serie", "vorstellungsgespräch"],
    settings: { user: "LeetCode-Benutzername" },
    placeholders: { user: "deinname" },
  },
  es: {
    name: "Estadísticas de LeetCode",
    description: "Problemas resueltos y tu racha.",
    keywords: ["leetcode", "algoritmos", "programación", "racha", "entrevista"],
    settings: { user: "Nombre de usuario de LeetCode" },
    placeholders: { user: "tunombre" },
  },
  it: {
    name: "Statistiche LeetCode",
    description: "Problemi risolti e la tua serie.",
    keywords: ["leetcode", "algoritmi", "programmazione", "serie", "colloquio"],
    settings: { user: "Nome utente LeetCode" },
    placeholders: { user: "tuonome" },
  },
};
