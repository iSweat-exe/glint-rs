import { OnlineState } from "../../components/widget-kit/online/useOnline";
import { OsuLogo, OsuPlaysView, useOsu } from "../../components/widget-kit/osu/Osu";
import type { WidgetProps } from "../types";

export default function Widget({ instanceId, size, settings }: WidgetProps) {
  const { data, error, user, retry } = useOsu(settings);
  if (!data?.user) {
    return <OnlineState instanceId={instanceId} logo={<OsuLogo />} title="osu!" error={error} retry={retry} missing={user ? null : "Add your osu! user name in settings"} />;
  }
  return <OsuPlaysView size={size} plays={data.recent} kind="recent" />;
}
