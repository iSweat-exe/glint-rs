import { Ring } from "../../components/widget-kit/Ring";
import { Press } from "../../components/widget-kit/tiles/Press";
import { IconTile } from "../../components/widget-kit/tiles/Tiles";
import type { BluetoothDevice, BluetoothState } from "../../lib/tauri";
import type { SizeKey } from "../types";
import { DeviceGlyph, Wireless } from "./glyphs";
import { EMPTY_LINE, emptyReason, LOW, levelColor, levelText, pick } from "./model";
import s from "./styles.module.css";

/** Three rings fit across a medium tile (136 px) with room between them. */
const SLOTS: Record<SizeKey, number> = { small: 1, medium: 3, large: 3, xlarge: 3 };

const describe = (d: BluetoothDevice) => `${d.name}: ${d.battery === null ? "battery not reported" : `${d.battery}%`}`;

function DeviceRing({ device, ring, glyph, stroke, inside }: { device: BluetoothDevice; ring: number; glyph: number; stroke: number; inside?: boolean }) {
  return (
    <Ring value={device.battery ?? 0} size={ring} stroke={stroke} color={levelColor(device)} track="var(--c-fill-strong)">
      <span className={s.stack}>
        <DeviceGlyph kind={device.kind} size={glyph} />
        {inside && <span className={`${s.inside} tnum`}>{levelText(device)}</span>}
      </span>
    </Ring>
  );
}

export function BluetoothView({ size, state, onSettings, still }: { size: SizeKey; state: BluetoothState | null; onSettings?: () => void; still?: boolean }) {
  const empty = emptyReason(state);
  if (empty) {
    return <IconTile size={size} icon={<Wireless size={20} off={empty === "off"} />} label="Bluetooth" status={EMPTY_LINE[empty]} onClick={onSettings} still={still} />;
  }

  const shown = pick(state!.devices, SLOTS[size]);
  const label = `Bluetooth settings. ${shown.map(describe).join(". ")}`;
  const root = `surface ${s.root} ${s[size] ?? ""}`;

  // One device: the ring with the level inside, and on medium its name beside it.
  const [d] = shown;
  if (shown.length === 1 && d) {
    return (
      <Press still={still} label={label} onClick={onSettings} className={`${root} ${s.single}`}>
        <span className={s.ring} title={describe(d)}>
          <DeviceRing device={d} ring={50} glyph={size === "small" ? 14 : 18} stroke={5} inside={size === "small"} />
        </span>
        {size !== "small" && (
          <span className={s.text}>
            <strong className="tnum">{levelText(d)}</strong>
            <span className={s.name}>{d.name}</span>
            <span>{d.battery !== null && d.battery <= LOW ? "Low battery" : "Connected"}</span>
          </span>
        )}
      </Press>
    );
  }

  // Several: one ring per device, the level under it.
  return (
    <Press still={still} label={label} onClick={onSettings} className={`${root} ${s.many}`}>
      {shown.map((d) => (
        <span key={d.id} className={s.cell} title={describe(d)}>
          <DeviceRing device={d} ring={36} glyph={15} stroke={4} />
          <span className={`${s.level} tnum`}>{levelText(d)}</span>
        </span>
      ))}
    </Press>
  );
}
