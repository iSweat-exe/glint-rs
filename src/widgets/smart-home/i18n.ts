/**
 * This widget's translations, kept in its own folder (see ../i18n.ts): the
 * manifest texts for every language but English, and the strings its view shows.
 */
import { localStrings } from "../../i18n";
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Maison connectée",
    description: "Lampes, prises et capteurs de Home Assistant ou Philips Hue, sur votre réseau local.",
    keywords: ["home assistant", "hue", "philips", "lumières", "lampe", "prise", "capteur", "maison connectée", "domotique", "iot"],
  },
  de: {
    name: "Smart Home",
    description: "Lampen, Steckdosen und Sensoren von Home Assistant oder Philips Hue, im lokalen Netzwerk.",
    keywords: ["home assistant", "hue", "philips", "lichter", "lampe", "steckdose", "sensor", "smart home", "hausautomation", "iot"],
  },
  es: {
    name: "Casa inteligente",
    description: "Luces, enchufes y sensores de Home Assistant o Philips Hue, en tu red local.",
    keywords: ["home assistant", "hue", "philips", "luces", "lámpara", "enchufe", "sensor", "casa inteligente", "domótica", "iot"],
  },
  it: {
    name: "Casa intelligente",
    description: "Luci, prese e sensori da Home Assistant o Philips Hue, sulla tua rete locale.",
    keywords: ["home assistant", "hue", "philips", "luci", "lampada", "presa", "sensore", "casa intelligente", "domotica", "iot"],
  },
};

export const ui = localStrings({
  en: {
    title: "Smart Home",
    chooseHint: "Click to choose devices",
    loading: "Loading…",
    gone: "This device is gone from Home Assistant or Hue. Choose devices again in the panel.",
    missing: "Missing",
    label: "{name}: {state}{action}{dim}",
    turnOn: ". Click to turn on",
    turnOff: ". Click to turn off",
    scrollDim: ", scroll to dim",
  },
  fr: {
    title: "Maison connectée",
    chooseHint: "Cliquez pour choisir des appareils",
    loading: "Chargement…",
    gone: "Cet appareil n'existe plus dans Home Assistant ou Hue. Choisissez à nouveau les appareils dans le panneau.",
    missing: "Introuvable",
    label: "{name} : {state}{action}{dim}",
    turnOn: ". Cliquez pour allumer",
    turnOff: ". Cliquez pour éteindre",
    scrollDim: ", faites défiler pour varier la luminosité",
  },
  de: {
    title: "Smart Home",
    chooseHint: "Klicken, um Geräte auszuwählen",
    loading: "Wird geladen…",
    gone: "Dieses Gerät ist in Home Assistant oder Hue nicht mehr vorhanden. Wähle die Geräte im Panel erneut aus.",
    missing: "Fehlt",
    label: "{name}: {state}{action}{dim}",
    turnOn: ". Klicken, um einzuschalten",
    turnOff: ". Klicken, um auszuschalten",
    scrollDim: ", zum Dimmen scrollen",
  },
  es: {
    title: "Casa inteligente",
    chooseHint: "Haz clic para elegir dispositivos",
    loading: "Cargando…",
    gone: "Este dispositivo ya no está en Home Assistant ni en Hue. Vuelve a elegir los dispositivos en el panel.",
    missing: "No encontrado",
    label: "{name}: {state}{action}{dim}",
    turnOn: ". Haz clic para encender",
    turnOff: ". Haz clic para apagar",
    scrollDim: ", desplázate para atenuar",
  },
  it: {
    title: "Casa intelligente",
    chooseHint: "Clicca per scegliere i dispositivi",
    loading: "Caricamento…",
    gone: "Questo dispositivo non è più in Home Assistant o Hue. Scegli di nuovo i dispositivi nel pannello.",
    missing: "Mancante",
    label: "{name}: {state}{action}{dim}",
    turnOn: ". Clicca per accendere",
    turnOff: ". Clicca per spegnere",
    scrollDim: ", scorri per attenuare",
  },
});
