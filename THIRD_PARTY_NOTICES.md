# Third-party notices

Glint's own code is proprietary (see [LICENSE](LICENSE)). It includes:

| Component | License | Where |
| --- | --- | --- |
| Inter | SIL Open Font License 1.1 | `crates/ui/glint-assets/assets/fonts` ([text](crates/ui/glint-assets/assets/fonts/LICENSE-Inter.txt)) |
| GPUI and the crates it needs (Zed Industries) | Apache-2.0 | git dependency pinned in `Cargo.toml` |
| Other Rust crates | permissive licenses only, listed in [deny.toml](deny.toml) | `Cargo.lock` |

A release must ship the full license texts of these components. Generate them
from `Cargo.lock` (for example with `cargo about`); this file is the summary,
not that list.
