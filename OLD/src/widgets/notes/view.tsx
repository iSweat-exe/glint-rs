import { PencilSquare } from "../../components/widget-kit/tiles/icons";
import { Press } from "../../components/widget-kit/tiles/Press";
import s from "./styles.module.css";
import { messages } from "../../i18n";

/** A notepad: yellow header band over lined paper. */
export function NotesIcon({ size = 44 }: { size?: number }) {
  return (
    <svg viewBox="0 0 44 44" width={size} height={size} className={s.icon} aria-hidden>
      <defs>
        <linearGradient id="notes-top" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#ffe066" />
          <stop offset="1" stopColor="#f8c200" />
        </linearGradient>
        <linearGradient id="notes-paper" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#fbfbf9" />
          <stop offset="1" stopColor="#ecebe6" />
        </linearGradient>
        <clipPath id="notes-clip">
          <rect width="44" height="44" rx="10.5" />
        </clipPath>
      </defs>
      <g clipPath="url(#notes-clip)">
        <rect width="44" height="44" fill="url(#notes-paper)" />
        <rect width="44" height="13" fill="url(#notes-top)" />
        <path d="M0 13h44" stroke="#d6a600" strokeOpacity="0.5" />
        <path d="M0 24.5h44M0 33.5h44" stroke="#c9c8c2" strokeWidth="0.8" />
      </g>
    </svg>
  );
}

export function splitNote(raw: string): { title: string; body: string } {
  const lines = raw.split(/\r?\n/);
  const at = lines.findIndex((l) => l.trim());
  if (at < 0) return { title: "", body: "" };
  return { title: lines[at]!.trim(), body: lines.slice(at + 1).join(" ").replace(/\s+/g, " ").trim() };
}

export function NotesView({ text, onEdit, still }: { text: string; onEdit?: () => void; still?: boolean }) {
  const { title, body } = splitNote(text);
  return (
    <div className={`surface ${s.root}`}>
      <NotesIcon />
      <div className={s.text}>
        <strong className={title ? undefined : s.muted}>{title || messages().widgets.newNote}</strong>
        <span>{body || (title ? messages().widgets.noText : messages().widgets.clickPencil)}</span>
      </div>
      <Press still={still} className={s.edit} label={messages().widgets.editNote} onClick={onEdit}>
        <PencilSquare size={15} />
      </Press>
    </div>
  );
}
