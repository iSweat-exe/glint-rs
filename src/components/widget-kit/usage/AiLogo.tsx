import { memo, useEffect, useState } from "react";
import { apps, isTauri } from "../../../lib/tauri";
import s from "./usage.module.css";

export type AiApp = "claude" | "chatgpt";

/**
 * Real icons of the installed desktop apps (Microsoft Store / MSIX package
 * family names are stable across machines). No drawn logo: an app that is not
 * installed shows its initial.
 */
const CANDIDATES: Record<AiApp, string[]> = {
  claude: ["shell:AppsFolder\\Claude_pzs8sxrjxfjjc!Claude"],
  chatgpt: [
    "shell:AppsFolder\\OpenAI.Codex_2p2nqsd0c76g0!App",
    "shell:AppsFolder\\OpenAI.ChatGPT-Desktop_2p2nqsd0c76g0!ChatGPT",
  ],
};

const cache = new Map<AiApp, Promise<string | null>>();

function loadIcon(app: AiApp): Promise<string | null> {
  if (!isTauri) return Promise.resolve(null);
  let p = cache.get(app);
  if (!p) {
    p = (async () => {
      for (const path of CANDIDATES[app]) {
        const icon = await apps.icon(path).catch(() => null);
        if (icon) return icon;
      }
      return null;
    })();
    cache.set(app, p);
  }
  return p;
}

/** App logo tile; `mini` for list rows. ChatGPT's icon is white-on-transparent, so it sits on black. */
export const AiLogo = memo(function AiLogo({ app, mini }: { app: AiApp; mini?: boolean }) {
  const [src, setSrc] = useState<string | null>(null);
  useEffect(() => {
    let alive = true;
    void loadIcon(app).then((v) => alive && setSrc(v));
    return () => {
      alive = false;
    };
  }, [app]);

  const cls = `${s.appLogo} ${mini ? s.appLogoMini : ""}`;
  if (!src) return <div className={`${cls} ${s.letter}`}>{app === "claude" ? "C" : "G"}</div>;
  return (
    <div className={`${cls} ${app === "chatgpt" ? s.onBlack : ""}`}>
      <img src={src} alt="" draggable={false} className={app === "chatgpt" ? s.inset : undefined} />
    </div>
  );
});
