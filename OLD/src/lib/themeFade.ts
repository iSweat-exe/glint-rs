/**
 * Cross-fades the light/dark switch. Call it in the same task as the change
 * (before or after setting `data-theme`, or from the colour-scheme media
 * listener): the class and the new colours land in one style recalculation,
 * so every colour transitions from its old value. See `.theme-fade` in
 * global.css.
 */
const HOLD_MS = 420;
let timer: ReturnType<typeof setTimeout> | undefined;

export function fadeTheme() {
  if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  const root = document.documentElement;
  root.classList.add("theme-fade");
  clearTimeout(timer);
  timer = setTimeout(() => root.classList.remove("theme-fade"), HOLD_MS);
}

/** Fades OS-driven switches (theme set to "system"). Returns the unsubscribe. */
export function fadeOnSystemThemeChange(): () => void {
  const mq = window.matchMedia("(prefers-color-scheme: dark)");
  const on = () => {
    if (!document.documentElement.dataset.theme) fadeTheme();
  };
  mq.addEventListener("change", on);
  return () => mq.removeEventListener("change", on);
}
