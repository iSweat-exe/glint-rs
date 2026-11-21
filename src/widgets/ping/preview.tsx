import type { WidgetProps } from "../types";
import type { Sample } from "./stats";
import { PingView } from "./view";

// A steady line around 18 ms with a small spike and one lost echo.
const SAMPLES: Sample[] = Array.from({ length: 120 }, (_, i) => ({
  at: i * 1000,
  rtt: i === 87 ? null : 17 + ((i * 7) % 5) + (i > 96 && i < 102 ? 14 : 0),
}));

export default function PingPreview({ size }: WidgetProps) {
  return <PingView samples={SAMPLES} target="1.1.1.1" error={null} size={size} net={{ down: 2_400_000, up: 310_000 }} />;
}
