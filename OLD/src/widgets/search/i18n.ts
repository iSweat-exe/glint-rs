/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Recherche",
    description: "Chercher sur le web, ou taper le chemin d'un dossier pour l'ouvrir.",
    keywords: ["web", "google", "chercher", "dossier", "chemin"],
    settings: { engine: "Rechercher avec" },
  },
  de: {
    name: "Suche",
    description: "Im Web suchen oder einen Ordnerpfad eingeben, um ihn zu öffnen.",
    keywords: ["web", "google", "suchen", "ordner", "pfad"],
    settings: { engine: "Suchen mit" },
  },
  es: {
    name: "Búsqueda",
    description: "Busca en la web o escribe la ruta de una carpeta para abrirla.",
    keywords: ["web", "google", "buscar", "carpeta", "ruta"],
    settings: { engine: "Buscar con" },
  },
  it: {
    name: "Ricerca",
    description: "Cerca sul web, o digita il percorso di una cartella per aprirla.",
    keywords: ["web", "google", "cerca", "cartella", "percorso"],
    settings: { engine: "Cerca con" },
  },
};
