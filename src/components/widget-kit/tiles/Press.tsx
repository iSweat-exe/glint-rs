import { motion } from "motion/react";
import type { CSSProperties, ReactNode } from "react";
import { useUi } from "../../../store/ui";
import { motion as m } from "../../../styles/tokens";

interface Props {
  /** Gallery preview: a plain span (the card itself is the button). */
  still?: boolean;
  className?: string;
  style?: CSSProperties;
  label: string;
  onClick?: () => void;
  children: ReactNode;
}

/** A widget's own button: springs on press, does nothing in edit mode (clicks resize there). */
export function Press({ still, className, style, label, onClick, children }: Props) {
  if (still || !onClick) {
    return (
      <span className={className} style={style} aria-hidden={still || undefined}>
        {children}
      </span>
    );
  }
  return (
    <motion.button
      className={className}
      style={style}
      aria-label={label}
      title={label}
      whileTap={{ scale: 0.9 }}
      transition={m.spring}
      onClick={(e) => {
        if (useUi.getState().editMode) return;
        e.stopPropagation();
        onClick();
      }}
    >
      {children}
    </motion.button>
  );
}

/** True while the dock is in edit mode (widget gestures stand down then). */
export const editing = () => useUi.getState().editMode;
