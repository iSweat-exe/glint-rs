/**
 * This widget's translations, kept in its own folder (see ../i18n.ts): the
 * manifest texts for every language but English, and the strings its view shows.
 */
import { localStrings } from "../../i18n";
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Historique du Presse-papiers",
    description: "Ce que vous avez copié récemment, depuis l'historique du Presse-papiers Windows. Cliquez pour le copier à nouveau, l'épingler ou le supprimer.",
    keywords: ["presse-papiers", "copier", "coller", "historique", "win+v", "extraits"],
  },
  de: {
    name: "Zwischenablageverlauf",
    description: "Was du zuletzt kopiert hast, aus dem Zwischenablageverlauf von Windows. Klicke darauf, um es erneut zu kopieren, anzuheften oder zu löschen.",
    keywords: ["zwischenablage", "kopieren", "einfügen", "verlauf", "win+v", "schnipsel"],
  },
  es: {
    name: "Historial del Portapapeles",
    description: "Lo que copiaste recientemente, del historial del Portapapeles de Windows. Haz clic para volver a copiarlo, fijarlo o eliminarlo.",
    keywords: ["portapapeles", "copiar", "pegar", "historial", "win+v", "fragmentos"],
  },
  it: {
    name: "Cronologia Appunti",
    description: "Ciò che hai copiato di recente, dalla cronologia Appunti di Windows. Fai clic per copiarlo di nuovo, fissarlo o eliminarlo.",
    keywords: ["appunti", "copia", "incolla", "cronologia", "win+v", "frammenti"],
  },
};

export const ui = localStrings({
  en: { label: "Clipboard" },
  fr: { label: "Presse-papiers" },
  de: { label: "Zwischenablage" },
  es: { label: "Portapapeles" },
  it: { label: "Appunti" },
});
