import { useRef, type KeyboardEvent, type ReactNode } from "react";
import { useUi } from "../../../store/ui";
import { editing } from "./Press";

interface Props {
  value: string;
  onChange: (v: string) => void;
  /** Enter. Return true to clear the field and give focus back. */
  onSubmit: (v: string) => boolean | void;
  placeholder: string;
  className?: string;
  /** Gallery preview: a static placeholder. */
  still?: boolean;
  /** Extra content after the field (a completion hint). */
  after?: ReactNode;
  mono?: boolean;
}

/**
 * Text field inside a dock widget. The dock window never takes keyboard
 * focus by itself, so clicking the field asks for it (`typing`) first, and
 * gives it back on Escape, Enter or when the field loses focus.
 */
export function DockInput({ value, onChange, onSubmit, placeholder, className, still, after, mono }: Props) {
  const ref = useRef<HTMLInputElement>(null);
  const style = { fontFamily: mono ? "ui-monospace, 'Cascadia Mono', Consolas, monospace" : undefined };
  if (still) {
    return (
      <span className={className} style={{ ...style, color: "var(--c-text-secondary)" }}>
        {placeholder}
      </span>
    );
  }
  const done = () => {
    ref.current?.blur();
    useUi.getState().set({ typing: false });
  };
  const onKey = (e: KeyboardEvent<HTMLInputElement>) => {
    e.stopPropagation();
    if (e.key === "Escape") {
      onChange("");
      done();
    } else if (e.key === "Enter" && value.trim()) {
      if (onSubmit(value.trim())) {
        onChange("");
        done();
      }
    }
  };
  return (
    <>
      <input
        ref={ref}
        className={className}
        style={style}
        value={value}
        placeholder={placeholder}
        spellCheck={false}
        autoComplete="off"
        aria-label={placeholder}
        onPointerDown={(e) => {
          if (editing()) return;
          e.stopPropagation();
          if (!useUi.getState().typing) {
            e.preventDefault();
            useUi.getState().set({ typing: true, tip: null });
            // The window becomes focusable asynchronously: focus once it is.
            setTimeout(() => ref.current?.focus(), 80);
          }
        }}
        onChange={(e) => onChange(e.target.value)}
        onKeyDown={onKey}
        onBlur={() => useUi.getState().set({ typing: false })}
      />
      {after}
    </>
  );
}
