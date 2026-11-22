import { useEffect, useState } from "react";
import { DockInput } from "../../components/widget-kit/tiles/DockInput";
import type { PinnedApp } from "../../lib/tauri";
import type { WidgetProps } from "../types";
import { installedApps, match } from "./actions";
import s from "./styles.module.css";
import { messages } from "../../i18n";

export function CommandsView({ still, value = "", hint, onChange, onSubmit }: { still?: boolean; value?: string; hint?: string | null; onChange?: (v: string) => void; onSubmit?: (q: string) => boolean }) {
  return (
    <div className={`surface ${s.root}`}>
      <span className={s.prompt}>›</span>
      <DockInput
        mono
        className={s.input}
        placeholder={messages().widgets.commandPlaceholder}
        still={still}
        value={value}
        onChange={onChange ?? (() => {})}
        onSubmit={onSubmit ?? (() => false)}
        after={hint ? <span className={s.hint}>{hint}</span> : null}
      />
    </div>
  );
}

export default function Widget(_: WidgetProps) {
  const [q, setQ] = useState("");
  const [list, setList] = useState<PinnedApp[]>([]);
  useEffect(() => {
    void installedApps().then(setList);
  }, []);
  const found = match(q, list);
  return (
    <CommandsView
      value={q}
      hint={q.trim() ? (found ? `→ ${found.name}` : messages().widgets.noMatch) : null}
      onChange={setQ}
      onSubmit={(text) => {
        const cmd = match(text, list);
        if (!cmd) return false;
        cmd.run();
        return true;
      }}
    />
  );
}
