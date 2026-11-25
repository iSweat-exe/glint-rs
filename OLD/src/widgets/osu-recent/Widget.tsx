import { OnlineState } from "../../components/widget-kit/online/useOnline";
import { OsuLogo, OsuPlaysView, useOsu } from "../../components/widget-kit/osu/Osu";
import type { WidgetProps } from "../types";
import { messages } from "../../i18n";

export default function Widget({ instanceId, size, settings }: WidgetProps) {
  const { data, error, user, retry } = useOsu(settings);
  if (!data?.user) {
    return <OnlineState instanceId={instanceId} logo={<OsuLogo />} title="osu!" error={error} retry={retry} missing={user ? null : messages().widgets.addOsuUser} />;
  }
  return <OsuPlaysView size={size} plays={data.recent} kind="recent" />;
}
