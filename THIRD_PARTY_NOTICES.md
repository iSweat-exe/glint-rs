# Third-party notices

Glint's own code is proprietary (see [LICENSE](LICENSE)). It includes:

| Component | License | Where |
| --- | --- | --- |
| Inter | SIL Open Font License 1.1 | `crates/ui/glint-assets/assets/fonts` ([text](crates/ui/glint-assets/assets/fonts/LICENSE-Inter.txt)) |
| GPUI and the crates it needs (Zed Industries) | Apache-2.0 | git dependency pinned in `Cargo.toml` |
| Genie effect, and the springs of the dock and its magnification, from [Muelle](https://github.com/CrafterStation/Muelle) | MIT, below | `crates/foundation/glint-geometry/src/genie.rs`, `motion.rs`, `magnify.rs`, `crates/platform/glint-genie-hook` |
| Claude logo, a trademark of Anthropic | used to name the service | `crates/ui/glint-assets/assets/icons/claude.svg` |
| Other Rust crates | permissive licenses only | `Cargo.lock` |

A release must ship the full license texts of these components. Generate them
from `Cargo.lock` (for example with `cargo about`); this file is the summary,
not that list.

## Muelle (MIT)

```text
MIT License

Copyright (c) 2026 Muelle contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
