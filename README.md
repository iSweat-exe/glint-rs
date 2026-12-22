# Glint

A glass dock for Windows 11, written in Rust: the interface with
[GPUI](https://gpui.rs), the Clear Glass with Direct3D 11 in a window of its
own.

Copyright (c) 2026 Glint (micro-entreprise). All rights
reserved: see [LICENSE](LICENSE).

## Run it

Needs Windows 11 and the MSVC toolchain (Visual Studio Build Tools with the
Windows SDK: GPUI compiles its shaders with `fxc.exe`). `rustup` picks the
Rust version from `rust-toolchain.toml`.

```powershell
cargo run --release
```

## Check it

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo xtask layers         # dependencies between layers
```

## Release it

`main` is production. Each pull request bumps the version and writes its notes:

```powershell
cargo xtask bump patch      # or minor, major; then fill in CHANGELOG.md
```

CI checks it; once merged, the `Release` workflow builds the installer, signs
it and publishes it on GitHub, and installed copies update themselves.

### Once: the signing key

```powershell
cargo xtask keygen
```

It asks for a password, writes the private key to `~\.glint\signing.key` and
the public one to `crates/services/glint-update/release-key.pub`.

1. Commit `release-key.pub`.
2. In the repository's Settings > Secrets and variables > Actions, add
   `GLINT_SIGNING_KEY` (content of `signing.key`) and `GLINT_SIGNING_PASSWORD`.
3. Keep a backup of the key and its password: without them, installed copies
   can no longer be updated.

## Where things are

| | |
| --- | --- |
| [apps/glint](apps/glint) | the executable |
| [crates](crates) | the code, in five layers: see [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| [tools/xtask](tools/xtask) | the repository's checks and release tasks |
| [branding](branding) | the icon and the banner |
| [docs](docs) | architecture, how to add things, ideas |

## Switches (environment variables)

| | |
| --- | --- |
| `GLINT_DOCK_PEEK=0` | the dock stays up |
| `GLINT_SECOND=1` | runs next to another Glint (without the tray listener) |
| `GLINT_DOCK_EDIT=1` | the edit mode at launch |
| `GLINT_DOCK_POINTER=<x>` | a cursor at that x over the bar, for the magnification |
| `GLINT_DOCK_OPEN=…` | a menu open at launch: `settings`, `settings/<page>` (dock, animations, top-bar, mascot, claude, general, about), `gallery`, `launcher`, `tray`, `menu`, `panel:<kind>` (calendar, screen-time, media, clock, weather, system, osu, ai, wallpaper, audio, clipboard, home, posthog) |
| `GLINT_GLASS=desktop` / `monitor` / `gdi` | other capture backends (default: composite) |
| `GLINT_GLASS_GPU=0` | frames through the CPU instead of shared GPU textures |
| `GLINT_GLASS_FPS=30` | capture rate cap (0 = every refresh; default: the settings) |
| `GLINT_GLASS_DEBUG=1` | tints the pixels the glass draws magenta |
| `RUST_LOG=debug` | more logs (`glint.log`, and the console in debug builds) |

## State

Real: the layout (saved), pins, folders, window previews, attention badges,
bar size and position, scrolling when the bar is full, hiding under windows, following the screen, reserving
space, the launcher, the gallery, the widgets (81, in every size, with
their settings, several of each), the 13 panels, Settings, export and import, the genie effect of
minimized windows and the bar at the top of the screen.
Only the gallery's cards are examples: what is not set up says how to set it up.

Also real: Philips Hue (pinned certificate), signed updates from GitHub releases (minisign), the
installer (`cargo xtask installer`: one `Glint_<version>_x64-setup.exe`, built
with Glint's own interface, nothing else to install; it updates in place,
silently with `/S`, and uninstalls with `--uninstall`, `--purge` for the
settings too),
English, French, German, Spanish and Italian (a language picked in Settings,
else Windows'; German, Spanish and Italian fall back to English for the few
texts not translated), Windows' accessibility settings (a contrast theme gives
the system's colours and opaque panes, no transparency effects gives opaque
panes, no animation effects makes the bar and its menus move at once), and the
bubbles under the pointer on the bar's charts (Claude cost, crypto, network,
ping, PostHog) and on a window preview's title. A new app comes into the bar
with a short animation: its room opens, its icon grows and fades in.

Not there yet: Gmail, Search Console and DataFast's data, the screen
reader's announcements.

| Where | What |
| --- | --- |
| `%APPDATA%\Glint\settings.json` | the settings and the layout |
| `%LOCALAPPDATA%\Glint\data` | logs, screen time, pinned clips (encrypted), wallpapers |
| Credential Manager, `Glint/…` | keys, tokens, private calendar links |
