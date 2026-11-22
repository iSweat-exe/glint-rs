/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Instagram",
    description: "Les abonnés de votre compte Instagram, avec un jeton officiel.",
    keywords: ["abonnés", "réseau social", "photos"],
    settings: { token: "Jeton d'accès" },
    help: { token: "Un jeton utilisateur de l'API Instagram (Graph) pour un compte professionnel." },
  },
  de: {
    name: "Instagram",
    description: "Follower deines Instagram-Kontos, mit offiziellem Token.",
    keywords: ["follower", "social media", "fotos"],
    settings: { token: "Zugriffstoken" },
    help: { token: "Ein Benutzertoken der Instagram API (Graph) für ein professionelles Konto." },
  },
  es: {
    name: "Instagram",
    description: "Seguidores de tu cuenta de Instagram, con un token oficial.",
    keywords: ["seguidores", "redes sociales", "fotos"],
    settings: { token: "Token de acceso" },
    help: { token: "Un token de usuario de la API de Instagram (Graph) para una cuenta profesional." },
  },
  it: {
    name: "Instagram",
    description: "I follower del tuo account Instagram, con un token ufficiale.",
    keywords: ["follower", "social", "foto"],
    settings: { token: "Token di accesso" },
    help: { token: "Un token utente dell'API di Instagram (Graph) per un account professionale." },
  },
};
