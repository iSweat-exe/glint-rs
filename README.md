# Glint

A glass dock for Windows 11, written in Rust: the interface with
[GPUI](https://gpui.rs), the Clear Glass with Direct3D 11 in a window of its
own. No Tauri, no WebView2.

Private repository. Copyright (c) 2026 Glint (micro-entreprise). All rights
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
cargo xtask headers        # copyright notices (--fix adds them)
cargo xtask layers         # dependencies between layers
```

## Where things are

| | |
| --- | --- |
| [apps/glint](apps/glint) | the executable |
| [crates](crates) | the code, in five layers: see [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| [tools/xtask](tools/xtask) | the repository's checks |
| [branding](branding) | the icon and the banner |
| [docs](docs) | architecture, how to add things, ideas |
| [OLD](OLD) | the previous app (Tauri) and its website: the reference to port from, not built here |

## Switches (environment variables)

| | |
| --- | --- |
| `GLINT_DOCK_PEEK=0` | the dock stays up |
| `GLINT_DOCK_EDIT=1` | the edit mode at launch |
| `GLINT_DOCK_POINTER=<x>` | a cursor at that x over the bar, for the magnification |
| `GLINT_DOCK_OPEN=…` | a menu open at launch: `settings`, `settings/dock`, `settings/general`, `gallery`, `launcher`, `tray`, `menu`, `panel:<kind>` (calendar, screen-time, media, clock, weather, system, osu, ai, wallpaper, audio, clipboard, home, posthog) |
| `GLINT_GLASS=desktop` / `monitor` / `gdi` | other capture backends (default: composite) |
| `GLINT_GLASS_GPU=0` | frames through the CPU instead of shared GPU textures |
| `GLINT_GLASS_FPS=30` | capture rate cap (0 = every refresh; default 60) |
| `GLINT_GLASS_DEBUG=1` | tints the pixels the glass draws magenta |
| `RUST_LOG=debug` | more logs (console, debug builds) |

## State

The apps are real. The other services return sample data until they are
ported from `OLD`: each has a `TODO(port)` naming the file to port. Not done
either: saving the layout, drag and drop, reserving screen space, multiple
screens, keyboard input in the menus.
