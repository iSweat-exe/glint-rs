# glint-dock (R&D)

The Glint dock **without Tauri and without WebView2**: the UI is drawn by
[GPUI](https://gpui.rs) (Zed's GPU UI framework), the Clear Glass by the
Tauri app's native renderer, moved into a window of its own. A test, not the
app: the Tauri dock's interface, ported as mocks: the bar (apps, sample
widgets, edit mode), Settings in full, the widget gallery, the launcher, the
system tray and the widgets' panels, over a backend whose services return
sample data until they are ported.

## Run it (Windows)

```powershell
cd rnd\glint-dock
cargo run --release
```

Needs the MSVC toolchain (Visual Studio Build Tools with the Windows SDK:
GPUI compiles its shaders with `fxc.exe` in release builds). `rustup` picks
the toolchain from `rust-toolchain.toml` (1.100, what Zed pins at the GPUI
revision used here). In a debug build (`cargo run`), logs go to the console;
`RUST_LOG=debug` adds the glass's presents per second.

What to look at:

- the pill rises at launch, then slides away 0.7 s after the cursor leaves it;
  push the cursor against the bottom edge under it to bring it back. The glass
  must move with the pill, frame for frame, both ways;
- the glass refracts the windows under the dock, not the dock itself;
- the dock never takes the focus from the app in use;
- the menus (content not ported yet, a title and a placeholder line):
  - right-click on the pill: the dock menu (Quit works, the rest logs
    "not in the R&D dock yet");
  - the magnifier button or **Alt+Space**: the launcher;
  - the chevron button: the system tray popover;
  - the clock: its panel.

  Popovers grow out of what opened them and shrink back into it, with the
  glass following frame for frame. A click outside (any app), another app
  coming to the front, or a second click on the same item closes them.
- clicks around the pill and menus reach the apps behind.

Switches (environment variables):

| | |
|---|---|
| `GLINT_DOCK_PEEK=0` | the dock stays up |
| `GLINT_GLASS=desktop` / `monitor` / `gdi` | other capture backends (default: composite) |
| `GLINT_GLASS_GPU=0` | frames through the CPU instead of shared GPU textures |
| `GLINT_GLASS_FPS=30` | capture rate cap (0 = every refresh; default 60) |
| `GLINT_GLASS_DEBUG=1` | tints the pixels the glass draws magenta |
| `GLINT_DOCK_OPEN=…` | a menu open at launch: `settings`, `settings/dock`, `settings/general`, `gallery`, `launcher`, `tray`, `menu`, `panel:<kind>` (calendar, screen-time, media, clock, weather, system, osu, ai, wallpaper, audio, clipboard, home, posthog) |
| `GLINT_DOCK_EDIT=1` | the edit mode at launch |

## Where things are

| | |
|---|---|
| `src/bar.rs` | what the bar shows: wallpaper, apps, separator, the sample widgets, the tray chevron |
| `src/dock.rs` | the bar's place, hover, clicks, edit mode, menus, settings applied |
| `src/menus.rs` | each menu's place, size and motion; the right-click menu |
| `src/panels/` | what menus show: `settings.rs`, `gallery.rs`, `launcher.rs`, `tray.rs`, and one file per widget panel |
| `src/ui/` | the theme (dark, white, Clear) and the controls (toggle, segmented, slider, rows, sections...) |
| `src/backend/` | one module per Tauri service (`src-tauri/src`); mocks with a `TODO(port)` naming the file to port. `settings.rs` is real: saved to `%APPDATA%\Glint\rnd-dock.json` |
| `src/catalog.rs` | the 81 widgets of the gallery, their category, panel and default size |
| `assets/icons` | the Tauri app's inline SVG icons, as files (embedded by `build.rs`, served by `src/assets.rs`) |
| `assets/fonts` | Inter (static weights made from the Tauri app's Inter Variable; SIL OFL, `LICENSE-Inter.txt`) |
| `src/strings.rs` | English and French (German, Spanish, Italian fall back to English) |

Apps are real (`backend/apps.rs`, ported): the first-run pins, Start's
apps, the running ones (dots), their shell icons, launching or focusing
them. Metrics and colours follow the Tauri app's CSS and `tokens.ts`.

What Settings changes now: the glass's look and frame rate, the theme and
accent, the language. The rest is saved and handed to the backend's mocks
(taskbar, reserve space, startup...). The bar's size and position are saved
but not applied yet.

## How it is put together

```
┌──────────────────────────────┐  dock window (GPUI), transparent background,
│  pill tint, text, widgets    │  owned by the glass window: always right above it
└──────────────────────────────┘
┌──────────────────────────────┐  glass window: D3D11 + DirectComposition,
│  Clear Glass (native.rs)     │  never takes the mouse or the focus
└──────────────────────────────┘
         desktop / windows
```

- **Why two windows.** GPUI composes its window with
  `CreateTargetForHwnd(hwnd, topmost = false)`, the target the Tauri app put
  its glass on (under WebView2). A window has one target per `topmost` value,
  and the other one would draw over the UI. See `src/glass/window.rs`.
- **Order and place.** The dock window is *owned* by the glass window, so
  Windows keeps it right above. The glass window covers the dock's client
  area, re-placed when the dock window moves.
- **Motion without lag.** Nothing moves windows during a slide. The dock
  hands the same `Slide` (from, to, start, duration, curve) to the glass once,
  and both evaluate it for the next vblank (`DwmGetCompositionTimingInfo`), with
  one frame in flight at most on the glass side. Two swap chains, presented
  apart, showing the same instant. See `src/slide.rs`, `src/clock.rs`.
- **One window over the screen, clipped.** The dock window covers the work
  area so menus can open anywhere (the launcher sits a fifth down the
  screen). A window region limits both windows to the pill and the open
  menus (plus room for shadows), as the Tauri dock does: elsewhere, clicks go
  to the apps behind.
- **Shapes and their motion, once.** Every shape (pill, menu, panel) is a
  rounded rectangle plus how it moves: the pill's `Slide`, a menu's `Grow`
  (from 35 % at its anchor, 10 px lower, with a spring-like overshoot, as
  DockPopover.tsx). The dock hands them to the glass in-process, and both
  evaluate them for the same vblank. See `src/slide.rs`, `src/menus.rs`.
- **Apple's continuous corners.** No quarter circles: every round shape
  uses the corner UIKit draws for `UIBezierPath(roundedRect:cornerRadius:)`
  (the curve eases in over 1.53 r along each edge), in `src/corner.rs`. The
  glass computes its distance field from a polyline of that curve (the
  shader), GPUI paints the tints, strokes and hover highlights as paths of it
  (`src/paint.rs`; GPUI's own `rounded` is circular), and the window regions
  are polygons of it.
- **Shadows by the glass.** GPUI paints an outer shadow under the whole box,
  which would darken the glass through the translucent tint. The glass shader
  draws each shape's shadow instead, outside the shape only, with the same
  corners.
- **Capture.** The Tauri app's backends, unchanged (`wgc.rs`, `composite.rs`,
  `gdi.rs`): the desktop window plus each window under the dock, stacked on
  the GPU. Windows of this process are skipped, so neither window is ever in
  the picture.
- **No glass** (no D3D11, capture refused...): the pill turns into an
  opaque-looking pane, the dock keeps working.

## Writing a widget

A widget is a GPUI view: its data in a struct, its look in `render`. See
`src/widgets/clock.rs`:

```rust
impl Render for Clock {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_end()
            .child(div().text_size(px(15.0)).font_weight(FontWeight::SEMIBOLD).child(self.time.clone()))
            .child(div().text_size(px(11.0)).text_color(hsla(0.0, 0.0, 1.0, 0.72)).child(self.date.clone()))
    }
}
```

Its provider is called directly, and `cx.notify()` redraws it. Accessibility
goes on the element (`.role(Role::Label).aria_label(...)`): GPUI exposes it
to Narrator through AccessKit.

## Tests

`cargo test` (any OS): the slide and grow curves, the continuous corner,
the vblank arithmetic and the displacement profile, checked against
`src/glass/liquid.ts`. On Windows it
also compiles both HLSL shaders and checks the uniform layout.

## Not done here

The services behind the interface (every `TODO(port)` in `src/backend`),
the widgets themselves (the bar shows mocks), drag and drop
in the edit mode, saving the layout, the taskbar takeover, the app bar,
dodging windows, multiple screens. Menus do not take the keyboard yet (the dock never takes the focus,
so no typing in the launcher and no Escape). The
Tauri app in `src-tauri/` is untouched.
