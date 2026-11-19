import { useMemo } from "react";
import { useLayout } from "../store/layout";
import { barMetrics } from "../styles/tokens";

/** Current bar geometry (small / normal / full), from the persisted setting. */
export function useBarMetrics() {
  const size = useLayout((l) => l.settings.barSize);
  return useMemo(() => barMetrics(size ?? "normal"), [size]);
}
