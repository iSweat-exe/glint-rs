import type { SizeKey } from "../types";
import { batteryColor, type BatteryReading } from "../battery-ring/useBattery";
import s from "./styles.module.css";

/** 3×5 dot font, rows top to bottom, 3 bits each (left = 4). */
const FONT: Record<string, number[]> = {
  "0": [7, 5, 5, 5, 7],
  "1": [2, 6, 2, 2, 7],
  "2": [7, 1, 7, 4, 7],
  "3": [7, 1, 7, 1, 7],
  "4": [5, 5, 7, 1, 1],
  "5": [7, 4, 7, 1, 7],
  "6": [7, 4, 7, 5, 7],
  "7": [7, 1, 2, 2, 2],
  "8": [7, 5, 7, 5, 7],
  "9": [7, 5, 7, 1, 7],
  A: [2, 5, 7, 5, 5],
  C: [7, 4, 4, 4, 7],
};

function Digits({ text }: { text: string }) {
  return (
    <span className={s.digits} aria-label={text}>
      {[...text].map((ch, d) => (
        <span key={d} className={s.digit}>
          {(FONT[ch] ?? FONT["0"]!).flatMap((row, y) => [4, 2, 1].map((bit, x) => <i key={`${y}-${x}`} className={row & bit ? s.on : undefined} />))}
        </span>
      ))}
    </span>
  );
}

export function BatteryDotsView({ size, reading }: { size: SizeKey; reading: BatteryReading }) {
  const p = reading.percent ?? 100;
  const cols = size === "small" ? 7 : 14;
  const total = cols * 4;
  const lit = Math.round((p / 100) * total);
  // Fill from the bottom row up; the top partial row lights from the left.
  const on = (i: number) => {
    const row = Math.floor(i / cols);
    const fromBottom = (3 - row) * cols + (i % cols);
    return fromBottom < lit;
  };
  return (
    <div className={`surface ${s.root} ${s[size]}`} style={{ color: batteryColor(reading) }}>
      <Digits text={reading.percent === null ? "AC" : String(p)} />
      <span className={s.grid} style={{ gridTemplateColumns: `repeat(${cols}, 5px)` }} aria-hidden>
        {Array.from({ length: total }, (_, i) => (
          <i key={i} className={on(i) ? s.on : undefined} />
        ))}
      </span>
    </div>
  );
}
