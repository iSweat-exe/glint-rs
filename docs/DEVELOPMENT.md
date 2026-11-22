# Glint — developer guide

How Glint is built, run, tested and released. The user-facing overview is in the [README](../README.md).

The gallery's catalog (`src/widgets/catalog.ts`) lists 102 widgets; 77 are built (one folder each in `src/widgets/`), the others are planned.

Tauri 2 (Rust) · React 19 + TypeScript strict · Vite · Motion · dnd-kit · Zustand · bun.

## Run it

Requirements: Rust (MSVC toolchain), Visual Studio Build Tools with C++, WebView2 (included in Windows 11), [bun](https://bun.sh).

```powershell
bun install
bun tauri dev
```

```powershell
bun run test        # unit tests (layout store, migrations, registry, search, frame format)
bun run typecheck
bun tauri build     # NSIS installer in src-tauri/target/release/bundle
```

`bun run dev` alone opens the UI in a normal browser, with a striped "fake desktop" behind the glass and simulated system data. It is handy for design work.

**Using it:**
- The dock replaces the Windows taskbar. The toggle and "Quit Glint" sit at the bottom of the gallery sidebar.
- **Hides intelligently:** no space is reserved, so maximized and full-screen windows use the whole screen. The dock slides away while the active window overlaps it and comes back when that window moves, when you click the desktop, or when you push the cursor against the bottom edge under it.
- **Your apps, your way:** "Apps & Dock" in the gallery lists everything in Start > All apps; pin any of them. Hover an app to see its name. Add **folders** (drag an app onto one in edit mode; the "−" badge in the folder takes it back out) and **separators**.
- **Open apps:** apps that have a window open but are not pinned show at the end of the dock, after a separator, with their running dot. Click focuses (or minimizes) them; in edit mode the blue "+" keeps one in the dock.
- **Top or bottom:** the bar can sit on either edge (gallery > Position); hiding, peeking and screen switching follow it.
- **Material:** Clear Glass (refracts the wallpaper and the live windows under it) or White, an opaque surface. The gallery and the folder/tray grids use the same material.
- **System widgets:** Tray (background apps from the notification area), Quick Toggles (Wi-Fi, Bluetooth, mobile hotspot, airplane mode), Temperature (hottest ACPI thermal zone + CPU/RAM), Network (live down/up speed), Storage (free space on the Windows drive).
- **More widgets:** Focus Timer, Timer, App Usage (tracked locally in `%LOCALAPPDATA%\app.glint.dock\screen-time.json`), GitHub Activity (public contribution calendar of the user you set), Crypto (Binance pair), Calendar (next event from your Google / Outlook / iCloud iCal links).
- **Magnification:** off by default; right-click > Turn Magnification On, or Settings > Dock (size 120–200 %). Icons swell under the pointer along a smooth bell and the bar widens around them; widgets keep their size and move aside. It pauses in edit mode, while a panel is open, and when the bar has to scroll.
- **Default layouts:** Settings > Dock offers ready-made docks (Classic, Essentials, Focus, Developer, Music, System Monitor). Your apps and folders stay put; only the widgets around them change, and Undo restores the previous dock.
- **Right-click menu:** right-click the dock for Widgets… (gallery and edit mode), Settings (bar size, position, material, theme, taskbar, screen following, wiggle), Task Manager and Close. Press and hold an item to enter edit mode.
- **Clear Glass, your way:** Settings > Clear Glass has a slider for every parameter (frost, tint, vibrancy, brightness, thickness, bezel, refraction, edge capture, dispersion, highlights, light angle, adaptivity), applied live. Double-click a slider to reset it, or Reset for all.
- **Lots of icons:** past the screen width the dock scrolls sideways (mouse wheel), with faded edges.
- **Widget settings:** in edit mode, widgets with options show a gear (top-left) that opens their settings.
- **Several screens:** there is one dock. Push the cursor against the bottom edge of another screen for about 0.3 s, and the dock sinks below the edge where it is and rises on that screen. The Windows taskbars stay hidden on every screen. "Follow the active screen" (gallery) turns this off and keeps the dock on the primary screen.
- Right-click the dock (or press and hold an item) to enter edit mode and open the gallery.
- In edit mode: drag to reorder, click the red "−" to remove, click a widget to cycle through its sizes, click "+" to reopen the gallery.
- Click or drag a gallery card to add it. Esc or a click outside leaves edit mode.
- **Weather:** open the gallery's Weather section and click the location chip. You can search a city, or use "Use my location" (Windows location service). One location is shared by every weather widget, including Clock & Weather.
- **Bar size** (gallery sidebar):
  - Normal: the floating pill.
  - Small: the same pill at 75 %; the row is zoomed, so widgets keep their proportions.
  - Full: an edge-to-edge bar flush with the bottom of the screen, items centred.
- The layout is saved to `%APPDATA%\app.glint.dock\layout.json`.


## Shell integration

- **Events, not polling** (`src-tauri/src/shell/events.rs`): out-of-context WinEvent hooks (foreground, move/size, minimize, show/hide, cloak) and raw mouse input (only edge arrivals and departures wake anyone) drive the dodge logic, the screen follower and the taskbar watchdog. If the hooks fail to start, everything falls back to the old 40/100 ms polling. Settings > Performance shows the median reaction time ("hides in N ms").
- **App bar** (`src-tauri/src/shell/appbar.rs`): the dock registers with `SHAppBarMessage(ABM_NEW)` and handles `ABN_FULLSCREENAPP`, `ABN_POSCHANGED`, `ABN_STATECHANGE`, `ABM_ACTIVATE` and `ABM_WINDOWPOSCHANGED`. `TaskbarCreated` (Explorer restarted) registers again and re-hides the taskbar. "Reserve space for the dock" reserves the strip from the screen edge to the pill (`ABM_QUERYPOS`/`ABM_SETPOS`); the dock then stays shown except over a full-screen app. `ABM_REMOVE` runs in `shell::cleanup`.

## Logs and crash reports

- Rust (`log::` macros) and the UI (`src/lib/log.ts`: `log.warn(...)`, `.catch(logged("context", fallback))`, uncaught errors and rejections) write to `%LOCALAPPDATA%\app.glint.dock\logs\glint.log`, rotated at 2 MB, 5 files kept (`src-tauri/src/diagnostics.rs`).
- Repeated UI lines are folded (one line per 10 minutes, with a repeat count), so a widget polling a dead service cannot fill the disk.
- URL query strings and long opaque tokens are removed before anything is written (`diagnostics::redact`): private iCal links and API keys never reach the log.
- A panic writes `crash-<unix ms>.txt` (message, location, backtrace, version) before the shell hook restores the taskbar. Settings > General > Diagnostics opens the folder and says when the last run crashed.
- Never swallow an error with `.catch(() => {})` for anything the user would miss: log it, and show it in the widget (`FailureLine`, `RetryButton`, `StaleMark` in `src/components/widget-kit/Freshness.tsx`).

## Network failures

- `usePoll` and the data store keep the last good value (also between launches), retry with exponential backoff (2×, 4×… the interval, capped at 30 min, ±10 % jitter) and try again at once when the PC comes back online.
- Widgets with a value show it with an orange `StaleMark` ("Couldn't refresh · updated 12 min ago"). Widgets with nothing to show say why in plain words (`failureText`) with a Retry button.

## Data folders

| What | Where |
| --- | --- |
| Layout, settings, taskbar marker | `%APPDATA%\app.glint.dock` |
| WebView2 profile, icon cache, logs, screen time, wallpapers | `%LOCALAPPDATA%\app.glint.dock` |
| Keys for online widgets | Windows Credential Manager, `Glint/<key>` |

Installs from before the rename (`dev.opendock.app`, `%LOCALAPPDATA%\OpenDock`, `OpenDock/<key>`) are copied over once at startup by `src-tauri/src/migrate.rs` (folders are copied, never moved; caches are skipped). localStorage keys `opendock:*` become `glint:*` (`src/lib/migrateStorage.ts`). Debug environment variables are now `GLINT_GLASS` and `GLINT_DWM_BLUR`.

## Updates

The app updates itself (Tauri updater): it checks a few seconds after launch and every 6 hours, shows **Update to vX…** in the right-click menu when a version is out, and Settings > Updates installs it with a progress bar. The installer is verified against the public key in `tauri.conf.json` before it runs, the Windows taskbar is restored, and the app restarts on the new version.

Publishing a version:

1. One-time: the updater endpoint in `plugins.updater.endpoints` (src-tauri/tauri.conf.json) points at `iSweat-exe/Glint`; add the repository secret `TAURI_SIGNING_PRIVATE_KEY` with the content of your updater private key (`~/.tauri/open-dock.key` if you kept the original name) (keep that file private and backed up: without it, installed copies can't be updated).
2. Each release: `bun run version 0.2.0`, commit, `git tag v0.2.0`, `git push --follow-tags`. The `Release` workflow builds, signs and publishes the installer and `latest.json`.

Local signed build: set `TAURI_SIGNING_PRIVATE_KEY` (path or content of the key) before `bun tauri build`.

## Add a widget in 5 minutes

Create one folder. Nothing else needs to change: the registry finds it with `import.meta.glob`, and if the catalog already lists the same id, your widget takes the place of the "coming soon" placeholder.

```
src/widgets/uptime/
  manifest.ts   what it is (id = folder name)
  Widget.tsx    live widget (hooks, data)
  preview.tsx   static rendering for the gallery (no polling)
  index.ts      defineWidget({ manifest, Widget, Preview })
```

`manifest.ts`

```ts
import type { WidgetManifest } from "../types";

export const manifest: WidgetManifest = {
  id: "uptime",
  name: "Uptime",
  category: "system",
  icon: "⏱️",
  keywords: ["boot", "running"],
  sizes: { small: { w: 1, h: 1 }, medium: { w: 2, h: 1 } }, // grid units: 1 = 64px
  defaultSize: "small",
  dataSources: ["system"],
  refreshInterval: 5000,
  settingsSchema: [{ type: "boolean", key: "seconds", label: "Show seconds", default: false }],
};
```

`Widget.tsx`

```tsx
import { useWidgetData } from "../../data/useWidgetData";
import type { SizeKey, WidgetProps } from "../types";

export function UptimeView({ size, cpu }: { size: SizeKey; cpu: number | null }) {
  return (
    <div className="surface" style={{ height: "100%", display: "grid", placeItems: "center" }}>
      <span className="tnum" style={{ fontSize: size === "small" ? 14 : 20, fontWeight: 700 }}>
        {cpu === null ? "--" : `${Math.round(cpu)}%`}
      </span>
    </div>
  );
}

export default function UptimeWidget({ size }: WidgetProps) {
  const { data, status } = useWidgetData("system"); // cached, shared, paused when hidden
  return <UptimeView size={size} cpu={status === "ready" && data ? data.cpu : null} />;
}
```

`preview.tsx`

```tsx
import type { WidgetProps } from "../types";
import { UptimeView } from "./Widget";

export default function UptimePreview({ size }: WidgetProps) {
  return <UptimeView size={size} cpu={42} />;
}
```

`index.ts`

```ts
import { defineWidget } from "../types";
import { manifest } from "./manifest";
import Preview from "./preview";
import Widget from "./Widget";

export default defineWidget({ manifest, Widget, Preview });
```

Rules of thumb:
- Keep a pure `View` that both `Widget` and `Preview` render.
- Size everything for a 64 px tall cell; the gallery zooms it.
- Use the design tokens (`var(--c-text)`, `var(--sys-blue)`, `.surface`, `.tnum`), not raw colours.
- An invalid manifest is skipped and logged. It never breaks the dock.

**A new data source** (Rust side): implement the `Provider` trait in `src-tauri/src/providers/<name>.rs`, add it to `Registry::new`, and add the id to `DataSourceId` and `SOURCES` in `src/data/`. It is polled only while a visible widget uses it. Secrets for network services go through `secrets.set()` into the Windows Credential Manager, and only Rust reads them (`secrets::get`). The JS side can store, test and delete a secret, never read it.

## Translations

English is the reference; French, German, Spanish and Italian must have exactly the same keys. Everything is plain typed objects, no library (see `src/i18n/index.ts` for why).

- **Interface strings** live in `src/i18n/en.ts`, one section per area. Add the key there, then the same key in `fr.ts`, `de.ts`, `es.ts` and `it.ts`: `tsc` fails while one is missing. In a component, `const m = useMessages()` (or `messages()` outside React) then `fmt(m.dock.updateTo, { version })`. Values use `{name}` and `{n, plural, one {# app} other {# apps}}` (`src/i18n/format.ts`).
- **Dates, times, numbers, units**: `src/i18n/intl.ts` (`time`, `weekday`, `number`, `percent`, `unit`...), never a hard-coded `"en-US"`.
- **A new widget brings its own translations**: its manifest stays in English, and `src/widgets/<id>/i18n.ts` exports `manifestText` (name, description, keywords, settings labels) for `fr`, `de`, `es`, `it`. The strings its views show can sit in the same file with `localStrings({ en: {...}, fr: {...}, ... })` and `useStrings()`, so the PR never edits a shared file. `src/i18n/i18n.test.ts` fails, naming the widget, until every language is there. Widget PRs merged after the translation work must add these files.
- **Rust**: the few messages Rust shows as they are live in `src-tauri/src/i18n.rs`; the front end tells it the language (`i18n_set_locale`).
- **Website**: `site/src/i18n/<lang>.ts` (same rule, checked by `site/src/i18n/site.test.ts`), legal texts in `site/src/legal/bodies/<lang>.tsx`. English is at `/`, the others at `/fr/`, `/de/`... (`pagePath`); the prerender writes every page in every language with `hreflang` links and a sitemap listing all of them. The non-English legal texts are machine-assisted translations: have them reviewed by a lawyer or a professional translator before publishing.

## Layout

```
src/
  styles/tokens.ts        design tokens: colours (light/dark), radii, shadows, spacing, dock metrics, springs, glass
  store/layoutModel.ts    pure layout ops + versioned migrations (tested)
  store/layout.ts         Zustand store, persisted through tauri-plugin-store
  store/ui.ts             edit mode, gallery, search (not persisted)
  data/                   useWidgetData, shared cache, source registry, weather mock
  glass/                  Clear Glass: backdrop source, WebGL2 renderer, shader
  widgets/
    types.ts registry.ts catalog.ts categories.ts search.ts
    clock-weather/ day-progress/ cpu/ ram/ battery/
  components/dock/        Dock, sortable items, app icons, WidgetHost + error boundary, LiquidGlass
  components/gallery/     Gallery modal, cards, placeholders, settings
  components/widget-kit/  Ring, Meter, Sparkline, useNow, glyphs
  lib/                    typed Tauri bridge, window-shape sync, theme
src-tauri/src/
  shell/mod.rs            geometry, rounded window region, screen following, cleanup, quit
  shell/dodge.rs          intelligent hiding under the active window, peek from the screen edge
  tray.rs                 tray icons of running apps (HKCU\Control Panel\NotifyIconSettings)
  radios.rs               Wi-Fi / Bluetooth / airplane toggles (Windows.Devices.Radios)
  shell/taskbar.rs        hide/restore native taskbar with crash marker
  glass/                  backdrop capture: wgc.rs (desktop window), gdi.rs (fallback)
  providers/              Provider trait + ref-counted poller, `system`, `apps`
  apps.rs                 window enumeration, icon extraction, launch/focus, default pins
  secrets.rs              Credential Manager
```

**How the window works:**
- One transparent, borderless, topmost tool window spans the bottom of the primary monitor.
- The UI reports the rounded rectangles it is drawing (dock, gallery). Rust applies them as the window region (`SetWindowRgn`, on the UI thread), so clicks outside those shapes go to the desktop.
- The window is `WS_EX_NOACTIVATE`: clicking the dock never takes focus from your app. It becomes focusable only in edit mode or with the gallery open, and losing focus then closes edit mode.
- The window grows to full height while the gallery is open.

## Clear Glass

The dock's material refracts live pixels of what sits behind it:

1. **Capture** (`src-tauri/src/glass/`). Windows Graphics Capture records the desktop window plus each window under the dock, stacked (`composite.rs`; `GLINT_GLASS=desktop|monitor|gdi` picks another backend, see `mod.rs`).
   - A worker crops the rectangle under the glass (plus a margin for refraction) and sends it over a binary Tauri channel only when pixels changed: header `w, h, x, y` and the dirty rectangle, then its RGBA pixels.
   - The page acknowledges each frame before the next one is sent, so frames never queue up.
2. **Rendering**, two paths with the same optics:
   - **GPU (default in the app):** `src/glass/gpu.ts` keeps the capture in a WebGPU texture (only the dirty rectangle is uploaded) and draws each glass surface with `src/glass/shader.ts`: a rounded-rectangle distance field, the Snell's-law displacement profile across the rim (`displacementProfile` in `src/glass/liquid.ts`, convex squircle, n = 1.5), chromatic dispersion at the rim, a rim light facing a top-left light over a saturated copy, optional frost. Per pixel, every frame.
   - **SVG filter (fallback):** `components/dock/LiquidGlass.tsx` paints the capture into a canvas and refracts it with `backdrop-filter: url(#…)` (feDisplacementMap + specular maps built by `src/glass/liquid.ts`). Used when WebGPU is missing or fails (the GPU path hands back for good on any error or device loss), and outside Tauri (`bun run dev` in a browser, the landing page).
3. **Tuning:** the look is `clearGlass` in `src/styles/tokens.ts` (`dispersion` is optional, GPU only).

This approach follows kube.io's [Liquid Glass in the Browser](https://kube.io/blog/liquid-glass-css-svg) (Snell's law → displacement) and the open WebGL re-creations (refraction + chromatic aberration + Fresnel/specular).

**Trade-offs:**
- The glass rebuilds what is under the dock: the desktop plus each window below it, captured one by one (Windows Graphics Capture) and stacked. So it refracts live apps, never sees itself, and the dock stays visible in OBS, Discord and screenshots. `GLINT_GLASS=desktop` refracts the wallpaper only.
- Airplane mode has no public Windows API: the toggle turns every radio off, and turning it off restores the radios that were on.
- In the fallback mode, every window is refracted, but the dock disappears from screenshots and recordings.
- If capture or WebGL2 is unavailable, the plain CSS tint is shown instead.
- The gallery still uses the CSS tint.

## Weather

- **Data:** [Open-Meteo](https://open-meteo.com) (free, no API key, no account) provides current conditions, 24 h hourly and a 7-day forecast, plus sunrise, sunset and UV. It refreshes every 15 minutes, while a weather widget is visible.
- **City search:** Open-Meteo geocoding.
- **"Use my location":** goes through the Windows location service (`src-tauri/src/geo.rs`). It needs Settings › Privacy & security › Location › "Let desktop apps access your location".
- **Privacy:** only the coordinates, rounded to 2 decimals (~1 km), are sent.
- **Widgets:** Weather, Weather Status, Weather Details, Weather Today & Forecast, Weather Hourly, Sunrise & Sunset. Each comes in 2 sizes, on a sky gradient that depends on the condition and on day or night.
- **Code:** shared pieces live in `src/components/widget-kit/weather/` (multicolour icons, sky card, empty states). The WMO code mapping and the Open-Meteo parsing are in `src/data/weather.ts` (unit-tested).
- **Units:** metric only (°C, km/h) for now.

## Now Playing

- **Source:** the Windows system media controls (SMTC, `src-tauri/src/providers/media.rs`), the same source as the volume flyout. Any app that publishes a media session works: Spotify, YouTube in a browser, media players.
- **Widgets:**
  - Now Playing: cover, title, artist, progress, previous / play / next.
  - Now Playing Compact: cover, title, play/pause.
  - Now Playing Mini: round cover with a progress ring; a click plays or pauses.
  - Now Playing Bar: cover, title, progress, pause / next.
  - Each comes in 2 sizes and shares `src/components/widget-kit/media/`.
- **Data flow:**
  - The provider polls once per second while a Now Playing widget is visible.
  - The position is extrapolated between polls from Windows' `LastUpdatedTime`.
  - The cover is read once per track (`media_artwork`, keyed by `artKey`), so snapshots stay small.
  - A control click updates the play state immediately (optimistic), then re-reads the session.
  - Controls are inert in edit mode.
- **Check against the real session:** `cargo test --lib media -- --include-ignored --nocapture` (in `src-tauri`).

## AI usage

All data is read locally by the `ai-usage` provider (`src-tauri/src/providers/ai_usage.rs`), every 60 s while a widget is visible.

- **Codex Usage** shows the plan's real rate limits (used %, window, reset). Codex records them in its session logs under `~/.codex/sessions`.
- **Claude Usage**, two modes:
  - **Plan percentages, automatic:** Claude Code (CLI, desktop app, IDE) caches the plan usage it gets from Anthropic in `~/.claude.json` (`cachedUsageUtilization`: 5-hour and weekly utilization and reset times, the figures Claude Desktop shows). The widget reads it with nothing to set up, no network and no credentials, and ignores it when it belongs to another account. Claude Code doesn't refresh that cache on a fixed schedule, so a reading taken before a reset, with Claude used since, is treated as unknown and the widget falls back to tokens instead of showing a false 0 %.
  - **Plan percentages, live (status line):** Claude Code passes the plan's `rate_limits` (5-hour and 7-day `used_percentage` and `resets_at`) to its status-line command. If the status line writes that object to `%APPDATA%\app.glint.dock\claude-limits.json`, the widget shows the real Session and Weekly percentages, like the reference. Add this to your status-line script, after the JSON is parsed into `$j`:

    ```powershell
    # Glint: share plan quotas with the dock widgets (nothing leaves the machine)
    if ($j.rate_limits) { try { $odDir = Join-Path $env:APPDATA 'app.glint.dock'; if (-not (Test-Path $odDir)) { New-Item -ItemType Directory -Path $odDir -Force | Out-Null }; $od = [ordered]@{ five_hour = $j.rate_limits.five_hour; seven_day = $j.rate_limits.seven_day; updated_at = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds() }; $tmp = Join-Path $odDir "claude-limits.$PID.tmp"; [IO.File]::WriteAllText($tmp, ($od | ConvertTo-Json -Depth 4 -Compress)); Move-Item -LiteralPath $tmp -Destination (Join-Path $odDir 'claude-limits.json') -Force } catch { } }
    ```

  - **Without it:** the widget reads Claude Code's own logs (`~/.claude/projects/**/*.jsonl`). It rebuilds the 5-hour sessions and shows tokens: the current session against your biggest one of the last 14 days, the last 7 days against the week before, and the most used model. Anthropic does not publish the plan limits, so tokens are never turned into an invented percentage.
- **AI Limits:** Claude and ChatGPT/Codex side by side, the most pressing window of each.
- **Icons:** the real icons of the installed Claude and ChatGPT desktop apps (MSIX package family names), extracted like the dock's app icons. Drawn marks are used when an app is missing.
- **Placeholders:** Gemini, DeepSeek and Grok stay "coming soon": none of them leaves usage data on the machine.

## Choices made where the screenshots were ambiguous

- **Glass:** Clear Glass (above), not DWM. The DWM blur-behind (`SetWindowCompositionAttribute`) ignores the window region and paints the whole window rectangle as a dark strip, so it is off (`GLINT_DWM_BLUR=1` turns it back on for testing). Win11 Acrylic and Mica turn into a flat colour when the window is inactive, which is almost always the case for a dock.
- **Taskbar:** a real shell replacement (changing the shell from `explorer.exe` in the registry) would remove the desktop, the Start menu and the system tray. Instead, the dock hides the native taskbar and takes its place, like other third-party docks.
- **Entering edit mode:** right-click opens edit mode and the gallery together (reference capture 6). Press-and-hold enters edit mode without the gallery. A "+" button in the bar reopens the gallery.
- **Resizing:** click a widget in edit mode to cycle its sizes, instead of a context menu.
- **Apps:** each pinned app is its own item, with its own "−" badge, in the same flow as widgets.
- **Clicking an app:** focuses its front window. If that window already has focus, it minimizes it (Windows taskbar behaviour). Otherwise the app launches.
- **"N in bar":** counts widget instances, not app icons.
- **Variants** (Now Playing Compact/Mini/Bar, Battery Ring/…, Weather …, "+ Charts"): each is a separate manifest, because the gallery shows each one as its own card. That is why the count is 102 rather than 87. The `variants` field exists for widgets that later prefer a single card.

## Known limitations

- **Region edges:** `SetWindowRgn` is not anti-aliased, so the dock corners can show 1px steps. The dock also has no outer drop shadow, because nothing is drawn outside the region.
- **Replacing the native taskbar:**
  - It is on by default (layout schema v3) and can be toggled at the bottom of the gallery sidebar.
  - While the dock runs, the taskbar is hidden with auto-hide switched on, so its space is released.
  - "Quit Glint" (gallery) or any clean exit restores it.
  - A forced kill (Task Manager) leaves it hidden until the next launch, which restores it before doing anything else.
- **Multi-screen:**
  - The dock starts on the primary screen at each launch. Its last screen is not remembered.
  - If its screen is unplugged, it falls back to the primary.
  - Per-screen DPI is taken from the target monitor (`GetDpiForMonitor`).
  - Pushing the bottom edge of a screen also triggers Windows' own auto-hide reveal. To stop the native taskbar flashing, its windows get an empty window region while the dock runs (the same technique as RoundedTB). The region is removed on restore.
- **Running apps:** UWP apps hosted in `ApplicationFrameHost.exe` are not matched to pins.
- **Gallery drag and drop:** a dragged card drops before the item under the cursor, or at the end. The bar does not open a gap for it during the drag.
