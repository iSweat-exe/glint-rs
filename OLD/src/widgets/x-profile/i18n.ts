/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Profil X",
    description: "Les abonnés de votre compte X.",
    keywords: ["twitter", "abonnés", "réseau social"],
    settings: { user: "Nom d'utilisateur", token: "Jeton bearer de l'API" },
    placeholders: { user: "votrenom" },
    help: { token: "Depuis le portail développeur X (une app avec accès en lecture)." },
  },
  de: {
    name: "X-Profil",
    description: "Follower deines X-Kontos.",
    keywords: ["twitter", "follower", "social media"],
    settings: { user: "Benutzername", token: "API-Bearer-Token" },
    placeholders: { user: "deinname" },
    help: { token: "Aus dem X-Entwicklerportal (eine App mit Lesezugriff)." },
  },
  es: {
    name: "Perfil de X",
    description: "Seguidores de tu cuenta de X.",
    keywords: ["twitter", "seguidores", "redes sociales"],
    settings: { user: "Nombre de usuario", token: "Token bearer de la API" },
    placeholders: { user: "tunombre" },
    help: { token: "Desde el portal de desarrolladores de X (una app con acceso de lectura)." },
  },
  it: {
    name: "Profilo X",
    description: "I follower del tuo account X.",
    keywords: ["twitter", "follower", "social"],
    settings: { user: "Nome utente", token: "Token bearer dell'API" },
    placeholders: { user: "tuonome" },
    help: { token: "Dal portale sviluppatori di X (un'app con accesso in lettura)." },
  },
};
