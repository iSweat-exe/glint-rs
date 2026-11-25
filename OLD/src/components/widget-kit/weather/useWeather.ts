import { useWidgetData } from "../../../data/useWidgetData";

/** Live weather for widgets: the shared `weather` source. */
export function useWeather() {
  return useWidgetData("weather");
}
