import { useState } from "react";
import { chosenIds, homeError, pick, SAMPLE, SOURCE_NAME } from "../../components/widget-kit/home/api";
import { House } from "../../components/widget-kit/home/icons";
import { control, toggle, useHeld, useHomeDevices } from "../../components/widget-kit/home/useHome";
import { RetryButton } from "../../components/widget-kit/Freshness";
import { LogoSquare, SetupTile } from "../../components/widget-kit/tiles/Tiles";
import { isTauri } from "../../lib/tauri";
import type { WidgetProps } from "../types";
import { useStrings } from "../../i18n";
import { HomeTiles, SLOTS } from "./view";
import { ui } from "./i18n";

export const HomeLogo = ({ size = 40 }: { size?: number }) => (
  <LogoSquare background="linear-gradient(180deg, #ffb340, #ff9500)" size={size} radius={size / 4.4}>
    <House size={size * 0.55} />
  </LogoSquare>
);

export default function Widget({ size, settings }: WidgetProps) {
  const ids = chosenIds(settings);
  const poll = useHomeDevices(ids.length ? ids : null);
  const devices = useHeld(poll.data?.devices);
  const [actionError, setActionError] = useState<string | null>(null);
  const t = useStrings(ui);

  if (!isTauri) return <HomeTiles devices={SAMPLE.slice(0, SLOTS[size])} still />;
  // Clicking the tile opens the panel, where services are connected and devices chosen.
  if (!ids.length) return <SetupTile logo={<HomeLogo />} title={t.title} hint={t.chooseHint} />;

  const data = poll.data;
  if (!data || !devices) {
    const hint = poll.error ? homeError(null, poll.error) : t.loading;
    const action = poll.error && poll.error !== "unconfigured" ? <RetryButton onRetry={poll.retry} /> : undefined;
    return <SetupTile logo={<HomeLogo />} title={t.title} hint={hint} detail={poll.error ?? undefined} action={action} />;
  }

  const shown = pick({ ...data, devices }, ids).slice(0, SLOTS[size]);
  // A service that failed this time: its devices show offline, the corner mark says why.
  const serviceError = data.errors.map((e) => `${SOURCE_NAME[e.source]}: ${e.message}`).join("\n") || null;
  const onError = (m: string) => {
    setActionError(m);
    setTimeout(() => setActionError(null), 6000);
  };
  return (
    <HomeTiles
      devices={shown}
      onToggle={(d) => toggle(d, poll.retry, onError)}
      onBrightness={(d, v) => control(d.id, { brightness: v }, poll.retry, onError)}
      updatedAt={poll.updatedAt}
      error={actionError ?? poll.error ?? serviceError}
    />
  );
}
