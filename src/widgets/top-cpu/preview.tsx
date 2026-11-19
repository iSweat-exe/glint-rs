import type { WidgetProps } from "../types";
import { pct, TopView } from "./view";

export default function Preview(_: WidgetProps) {
  return (
    <TopView
      still
      empty=""
      format={pct}
      rows={[
        { name: "Google Chrome", path: "", value: 15, color: "#1a73e8" },
        { name: "Visual Studio Code", path: "", value: 6.2, color: "#0078d4" },
        { name: "Spotify", path: "", value: 1.4, color: "#1db954" },
      ]}
    />
  );
}
