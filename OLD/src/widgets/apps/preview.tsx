import { useMemo } from "react";
import { AppImage } from "../../components/dock/AppIcon";
import { useLayout } from "../../store/layout";
import type { AppRef } from "../../store/layoutModel";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";
import s from "./styles.module.css";

const sample = (): AppRef[] => {
  const t = messages().samples;
  return [
    { name: "Start", path: "shell:start" },
    { name: t.browser, path: "browser.exe" },
    { name: t.files, path: "explorer.exe" },
    { name: t.messages, path: "messages.exe" },
    { name: "Terminal", path: "terminal.exe" },
    { name: t.code, path: "code.exe" },
  ];
};

/** The user's own pins (folders show their first app), else a sample row. */
export default function AppsPreview({ size }: WidgetProps) {
  const items = useLayout((l) => l.items);
  const max = size === "xlarge" ? 11 : 7;
  const shown = useMemo(() => {
    const pins = items.flatMap((i): AppRef[] => (i.kind === "app" ? [i.app] : i.kind === "folder" && i.apps[0] ? [i.apps[0]] : []));
    return (pins.length ? pins : sample()).slice(0, max);
  }, [items, max]);

  return (
    <div className={s.root} aria-hidden>
      {shown.map((a, i) => (
        <span key={`${a.path}-${i}`} className={s.icon}>
          <AppImage path={a.path} name={a.name} className={s.img} />
        </span>
      ))}
    </div>
  );
}
