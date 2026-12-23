# Architecture

## Layers

A crate depends on its own layer or on lower ones, never upwards.
`cargo xtask layers` checks it, in CI too.

```
apps/glint            the executable: logs, assets, opens the dock
apps/glint-setup      the installer and uninstaller (zip appended to its exe)
   │
crates/features       what the user sees: dock, panels, gallery, launcher, settings
   │
crates/ui             design system, assets, widgets, dock <-> views contract
   │
crates/services       what the dock knows and does; no GPUI, no interface
   │
crates/platform       Win32 and Direct3D, behind safe functions
   │
crates/foundation     models and arithmetic
```

Two details: a service never depends on another service, and foundation and
platform may use each other (`glint-i18n` reads Windows' language,
`glint-platform` uses `glint-geometry`); Cargo refuses any cycle.

## Crates

| Crate | Holds |
| --- | --- |
| **foundation** | |
| `glint-core` | the product's identity, its folders on disk, live data (`feed`) |
| `glint-claude` | Claude Code's hooks and status line: install, run, read; the `/usage` text |
| `glint-geometry` | Apple's continuous corners, motion curves (`Slide`, `Grow`, `Shape`) |
| `glint-i18n` | languages and texts; a missing text does not compile |
| `glint-settings` | the settings and layout model, its file, export and import |
| **platform** | |
| `glint-platform` | monitors, windows, regions, input, time, the vblank clock, HTTP, secrets, registry, processes, pictures, dialogs |
| `glint-glass` | the Clear Glass: capture, renderer, shaders, the glass window |
| `glint-genie` | the genie animation of minimized windows |
| `glint-genie-hook` | the DLL of the genie's "DLL" method |
| `glint-hlsl` | compiles the shaders while Glint is built (build scripts only) |
| **services** | |
| `glint-apps` | pinned, running and installed apps, icons, launching, previews, attention |
| `glint-clipboard` | clipboard history, encrypted pins |
| `glint-desktop` | taskbar, app bar, tray, wallpaper, accent, start-up |
| `glint-home` | Home Assistant and Philips Hue |
| `glint-media` | volumes, playback |
| `glint-online` | weather, calendars, accounts, AI usage |
| `glint-system` | hardware, app usage, footprint, logs |
| `glint-update` | updates of Glint (signed feed, minisign) |
| **ui** | |
| `glint-assets` | fonts and icons, embedded |
| `glint-ui` | theme, text, layouts, controls |
| `glint-host` | `Ctx`, `DockHost`, `MenuKind`, `PanelKind`, the live `Settings` |
| `glint-widgets` | the widget catalog, metrics, the faces in the bar |
| **features** | |
| `glint-panels` | the widgets' large panels, the tray |
| `glint-gallery` | the widget gallery |
| `glint-launcher` | the launcher |
| `glint-settings-panel` | Settings, one file per page; each setting's text in `catalog.rs`, its parts in `kit.rs` |
| `glint-dock` | the dock's window, bar, menus and motion |
| `glint-menubar` | the bar at the top of the screen |
| `glint-mascot` (ui) | the mascot on the dock ([MASCOTS.md](MASCOTS.md)) |

## Rules

- **`unsafe`** lives in `platform`, and in services that call Win32. The
  other crates forbid it (`#![forbid(unsafe_code)]`).
- **Services know nothing of the interface.** They return plain data; the
  interface turns it into GPUI types (for example the icons, in
  `glint-ui/src/app_tile.rs`).
- **Live data** is a `Feed`: views ask it while they render, it reads on its
  own thread while something asks, and the dock draws again when
  `feed::version` changes. Nothing is read while the dock is away.
- **Small motion** goes through `glint_ui::motion` (`glide`, `chosen`,
  `swap`): it keeps its state with the element, asks for frames only while
  moving, and jumps when Windows' animation effects are off. Two elements
  drawn together must not share a name.
- **The layout is the settings.** The dock changes `DockSettings` (slots,
  pins); what it shows follows.
- **Views do not know the dock.** They get a `Ctx` and ask through `DockHost`.
- **Dependencies** are declared once, in the root `Cargo.toml`. Permissive
  licenses only.
- Warnings are errors in CI.

## Adding things

- **A widget**: its entry in `glint-widgets/src/catalog.rs`, its face in
  `glint-widgets/src/faces/` (a function of the same name, which also draws the
  gallery's example).
- **A live value**: a `Feed` in the service, a `get` in the view's render.
- **A panel**: its variant in `glint-host/src/panel_kind.rs` (title, size) and
  `menu_kind.rs`, its title in `glint-i18n`, its view in `glint-panels`.
- **A service**: a module of the crate of its domain, or a new crate in
  `crates/services` (then list it in the root `Cargo.toml`).
- **A language**: a file in `glint-i18n/src/locales`.
- **A settings page**: a file in `glint-settings-panel`.

## How the dock is drawn

```
┌──────────────────────────────┐  dock window (GPUI), transparent background,
│  pill tint, text, widgets    │  owned by the glass window: always right above it
└──────────────────────────────┘
┌──────────────────────────────┐  glass window: Direct3D 11 + DirectComposition,
│  Clear Glass                 │  never takes the mouse or the focus
└──────────────────────────────┘
         desktop / windows
```

- **Two windows.** GPUI composes its window on the non-topmost
  DirectComposition target; a window has only one, and the topmost one would
  draw over the interface (`glint-glass/src/window.rs`).
- **Motion without lag.** Nothing moves windows during a slide. The dock
  hands the same `Slide` or `Grow` to the glass, and both evaluate it for the
  next vblank (`glint-platform/src/frame_clock.rs`). The slide is a critically
  damped spring: exact at any instant, and turned around without a jump.
- **Ready to appear.** Away, the windows stay on the screen, clipped to
  nothing: the next frame shows at once.
- **Frame rate.** GPUI draws inactive windows at 30 frames a second, and
  Glint's are never active: that limit is off, and views that move ask for
  their frames through `glint_ui::frames`, which holds the limit chosen in
  Settings (the screen's rate by default).
- **One window over the screen, clipped.** A window region limits both
  windows to the pill and the open menus; elsewhere clicks reach the apps
  behind. The windows keep the size of the work area: resizing them as menus
  open would blink.
- **Pictures.** GPUI keeps an image atlas per window. Icons and pictures are
  kept while the last frame of a window has them, then taken out of every
  window's atlas (`glint-ui/src/screen.rs`): a window that draws them calls
  `frame_starts` in its render.
- **Continuous corners everywhere.** The glass (a distance field in the
  shader), the interface (`glint-ui/src/paint.rs`) and the window regions all
  come from `glint-geometry/src/corner.rs`.
- **Shadows by the glass**, outside the shapes only: GPUI's would darken the
  glass through the translucent tint.
- **No glass** (no Direct3D 11, capture refused): the pill turns into an
  opaque pane, the dock keeps working.

## Other programs' windows

The dock minimizes, restores and closes them through `glint_platform::window`.
Windows refuses most calls on a program run as administrator: those go as its
system menu's commands, which pass. Such a window has no genie.

## Memory

- **One Direct3D device** for the glass panes and the genie
  (`glint_platform::gpu`): the context is drawn with under its lock, and each
  swap chain waits on its own frame queue. GPUI makes its own.
- **Shaders compiled at build time** (`glint-hlsl`): the app never loads the
  compiler.
- **Capture** (`glint-glass/src/capture/wgc.rs`): a frame pool of one buffer,
  and a copy of the rows under the glass alone for what stays put (the desktop,
  a maximized window).
- **Away 5 s**, the glass closes its captures and frees its textures; the genie
  frees its swap chain after each flight.
- **Only Clear Glass has glass**: with the dark and white themes no capture
  runs and the pane's renderer is not made (no shadow either, it was the
  glass's).
- **Costly readings on demand**: the graphics card's counters and the
  temperatures are read only while a view shows them (`want_gpu`,
  `want_temperatures`), and a stopped feed closes what it held
  (`Feed::releasing`).
- **The log tells what is resident** (`memory:` lines, a minute after launch,
  then every 10 min at rest).
- **Idle 3 s**, then every 10 s, the process gives its working set back to
  Windows (`glint_platform::memory`).
