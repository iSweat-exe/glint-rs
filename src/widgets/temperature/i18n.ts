/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Température",
    description: "La température du processeur en jauge, avec la charge du processeur et de la mémoire à côté.",
    keywords: ["processeur", "chaleur", "thermique", "degrés", "mémoire", "charge"],
  },
  de: {
    name: "Temperatur",
    description: "Die CPU-Temperatur als Anzeige, daneben CPU- und Speicherauslastung.",
    keywords: ["cpu", "wärme", "thermisch", "grad", "ram", "auslastung"],
  },
  es: {
    name: "Temperatura",
    description: "La temperatura de la CPU como indicador, con la carga de CPU y memoria al lado.",
    keywords: ["cpu", "calor", "térmico", "grados", "ram", "carga"],
  },
  it: {
    name: "Temperatura",
    description: "La temperatura della CPU come indicatore, con il carico di CPU e memoria accanto.",
    keywords: ["cpu", "calore", "termico", "gradi", "ram", "carico"],
  },
};
