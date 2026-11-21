import type { ReactNode } from "react";
import { isTauri, online } from "../../../lib/tauri";
import { useUi } from "../../../store/ui";
import { Press } from "../tiles/Press";
import { SetupTile } from "../tiles/Tiles";
import { failureText, RetryButton } from "../Freshness";
import { usePoll } from "../usePoll";

/** One service's answer, polled while the widget is shown (null params = not set up). */
export function useOnline<T>(service: string, params: Record<string, string> | null, interval = 15 * 60_000) {
  const key = isTauri && params ? `online:${service}:${JSON.stringify(params)}` : null;
  return usePoll<T>(key, () => online.fetch<T>(service, params ?? {}), interval);
}

/**
 * What an account widget shows before it has data: what to set up (a click
 * opens its settings), the error, or a quiet loading state.
 */
export function OnlineState({ instanceId, logo, title, error, missing, retry }: { instanceId: string; logo: ReactNode; title: string; error: string | null; missing?: string | null; retry?: () => void }) {
  const open = () => useUi.getState().set({ popover: { kind: "settings", anchorId: instanceId }, tip: null });
  const hint = !isTauri
    ? "Runs in the Glint app"
    : missing
      ? missing
      : error === "unconfigured"
        ? "Add your key in settings"
        : error
          ? failureText(title, error)
          : "Loading…";
  return (
    <Press className="" label={`${title} settings`} onClick={open} style={{ display: "block", width: "100%", height: "100%" }}>
      {/* The raw error stays one hover away for whoever needs it. */}
      <SetupTile
        logo={logo}
        title={title}
        hint={hint}
        detail={error && error !== "unconfigured" ? error : undefined}
        action={isTauri && !missing && error && error !== "unconfigured" ? <RetryButton onRetry={retry} /> : undefined}
      />
    </Press>
  );
}

/** For services with no way in yet (Google sign-in). */
export function Unavailable({ logo, title, why }: { logo: ReactNode; title: string; why: string }) {
  return <SetupTile logo={logo} title={title} hint={why} />;
}
