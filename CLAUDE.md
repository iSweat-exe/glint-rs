# Glint: rules for Claude

A dock for Windows 11 in Rust (GPUI). Layout: [README.md](README.md),
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). `OLD/` is the previous app, a
reference that is never edited.

## 1. Ask before doing

**Every request that changes the project starts with questions**, before any
file is edited: use the `AskUserQuestion` tool, in the user's language, with a
recommended answer first. Read the code first, so that the questions are about
real choices: scope, behaviour, look, and the version level if it is not
obvious. Wait for the answers.

A request that only asks for information is answered directly.

## 2. Every change is a new version

`main` is production: each pull request merged there is released, and installed
copies of Glint update to it. So **every pull request bumps the version**, the
smallest ones included (CI refuses it otherwise):

```bash
cargo xtask bump patch   # fix, docs, tooling, small adjustment
cargo xtask bump minor   # new feature or visible change
cargo xtask bump major   # breaks settings or data: only if the user agrees
```

It sets `Cargo.toml` and `Cargo.lock` and opens a section in `CHANGELOG.md`.
Write it **in English, for the user of the app**: Glint shows it after the
update. Never set the version by hand. Bump once per pull request.

If `main` moved and took the same number: merge `main`, keep its changelog
section, and renumber yours above it.

## 3. From request to production

1. Ask (section 1).
2. Work on a branch, never on `main`.
3. Make the change, with its tests. Bump the version (section 2).
4. Check (below), commit, push, open a pull request.
5. Wait for the `check` job. Red: fix and push. Green: **merge it (squash)**,
   without asking again. Never merge a red or running pull request, and never
   skip or disable a test to make it green.
6. Check that the `Release` workflow published the version, and say so.

## 4. Checks

```bash
cargo fmt --all --check
cargo xtask layers
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

The app only builds on Windows. On Linux (cloud sessions), run `cargo fmt`,
`cargo test -p xtask` and, for the crates you touched, `cargo clippy -p <crate>
--target x86_64-pc-windows-msvc`; CI is the real check. Say what was not run.

## 5. Releases

`.github/workflows/release.yml` builds the installer, signs it and publishes
`v<version>` with `latest.json`, the feed Glint reads. The private key is a
repository secret: never ask for it in the chat, never commit it. Changing
`crates/services/glint-update/release-key.pub` cuts installed copies off from
updates.
