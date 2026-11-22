import { motion } from "motion/react";
import type { TrayItem } from "../../lib/tauri";
import { AppImage } from "../../components/dock/AppIcon";
import { motion as m } from "../../styles/tokens";
import type { SizeKey } from "../types";
import s from "./styles.module.css";
import { messages } from "../../i18n";

interface Props {
  size: SizeKey;
  items: TrayItem[];
  open: boolean;
  top: boolean;
  onToggle: () => void;
  /** Gallery preview: rendered without buttons (it sits inside the card's button). */
  still?: boolean;
}

export function TrayView({ size, items, open, top, onToggle, still }: Props) {
  const Root = still ? "div" : "button";
  const shown = size === "small" ? [] : items.slice(0, 2);
  return (
    <Root className={`surface ${s.root}`} onClick={still ? undefined : onToggle} aria-label={messages().widgets.systemTray} aria-expanded={open}>
      {shown.map((t, i) => (
        <span key={`${t.path}-${i}`} className={s.icon} title={t.name}>
          {t.icon ? <img src={t.icon} alt="" draggable={false} /> : <AppImage path={t.path} name={t.name} className={s.fallback} />}
        </span>
      ))}
      <motion.svg
        className={s.chevron}
        viewBox="0 0 24 24"
        width="20"
        height="20"
        fill="none"
        stroke="currentColor"
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
        animate={{ rotate: open !== top ? 180 : 0 }}
        transition={m.spring}
        aria-hidden
      >
        <path d="m6 14.5 6-6 6 6" />
      </motion.svg>
    </Root>
  );
}
