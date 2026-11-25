import { OnlineState, useOnline } from "../../components/widget-kit/online/useOnline";
import type { WidgetProps } from "../types";
import { steamId, type SteamAnswer } from "./model";
import { SteamMark, SteamPrivateView, SteamView } from "./view";
import { useStrings } from "../../i18n";
import { ui } from "./i18n";

export default function Widget({ instanceId, size, settings }: WidgetProps) {
  const raw = String(settings.id ?? "").trim();
  const id = steamId(raw);
  const t = useStrings(ui);
  // Friends come and go: refresh every 5 minutes (3 calls plus one per 100 friends, far under Steam's daily limit).
  const { data, error, updatedAt, retry } = useOnline<SteamAnswer>("steam", id ? { id } : null, 5 * 60_000);
  // A private profile is not an error: say which setting to change.
  if (data && !data.public) return <SteamPrivateView size={size} />;
  if (!data) {
    const missing = !raw ? t.addId : !id ? t.badId : null;
    return <OnlineState instanceId={instanceId} logo={<SteamMark />} title="Steam" error={error} retry={retry} missing={missing} />;
  }
  return <SteamView size={size} data={data} updatedAt={updatedAt} error={error} />;
}
