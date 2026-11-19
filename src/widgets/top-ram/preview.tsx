import type { WidgetProps } from "../types";
import { bytes, TopView } from "../top-cpu/view";

export default function Preview(_: WidgetProps) {
  return (
    <TopView
      still
      empty=""
      format={bytes}
      rows={[
        { name: "Google Chrome", path: "", value: 2.4e9, color: "#1a73e8" },
        { name: "Visual Studio Code", path: "", value: 812e6, color: "#0078d4" },
        { name: "Spotify", path: "", value: 340e6, color: "#1db954" },
      ]}
    />
  );
}
