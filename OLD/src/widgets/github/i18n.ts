/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "GitHub",
    description: "Notifications GitHub non lues.",
    keywords: ["notifications", "git", "code", "boîte de réception"],
    settings: { user: "Nom d'utilisateur", token: "Jeton d'accès personnel" },
    placeholders: { user: "votrenom" },
    help: { token: "github.com > Settings > Developer settings > Tokens, avec la portée notifications." },
  },
  de: {
    name: "GitHub",
    description: "Ungelesene GitHub-Benachrichtigungen.",
    keywords: ["benachrichtigungen", "git", "code", "posteingang"],
    settings: { user: "Benutzername", token: "Persönliches Zugriffstoken" },
    placeholders: { user: "deinname" },
    help: { token: "github.com > Settings > Developer settings > Tokens, mit dem Scope notifications." },
  },
  es: {
    name: "GitHub",
    description: "Notificaciones de GitHub sin leer.",
    keywords: ["notificaciones", "git", "código", "bandeja de entrada"],
    settings: { user: "Nombre de usuario", token: "Token de acceso personal" },
    placeholders: { user: "tunombre" },
    help: { token: "github.com > Settings > Developer settings > Tokens, con el ámbito notifications." },
  },
  it: {
    name: "GitHub",
    description: "Notifiche GitHub non lette.",
    keywords: ["notifiche", "git", "codice", "posta in arrivo"],
    settings: { user: "Nome utente", token: "Token di accesso personale" },
    placeholders: { user: "tuonome" },
    help: { token: "github.com > Settings > Developer settings > Tokens, con l'ambito notifications." },
  },
};
