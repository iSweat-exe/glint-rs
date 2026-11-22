/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "YouTube",
    description: "Les abonnés de votre chaîne YouTube, via votre propre clé d'API.",
    keywords: ["abonnés", "chaîne", "vidéo", "réseau social"],
    settings: { channel: "Identifiant de la chaîne", key: "Clé YouTube Data API" },
    placeholders: { channel: "@votrechaine" },
    help: { key: "Console Google Cloud > APIs > YouTube Data API v3 > Identifiants." },
  },
  de: {
    name: "YouTube",
    description: "Abonnenten deines YouTube-Kanals, über deinen eigenen API-Schlüssel.",
    keywords: ["abonnenten", "kanal", "video", "social media"],
    settings: { channel: "Kanal-Handle", key: "YouTube-Data-API-Schlüssel" },
    placeholders: { channel: "@deinkanal" },
    help: { key: "Google Cloud Console > APIs > YouTube Data API v3 > Anmeldedaten." },
  },
  es: {
    name: "YouTube",
    description: "Suscriptores de tu canal de YouTube, con tu propia clave de API.",
    keywords: ["suscriptores", "canal", "vídeo", "redes sociales"],
    settings: { channel: "Identificador del canal", key: "Clave de YouTube Data API" },
    placeholders: { channel: "@tucanal" },
    help: { key: "Consola de Google Cloud > APIs > YouTube Data API v3 > Credenciales." },
  },
  it: {
    name: "YouTube",
    description: "Gli iscritti al tuo canale YouTube, con la tua chiave API.",
    keywords: ["iscritti", "canale", "video", "social"],
    settings: { channel: "Handle del canale", key: "Chiave YouTube Data API" },
    placeholders: { channel: "@iltuocanale" },
    help: { key: "Console Google Cloud > API > YouTube Data API v3 > Credenziali." },
  },
};
