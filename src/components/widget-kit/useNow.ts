import { useContext, useEffect, useState } from "react";
import { WidgetRuntimeContext } from "../../data/useWidgetData";

/**
 * Current time, re-rendering on each `unit` boundary (second or minute) so
 * clocks flip exactly on time. Stops ticking while the widget is inactive.
 */
export function useNow(unit: "second" | "minute" = "minute"): Date {
  const { active } = useContext(WidgetRuntimeContext);
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    if (!active) return;
    const step = unit === "second" ? 1000 : 60_000;
    let timer: ReturnType<typeof setTimeout>;
    const tick = () => {
      const d = new Date();
      setNow(d);
      timer = setTimeout(tick, step - (d.getTime() % step) + 15);
    };
    tick();
    return () => clearTimeout(timer);
  }, [active, unit]);
  return now;
}
