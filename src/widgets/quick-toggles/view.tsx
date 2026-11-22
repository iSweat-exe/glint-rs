import { motion } from "motion/react";
import type { ReactNode } from "react";
import type { RadiosState } from "../../lib/tauri";
import { motion as m } from "../../styles/tokens";
import type { SizeKey } from "../types";
import s from "./styles.module.css";
import { fmt, messages } from "../../i18n";

export type ToggleId = "wifi" | "bluetooth" | "airplane";

const WifiGlyph = () => (
  <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden>
    <path d="M2.5 9a14 14 0 0 1 19 0" />
    <path d="M5.5 12.5a9.5 9.5 0 0 1 13 0" />
    <path d="M8.6 15.8a5 5 0 0 1 6.8 0" />
    <circle cx="12" cy="19" r="1.2" fill="currentColor" stroke="none" />
  </svg>
);

const BluetoothGlyph = () => (
  <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
    <path d="m7 7 10 10-5 4V3l5 4L7 17" />
  </svg>
);

const ShareGlyph = () => (
  <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden>
    <path d="M10 14a4 4 0 0 0 5.66 0l3-3a4 4 0 0 0-5.66-5.66l-1 1" />
    <path d="M14 10a4 4 0 0 0-5.66 0l-3 3a4 4 0 0 0 5.66 5.66l1-1" />
  </svg>
);

const PlaneGlyph = () => (
  <svg viewBox="0 0 24 24" width="18" height="18" fill="currentColor" aria-hidden>
    <path d="M21.5 15.5v-1.6l-8-5V4a1.5 1.5 0 0 0-3 0v4.9l-8 5v1.6l8-2.4V18l-2.2 1.6V21l3.7-1 3.7 1v-1.4L13.5 18v-4.9z" />
  </svg>
);

const Chevron = () => (
  <svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
    <path d="m9 6 6 6-6 6" />
  </svg>
);

interface Props {
  size: SizeKey;
  state: RadiosState | null;
  busy: ToggleId | null;
  onToggle: (id: ToggleId, on: boolean) => void;
  onSettings: (uri: string) => void;
  /** Gallery preview: rendered without buttons (it sits inside the card's button). */
  still?: boolean;
}

interface ButtonProps {
  on: boolean;
  disabled?: boolean;
  label: string;
  onClick: () => void;
  /** Opens the matching Settings page (wide pills only). */
  onMore?: () => void;
  still?: boolean;
  children: ReactNode;
}

function Toggle({ on, disabled, label, onClick, still, children }: ButtonProps) {
  const B = still ? motion.span : motion.button;
  return (
    <B
      className={`${s.circle} ${on ? s.on : ""}`}
      aria-pressed={on}
      aria-label={label}
      title={label}
      disabled={disabled}
      whileTap={{ scale: 0.9 }}
      transition={m.spring}
      onClick={onClick}
    >
      {children}
    </B>
  );
}

function Pill({ on, disabled, label, onClick, onMore, still, children }: ButtonProps) {
  const B = still ? motion.span : motion.button;
  const More = still ? "span" : "button";
  return (
    <div className={`${s.pill} ${on ? s.on : ""}`} aria-disabled={disabled}>
      <B
        className={s.pillMain}
        aria-pressed={on}
        aria-label={label}
        title={label}
        disabled={disabled}
        whileTap={{ scale: 0.92 }}
        transition={m.spring}
        onClick={onClick}
      >
        {children}
      </B>
      <span className={s.pillDivider} />
      <More className={s.pillMore} aria-label={fmt(messages().widgets.toggleSettings, { label })} title={fmt(messages().widgets.toggleSettings, { label })} onClick={onMore}>
        <Chevron />
      </More>
    </div>
  );
}

/** Wi-Fi, Bluetooth, mobile hotspot, airplane mode. The large size adds a settings chevron. */
export function QuickTogglesView({ size, state, busy, onToggle, onSettings, still }: Props) {
  const wifi = !!state?.wifi;
  const bt = !!state?.bluetooth;
  const airplane = !!state?.airplane;
  const wide = size !== "medium";
  const Radio = wide ? Pill : Toggle;

  return (
    <div className={`surface ${s.root} ${wide ? s.wide : ""}`}>
      <Radio
        on={wifi}
        disabled={state?.wifi === null || busy === "wifi"}
        label="Wi-Fi"
        still={still}
        onClick={() => onToggle("wifi", !wifi)}
        onMore={() => onSettings("ms-settings:network-wifi")}
      >
        <WifiGlyph />
      </Radio>
      <Radio
        on={bt}
        disabled={state?.bluetooth === null || busy === "bluetooth"}
        label="Bluetooth"
        still={still}
        onClick={() => onToggle("bluetooth", !bt)}
        onMore={() => onSettings("ms-settings:bluetooth")}
      >
        <BluetoothGlyph />
      </Radio>
      <Toggle still={still} on={false} label={messages().widgets.hotspot} onClick={() => onSettings("ms-settings:network-mobilehotspot")}>
        <ShareGlyph />
      </Toggle>
      <Toggle still={still} on={airplane} disabled={busy === "airplane"} label={messages().widgets.airplane} onClick={() => onToggle("airplane", !airplane)}>
        <PlaneGlyph />
      </Toggle>
    </div>
  );
}
