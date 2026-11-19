# Open Dock

A floating, macOS-style dock that replaces the Windows 11 taskbar. It is drawn in real refractive "Liquid Glass" and carries modular widgets: pinned apps with a running indicator, plus widgets you can add, remove, resize and reorder. The gallery lists 103 widgets: 18 are built (clock & weather, day progress, CPU, RAM, battery, six weather widgets, four Now Playing variants, Claude Usage, Codex Usage and AI Limits), the rest are planned.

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
- The dock replaces the Windows taskbar. The toggle and "Quit Open Dock" sit at the bottom of the gallery sidebar.
- **Hides intelligently, like macOS:** no space is reserved, so maximized and full-screen windows use the whole screen. The dock slides away while the active window overlaps it and comes back when that window moves, when you click the desktop, or when you push the cursor against the bottom edge under it.
- **Your apps, your way:** "Apps & Dock" in the gallery lists everything in Start > All apps; pin any of them. Hover an app to see its name. Add **folders** (drag an app onto one in edit mode; the "−" badge in the folder takes it back out) and **separators**.
- **Open apps, like macOS:** apps that have a window open but are not pinned show at the end of the dock, after a separator, with their running dot. Click focuses (or minimizes) them; in edit mode the blue "+" keeps one in the dock.
- **Top or bottom:** the bar can sit on either edge (gallery > Position); hiding, peeking and screen switching follow it.
- **Material:** Liquid Glass (refracts the wallpaper and the live windows under it) or White, an opaque Apple-style surface. The gallery and the folder/tray grids use the same material.
- **System widgets:** Tray (background apps from the notification area), Quick Toggles (Wi-Fi, Bluetooth, mobile hotspot, airplane mode), Temperature (hottest ACPI thermal zone + CPU/RAM), Network (live down/up speed), Storage (free space on the Windows drive).
- **More widgets:** Pomodoro, Timer, Screen Time (tracked locally in `%LOCALAPPDATA%\OpenDock\screen-time.json`), GitHub Activity (public contribution calendar of the user you set), Crypto (Binance pair), Calendar (next event from your Google / Outlook / iCloud iCal links).
- **Magnification, like macOS:** off by default; right-click > Turn Magnification On, or Settings > Dock (size 120–200 %). Icons swell under the pointer along a smooth bell and the bar widens around them; widgets keep their size and move aside. It pauses in edit mode, while a panel is open, and when the bar has to scroll.
- **Default layouts:** Settings > Dock offers ready-made docks (Classic, Essentials, Focus, Developer, Music, System Monitor). Your apps and folders stay put; only the widgets around them change, and Undo restores the previous dock.
- **Right-click menu:** right-click the dock for Widgets… (gallery and edit mode), Settings (bar size, position, material, theme, taskbar, screen following, wiggle), Task Manager and Close. Press and hold an item to enter edit mode.
- **Liquid Glass, your way:** Settings > Liquid Glass has a slider for every parameter (frost, tint, vibrancy, brightness, thickness, bezel, refraction, edge capture, dispersion, highlights, light angle, adaptivity), applied live. Double-click a slider to reset it, or Reset for all.
- **Lots of icons:** past the screen width the dock scrolls sideways (mouse wheel), with faded edges.
- **Widget settings:** in edit mode, widgets with options show a gear (top-left) that opens their settings.
- **Several screens, like macOS:** there is one dock. Push the cursor against the bottom edge of another screen for about 0.3 s, and the dock sinks below the edge where it is and rises on that screen. The Windows taskbars stay hidden on every screen. "Follow the active screen" (gallery) turns this off and keeps the dock on the primary screen.
- Right-click the dock (or press and hold an item) to enter edit mode and open the gallery.
- In edit mode: drag to reorder, click the red "−" to remove, click a widget to cycle through its sizes, click "+" to reopen the gallery.
- Click or drag a gallery card to add it. Esc or a click outside leaves edit mode.
- **Weather:** open the gallery's Weather section and click the location chip. You can search a city, or use "Use my location" (Windows location service). One location is shared by every weather widget, including Clock & Weather.
- **Bar size** (gallery sidebar):
  - Normal: the floating pill.
  - Small: the same pill at 75 %; the row is zoomed, so widgets keep their proportions.
  - Full: an edge-to-edge bar flush with the bottom of the screen, items centred.
- The layout is saved to `%APPDATA%\dev.opendock.app\layout.json`.


## Updates

The app updates itself (Tauri updater): it checks a few seconds after launch and every 6 hours, shows **Update to vX…** in the right-click menu when a version is out, and Settings > Updates installs it with a progress bar. The installer is verified against the public key in `tauri.conf.json` before it runs, the Windows taskbar is restored, and the app restarts on the new version.

Publishing a version:

1. One-time: the updater endpoint in `plugins.updater.endpoints` (src-tauri/tauri.conf.json) points at `iSweat-exe/Open-Dock`; add the repository secret `TAURI_SIGNING_PRIVATE_KEY` with the content of `~/.tauri/open-dock.key` (keep that file private and backed up: without it, installed copies can't be updated).
2. Each release: `bun run version 0.2.0`, commit, `git tag v0.2.0`, `git push --follow-tags`. The `Release` workflow builds, signs and publishes the installer and `latest.json`.

Local signed build: set `TAURI_SIGNING_PRIVATE_KEY` (path or content of the key) before `bun tauri build`.

## Add a widget in 5 minutes

Create one folder. Nothing else needs to change: the registry finds it with `import.meta.glob`, and if the catalog already lists the same id, your widget takes the place of the "Bientôt" placeholder.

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

## Layout

```
src/
  styles/tokens.ts        design tokens: colours (light/dark), radii, shadows, spacing, dock metrics, springs, glass
  store/layoutModel.ts    pure layout ops + versioned migrations (tested)
  store/layout.ts         Zustand store, persisted through tauri-plugin-store
  store/ui.ts             edit mode, gallery, search (not persisted)
  data/                   useWidgetData, shared cache, source registry, weather mock
  glass/                  Liquid Glass: backdrop source, WebGL2 renderer, shader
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

## Liquid Glass

The dock's material is rendered in WebGL2 from live pixels of what sits behind it:

1. **Capture** (`src-tauri/src/glass/`). By default, Windows Graphics Capture records the **desktop window only** (`Progman`: wallpaper, Wallpaper Engine scenes included, and desktop icons).
   - That window contains no other windows and not the dock, so nothing needs to be excluded and the dock stays visible in screenshots.
   - Frames arrive only when the desktop changes. The crop under the pill (plus an 18 px margin) is copied on the GPU and read back in about 1 ms.
   - Frames go to the UI over a binary Tauri channel only when pixels changed (header `w, h, x, y` + BGRA).
   - If WGC is unavailable, or with `OPENDOCK_GLASS=screen`, the fallback `BitBlt`s the whole screen under the dock and excludes the dock from capture with `WDA_EXCLUDEFROMCAPTURE`.
2. **Refraction** (`src/glass/shaders.ts`).
   - The rim is a convex squircle `y = (1 − (1−x)⁴)^¼`, `bezel` px wide and `thickness` px high.
   - For each pixel, a vertical view ray is bent by Snell's law (n = 1.5), and the backdrop is sampled `h·tan(θ₁ − θ₂)` px toward the centre.
   - Each colour channel is sampled with a slightly different index, which gives the chromatic fringe.
   - Then come a frost (mip LOD + 6-tap disk), a saturation boost, the theme tint, a rim light that depends on the angle to a top-left light, and a thin Fresnel edge line.
3. **Tuning:** every parameter lives in `glass` in `src/styles/tokens.ts`.

This approach follows kube.io's [Liquid Glass in the Browser](https://kube.io/blog/liquid-glass-css-svg) (Snell's law → displacement) and the open WebGL re-creations (refraction + chromatic aberration + Fresnel/specular).

**Trade-offs:**
- The glass rebuilds what is under the dock: the desktop plus each window below it, captured one by one (Windows Graphics Capture) and stacked. So it refracts live apps, never sees itself, and the dock stays visible in OBS, Discord and screenshots. `OPENDOCK_GLASS=desktop` refracts the wallpaper only.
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
  - **Plan percentages, live (status line):** Claude Code passes the plan's `rate_limits` (5-hour and 7-day `used_percentage` and `resets_at`) to its status-line command. If the status line writes that object to `%APPDATA%\dev.opendock.app\claude-limits.json`, the widget shows the real Session and Weekly percentages, like the reference. Add this to your status-line script, after the JSON is parsed into `$j`:

    ```powershell
    # Open Dock: share plan quotas with the dock widgets (nothing leaves the machine)
    if ($j.rate_limits) { try { $odDir = Join-Path $env:APPDATA 'dev.opendock.app'; if (-not (Test-Path $odDir)) { New-Item -ItemType Directory -Path $odDir -Force | Out-Null }; $od = [ordered]@{ five_hour = $j.rate_limits.five_hour; seven_day = $j.rate_limits.seven_day; updated_at = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds() }; $tmp = Join-Path $odDir "claude-limits.$PID.tmp"; [IO.File]::WriteAllText($tmp, ($od | ConvertTo-Json -Depth 4 -Compress)); Move-Item -LiteralPath $tmp -Destination (Join-Path $odDir 'claude-limits.json') -Force } catch { } }
    ```

  - **Without it:** the widget reads Claude Code's own logs (`~/.claude/projects/**/*.jsonl`). It rebuilds the 5-hour sessions and shows tokens: the current session against your biggest one of the last 14 days, the last 7 days against the week before, and the most used model. Anthropic does not publish the plan limits, so tokens are never turned into an invented percentage.
- **AI Limits:** Claude and ChatGPT/Codex side by side, the most pressing window of each.
- **Icons:** the real icons of the installed Claude and ChatGPT desktop apps (MSIX package family names), extracted like the dock's app icons. Drawn marks are used when an app is missing.
- **Placeholders:** Gemini, DeepSeek and Grok stay "Bientôt": none of them leaves usage data on the machine.

## Choices made where the screenshots were ambiguous

- **Glass:** Liquid Glass (above), not DWM. The DWM blur-behind (`SetWindowCompositionAttribute`) ignores the window region and paints the whole window rectangle as a dark strip, so it is off (`OPENDOCK_DWM_BLUR=1` turns it back on for testing). Win11 Acrylic and Mica turn into a flat colour when the window is inactive, which is almost always the case for a dock.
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
  - "Quit Open Dock" (gallery) or any clean exit restores it.
  - A forced kill (Task Manager) leaves it hidden until the next launch, which restores it before doing anything else.
- **Multi-screen:**
  - The dock starts on the primary screen at each launch. Its last screen is not remembered.
  - If its screen is unplugged, it falls back to the primary.
  - Per-screen DPI is taken from the target monitor (`GetDpiForMonitor`).
  - Pushing the bottom edge of a screen also triggers Windows' own auto-hide reveal. To stop the native taskbar flashing, its windows get an empty window region while the dock runs (the same technique as RoundedTB). The region is removed on restore.
- **Weather** is a mock behind the `WeatherProvider` interface.
- **Running apps:** UWP apps hosted in `ApplicationFrameHost.exe` are not matched to pins. Running apps that are not pinned are not shown.
- **Gallery drag and drop:** a dragged card drops before the item under the cursor, or at the end. The bar does not open a gap for it during the drag.
