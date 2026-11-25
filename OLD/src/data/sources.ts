/**
 * Registry of data sources behind `useWidgetData`.
 *
 * - `rust`:   a provider in src-tauri/src/providers, pushed as `provider://<id>`.
 * - `js`:     fetched in the UI (only for keyless/mock data).
 * - `remote`: third-party services. Fetching happens in Rust with the secret
 *             from Credential Manager; until a Rust provider exists the stub
 *             reports `unconfigured` (no secret) or an error.
 */
import { secrets } from "../lib/tauri";
import type { DataSourceId } from "./types";
import { fetchWeather } from "./weather";
import { logged } from "../lib/log";

export type SourceDef =
  | { kind: "rust"; defaultInterval: number }
  | { kind: "js"; defaultInterval: number; network: boolean; fetch: () => Promise<unknown> }
  | { kind: "remote"; defaultInterval: number; secretKey: string };

export const SOURCES: Record<DataSourceId, SourceDef> = {
  system: { kind: "rust", defaultInterval: 2000 },
  apps: { kind: "rust", defaultInterval: 1500 },
  "screen-time": { kind: "rust", defaultInterval: 30_000 },
  controls: { kind: "rust", defaultInterval: 1500 },
  processes: { kind: "rust", defaultInterval: 2000 },
  media: { kind: "rust", defaultInterval: 1000 },
  "ai-usage": { kind: "rust", defaultInterval: 60_000 },
  // Event-driven in Rust (HistoryChanged): the poll is only a safety net.
  clipboard: { kind: "rust", defaultInterval: 15_000 },
  weather: { kind: "js", defaultInterval: 15 * 60_000, network: true, fetch: fetchWeather },
  github: { kind: "remote", defaultInterval: 15 * 60_000, secretKey: "github.token" },
  stripe: { kind: "remote", defaultInterval: 5 * 60_000, secretKey: "stripe.key" },
};

/** Remote stub: tells the widget whether it is configured. */
export async function remoteStub(def: Extract<SourceDef, { kind: "remote" }>): Promise<never> {
  const configured = await secrets.has(def.secretKey).catch(logged(`secret ${def.secretKey}`, false));
  throw Object.assign(new Error(configured ? "Provider not implemented yet" : "Not configured"), {
    unconfigured: !configured,
  });
}
