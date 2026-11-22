/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "TikTok",
    description: "Les abonnés de votre profil TikTok.",
    keywords: ["abonnés", "réseau social", "vidéo"],
    settings: { token: "Jeton d'accès" },
    help: { token: "Un jeton d'accès utilisateur avec la portée user.info.stats (TikTok for Developers)." },
  },
  de: {
    name: "TikTok",
    description: "Follower deines TikTok-Profils.",
    keywords: ["follower", "social media", "video"],
    settings: { token: "Zugriffstoken" },
    help: { token: "Ein Benutzer-Zugriffstoken mit dem Scope user.info.stats (TikTok for Developers)." },
  },
  es: {
    name: "TikTok",
    description: "Seguidores de tu perfil de TikTok.",
    keywords: ["seguidores", "redes sociales", "vídeo"],
    settings: { token: "Token de acceso" },
    help: { token: "Un token de acceso de usuario con el ámbito user.info.stats (TikTok for Developers)." },
  },
  it: {
    name: "TikTok",
    description: "I follower del tuo profilo TikTok.",
    keywords: ["follower", "social", "video"],
    settings: { token: "Token di accesso" },
    help: { token: "Un token di accesso utente con l'ambito user.info.stats (TikTok for Developers)." },
  },
};
