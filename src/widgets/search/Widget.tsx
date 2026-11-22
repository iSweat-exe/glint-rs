import { useState } from "react";
import { DockInput } from "../../components/widget-kit/tiles/DockInput";
import { Magnifier } from "../../components/widget-kit/tiles/icons";
import { system } from "../../lib/tauri";
import type { WidgetProps } from "../types";
import s from "./styles.module.css";
import { messages } from "../../i18n";

const ENGINES: Record<string, string> = {
  google: "https://www.google.com/search?q=",
  bing: "https://www.bing.com/search?q=",
  duckduckgo: "https://duckduckgo.com/?q=",
  brave: "https://search.brave.com/search?q=",
};

/** A folder or file path, a web address, or words to search for. */
export function target(q: string, engine: string): string {
  if (/^[a-zA-Z]:[\\/]/.test(q) || q.startsWith("\\\\")) return q;
  if (/^https?:\/\//i.test(q)) return q;
  if (/^[\w-]+(\.[\w-]+)+(\/\S*)?$/.test(q) && !q.includes(" ")) return `https://${q}`;
  return (ENGINES[engine] ?? ENGINES.google) + encodeURIComponent(q);
}

export function SearchView({ still, value = "", onChange, onSubmit }: { still?: boolean; value?: string; onChange?: (v: string) => void; onSubmit?: (q: string) => boolean }) {
  return (
    <div className={`surface ${s.root}`}>
      <Magnifier size={17} />
      <DockInput className={s.input} placeholder={messages().widgets.searchOrOpen} still={still} value={value} onChange={onChange ?? (() => {})} onSubmit={onSubmit ?? (() => false)} />
    </div>
  );
}

export default function Widget({ settings }: WidgetProps) {
  const [q, setQ] = useState("");
  const [failed, setFailed] = useState(false);
  return (
    <div className={failed ? s.shake : undefined} onAnimationEnd={() => setFailed(false)}>
      <SearchView
        value={q}
        onChange={setQ}
        onSubmit={(text) => {
          system.open(target(text, String(settings.engine))).catch(() => setFailed(true));
          return true;
        }}
      />
    </div>
  );
}
