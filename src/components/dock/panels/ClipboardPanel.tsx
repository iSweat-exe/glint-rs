import { useEffect, useState } from "react";
import { useNow } from "../../widget-kit/useNow";
import { ClipboardIcon, CloseIcon, PinIcon } from "../../widget-kit/clipboard/icons";
import { ago, clipboard, itemLabel, SAMPLE } from "../../widget-kit/clipboard/model";
import { useWidgetData } from "../../../data/useWidgetData";
import type { ClipboardItem } from "../../../data/types";
import { log } from "../../../lib/log";
import { isTauri } from "../../../lib/tauri";
import { fmt, useStrings } from "../../../i18n";
import { ui } from "./clipboardPanel.i18n";
import s from "./clipboardPanel.module.css";

/** How long a row says "Copied" after a click. */
const FLASH = 1200;

/**
 * Clipboard history: pins on top, then what was copied, newest first. A click
 * copies the item again; each row can be pinned (text only) or removed.
 * Errors from Rust never hold clipboard text, so logging them is safe.
 */
export function ClipboardPanel() {
  const live = useWidgetData("clipboard", { enabled: isTauri });
  const data = isTauri ? live.data : SAMPLE;
  const now = useNow("minute").getTime();
  const t = useStrings(ui);
  const [flash, setFlash] = useState<string | null>(null);
  // Removed rows hide at once; the next snapshot confirms it.
  const [gone, setGone] = useState<Set<string>>(new Set());
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!flash) return;
    const timer = setTimeout(() => setFlash(null), FLASH);
    return () => clearTimeout(timer);
  }, [flash]);

  const run = (what: string, job: () => Promise<void>) => {
    setError(null);
    if (!isTauri) return;
    void job().catch((e) => {
      setError(String(e));
      log.warn(`clipboard ${what}`, e);
    });
  };

  const use = (item: ClipboardItem) => run("copy", () => clipboard.use(item.id).then(() => setFlash(item.id)));
  const pin = (item: ClipboardItem) => run(item.pinned ? "unpin" : "pin", () => clipboard.pin(item.id, !item.pinned));
  const remove = (item: ClipboardItem) => {
    setGone((g) => new Set(g).add(item.id));
    run("delete", () =>
      clipboard.remove(item.id).catch((e) => {
        setGone((g) => {
          const next = new Set(g);
          next.delete(item.id);
          return next;
        });
        throw e;
      }),
    );
  };

  const status = data?.status;
  const items = (data?.items ?? []).filter((i) => !gone.has(i.id));
  const pinned = items.filter((i) => i.pinned);
  const recent = items.filter((i) => !i.pinned);

  return (
    <div className={s.panel}>
      <header className={s.head}>
        <div>
          <h2 className={s.title}>{t.title}</h2>
          <p className={s.sub}>{t.sub}</p>
        </div>
        <button className={s.link} onClick={() => run("open settings", clipboard.openSettings)} disabled={!isTauri}>
          {t.settings}
        </button>
      </header>

      {status === "disabled" && (
        <div className={s.off}>
          <span className={s.offIcon}>
            <ClipboardIcon size={20} />
          </span>
          <div>
            <strong>{t.offTitle}</strong>
            <p>{fmt(t.offBody, { pins: pinned.length ? t.pinsStill : "" })}</p>
            <button className={s.turnOn} onClick={() => run("open settings", clipboard.openSettings)}>
              {t.turnOn}
            </button>
          </div>
        </div>
      )}
      {(status === "denied" || status === "unavailable") && <p className={s.note}>{t.denied}</p>}

      <div className={s.scroll}>
        {pinned.length > 0 && <Section title={t.sectionPinned} items={pinned} now={now} flash={flash} onUse={use} onPin={pin} onRemove={remove} />}
        {recent.length > 0 && <Section title={pinned.length ? t.recent : null} items={recent} now={now} flash={flash} onUse={use} onPin={pin} onRemove={remove} />}
        {!data && <p className={s.note}>{t.loading}</p>}
        {status === "ok" && items.length === 0 && <p className={s.note}>{t.empty}</p>}
      </div>

      {error && (
        <p className={s.error} role="alert">
          {error.charAt(0).toUpperCase() + error.slice(1)}.
        </p>
      )}
    </div>
  );
}

function Section({
  title,
  items,
  now,
  flash,
  onUse,
  onPin,
  onRemove,
}: {
  title: string | null;
  items: ClipboardItem[];
  now: number;
  flash: string | null;
  onUse: (i: ClipboardItem) => void;
  onPin: (i: ClipboardItem) => void;
  onRemove: (i: ClipboardItem) => void;
}) {
  return (
    <section>
      {title && <h3 className={s.section}>{title}</h3>}
      <ul className={s.list}>
        {items.map((item) => (
          <Row key={item.id} item={item} now={now} copied={flash === item.id} onUse={onUse} onPin={onPin} onRemove={onRemove} />
        ))}
      </ul>
    </section>
  );
}

function Row({
  item,
  now,
  copied,
  onUse,
  onPin,
  onRemove,
}: {
  item: ClipboardItem;
  now: number;
  copied: boolean;
  onUse: (i: ClipboardItem) => void;
  onPin: (i: ClipboardItem) => void;
  onRemove: (i: ClipboardItem) => void;
}) {
  const t = useStrings(ui);
  const label = itemLabel(item);
  // Pins keep plain text only (web content is copied again as is, from the history).
  const canPin = item.kind === "text";
  const words = item.kind === "text" || item.kind === "html";
  return (
    <li className={`${s.row} ${item.pinned ? s.isPinned : ""}`}>
      <button className={s.main} onClick={() => onUse(item)} title={t.copyAgain} aria-label={fmt(t.copyAgainWhat, { what: item.kind === "image" ? t.imageLower : label })}>
        {item.kind === "image" && item.thumb ? (
          <img className={s.thumb} src={item.thumb} alt="" draggable={false} />
        ) : (
          <span className={`${s.text} ${words && item.text.trim() ? "" : s.quiet}`}>{words ? item.text.trim() || label : label}</span>
        )}
        <span className={s.meta}>{copied ? <span className={s.copied}>{t.copied}</span> : item.pinned ? t.pinnedMeta : ago(item.ts, now)}</span>
      </button>
      <div className={s.actions}>
        {canPin && (
          <button className={`${s.icon} ${item.pinned ? s.on : ""}`} onClick={() => onPin(item)} aria-pressed={item.pinned} aria-label={item.pinned ? t.unpin : t.pin} title={item.pinned ? t.unpin : t.pin}>
            <PinIcon size={14} filled={item.pinned} />
          </button>
        )}
        <button className={s.icon} onClick={() => onRemove(item)} aria-label={t.remove} title={t.remove}>
          <CloseIcon size={14} />
        </button>
      </div>
    </li>
  );
}
