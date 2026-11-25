/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Aperçu GitHub",
    description: "Notifications, pull requests ouvertes et étoiles.",
    keywords: ["notifications", "pull requests", "étoiles", "git"],
    settings: { user: "Nom d'utilisateur", token: "Jeton d'accès personnel" },
    placeholders: { user: "votrenom" },
    help: { token: "Nécessaire pour les notifications et les pull requests ; les étoiles sont publiques." },
  },
  de: {
    name: "GitHub-Übersicht",
    description: "Benachrichtigungen, offene Pull-Requests und Sterne.",
    keywords: ["benachrichtigungen", "pull requests", "sterne", "git"],
    settings: { user: "Benutzername", token: "Persönliches Zugriffstoken" },
    placeholders: { user: "deinname" },
    help: { token: "Nötig für Benachrichtigungen und Pull-Requests; Sterne sind öffentlich." },
  },
  es: {
    name: "Resumen de GitHub",
    description: "Notificaciones, pull requests abiertas y estrellas.",
    keywords: ["notificaciones", "pull requests", "estrellas", "git"],
    settings: { user: "Nombre de usuario", token: "Token de acceso personal" },
    placeholders: { user: "tunombre" },
    help: { token: "Necesario para las notificaciones y las pull requests; las estrellas son públicas." },
  },
  it: {
    name: "Panoramica GitHub",
    description: "Notifiche, pull request aperte e stelle.",
    keywords: ["notifiche", "pull request", "stelle", "git"],
    settings: { user: "Nome utente", token: "Token di accesso personale" },
    placeholders: { user: "tuonome" },
    help: { token: "Serve per notifiche e pull request; le stelle sono pubbliche." },
  },
};
