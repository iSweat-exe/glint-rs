/**
 * This widget's translations, kept in its own folder (see ../i18n.ts): the
 * manifest texts for every language but English, and the strings its view shows.
 */
import { localStrings } from "../../i18n";
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Appareils Bluetooth",
    description: "Batterie de vos casques, souris, claviers et manettes connectés.",
    keywords: ["bluetooth", "batterie", "casque", "micro-casque", "écouteurs", "souris", "clavier", "manette", "gamepad", "sans fil"],
  },
  de: {
    name: "Bluetooth-Geräte",
    description: "Akkustand deiner verbundenen Kopfhörer, Maus, Tastatur und Controller.",
    keywords: ["bluetooth", "akku", "kopfhörer", "headset", "ohrhörer", "maus", "tastatur", "controller", "gamepad", "kabellos"],
  },
  es: {
    name: "Dispositivos Bluetooth",
    description: "Batería de tus auriculares, ratón, teclado y mandos conectados.",
    keywords: ["bluetooth", "batería", "auriculares", "diadema", "auriculares inalámbricos", "ratón", "teclado", "mando", "gamepad", "inalámbrico"],
  },
  it: {
    name: "Dispositivi Bluetooth",
    description: "Batteria di cuffie, mouse, tastiera e controller connessi.",
    keywords: ["bluetooth", "batteria", "cuffie", "headset", "auricolari", "mouse", "tastiera", "controller", "gamepad", "senza fili"],
  },
};

export const ui = localStrings({
  en: {
    loading: "Reading…",
    noAdapter: "No adapter",
    off: "Turned off",
    noPaired: "No devices paired",
    noneConnected: "Nothing connected",
    batteryNotReported: "battery not reported",
    device: "{name}: {level}",
    settingsAria: "Bluetooth settings. {devices}",
    lowBattery: "Low battery",
    connected: "Connected",
  },
  fr: {
    loading: "Lecture…",
    noAdapter: "Aucun adaptateur",
    off: "Désactivé",
    noPaired: "Aucun appareil associé",
    noneConnected: "Rien de connecté",
    batteryNotReported: "batterie non signalée",
    device: "{name} : {level}",
    settingsAria: "Paramètres Bluetooth. {devices}",
    lowBattery: "Batterie faible",
    connected: "Connecté",
  },
  de: {
    loading: "Lese…",
    noAdapter: "Kein Adapter",
    off: "Ausgeschaltet",
    noPaired: "Keine Geräte gekoppelt",
    noneConnected: "Nichts verbunden",
    batteryNotReported: "Akkustand nicht gemeldet",
    device: "{name}: {level}",
    settingsAria: "Bluetooth-Einstellungen. {devices}",
    lowBattery: "Akku schwach",
    connected: "Verbunden",
  },
  es: {
    loading: "Leyendo…",
    noAdapter: "Sin adaptador",
    off: "Desactivado",
    noPaired: "No hay dispositivos emparejados",
    noneConnected: "Nada conectado",
    batteryNotReported: "batería no informada",
    device: "{name}: {level}",
    settingsAria: "Ajustes de Bluetooth. {devices}",
    lowBattery: "Batería baja",
    connected: "Conectado",
  },
  it: {
    loading: "Lettura…",
    noAdapter: "Nessun adattatore",
    off: "Disattivato",
    noPaired: "Nessun dispositivo associato",
    noneConnected: "Niente connesso",
    batteryNotReported: "batteria non segnalata",
    device: "{name}: {level}",
    settingsAria: "Impostazioni Bluetooth. {devices}",
    lowBattery: "Batteria scarica",
    connected: "Connesso",
  },
});
