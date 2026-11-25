/** Name, description, keywords and settings labels of this widget in every language but English (see ../i18n.ts). */
import type { ManifestTexts } from "../i18n";

export const manifestText: ManifestTexts = {
  fr: {
    name: "Minuteur de concentration",
    description: "Des sessions de concentration et des pauses, lancées et passées depuis la barre.",
    keywords: ["concentration", "minuteur", "pomodoro", "pause", "travail"],
    settings: { focus: "Concentration (min)", short: "Pause courte (min)", long: "Pause longue (min)", rounds: "Sessions" },
  },
  de: {
    name: "Fokus-Timer",
    description: "Fokusrunden und Pausen, die du in der Leiste startest und überspringst.",
    keywords: ["fokus", "timer", "pomodoro", "pause", "arbeit"],
    settings: { focus: "Fokus (Min.)", short: "Kurze Pause (Min.)", long: "Lange Pause (Min.)", rounds: "Runden" },
  },
  es: {
    name: "Temporizador de concentración",
    description: "Rondas de concentración y descansos que inicias y saltas desde la barra.",
    keywords: ["concentración", "temporizador", "pomodoro", "descanso", "trabajo"],
    settings: { focus: "Concentración (min)", short: "Descanso corto (min)", long: "Descanso largo (min)", rounds: "Rondas" },
  },
  it: {
    name: "Timer concentrazione",
    description: "Sessioni di concentrazione e pause che avvii e salti dalla barra.",
    keywords: ["concentrazione", "timer", "pomodoro", "pausa", "lavoro"],
    settings: { focus: "Concentrazione (min)", short: "Pausa breve (min)", long: "Pausa lunga (min)", rounds: "Sessioni" },
  },
};
