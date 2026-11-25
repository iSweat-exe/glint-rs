/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Crypto",
    description: "Le prix d'une crypto, sa variation sur 24 heures et la courbe du jour, depuis Binance.",
    keywords: ["bitcoin", "btc", "eth", "binance", "prix", "crypto-monnaie"],
    settings: { symbol: "Paire (Binance)" },
  },
  de: {
    name: "Krypto",
    description: "Der Kurs einer Kryptowährung, die Veränderung über 24 Stunden und der Tagesverlauf, von Binance.",
    keywords: ["bitcoin", "btc", "eth", "binance", "kurs", "coin"],
    settings: { symbol: "Paar (Binance)" },
  },
  es: {
    name: "Cripto",
    description: "El precio de una criptomoneda, su variación en 24 horas y la curva del día, desde Binance.",
    keywords: ["bitcoin", "btc", "eth", "binance", "precio", "moneda"],
    settings: { symbol: "Par (Binance)" },
  },
  it: {
    name: "Cripto",
    description: "Il prezzo di una criptovaluta, la variazione in 24 ore e la curva del giorno, da Binance.",
    keywords: ["bitcoin", "btc", "eth", "binance", "prezzo", "moneta"],
    settings: { symbol: "Coppia (Binance)" },
  },
};
