# PicPic

Windows image viewer: Rust + Slint, x64 only. Based on `dragonofmercy/image-viewer` (BSD-3), full history kept. Standalone repo, not a GitHub fork.

Guide to what the code does not show. Look up dependencies and structure in the code. `.claude/rules/` load by path. Change contradicts or extends a rule or this file → update it in the same change. No status or roadmap here.

## Layout

- `viewer-core/`: no UI. Decode/encode, metadata, folder navigation, settings, file associations, translations. Integration tests in `viewer-core/tests/`.
- `app/`: the exe. `src/controller.rs` connects document, loader, image view and UI; `src/win/` wraps Win32; `ui/` is Slint.
- `native/`: runtime DLLs, copied next to the binaries by `viewer-core/build.rs`. Versions and hashes in `native/README.md`.
- `patches/`: patched crates. Slint upgrade → re-apply the change per `patches/README.md`, or cargo drops it with only a warning.
- `installer/`: NSIS setup, per-user.
- `THIRD-PARTY-NOTICES.txt`: ships with the binaries. By hand down to its `generated` line, below it written by `licenses/generate.ps1`. `Cargo.lock` changed → run the script (PowerShell 7.4 or later and `cargo-about`, version in the script), also on Dependabot PRs.

## Build and test

Needs Windows, rustup (version from `rust-toolchain.toml`), Visual Studio Build Tools with the C++ workload.

```bash
cargo build
cargo test -p <crate> <filter>
cargo run -p picpic -- <image path>
```

Checks, same as CI (`.github/workflows/ci.yml`):

```bash
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features   # opens app windows; without --all-features: no end-to-end tests
typos              # config: typos.toml
cargo deny check   # advisories, licenses, sources: deny.toml
cargo shear        # unused dependencies
pwsh licenses/generate.ps1   # must leave THIRD-PARTY-NOTICES.txt unchanged
```

- Linux (cloud sessions): the app and its tests do not run there. Say what was not run on Windows; never report it as verified.
- Linux: `.claude/clippy-windows.sh -- -D warnings` instead of `cargo clippy`. Type-checks and lints everything for the Windows target, no SDK needed. Does not link or run anything: CI does.
- Lint exception → `#[allow]` on the item with the reason in a comment, not in `Cargo.toml`.
- Never run `cargo test -- --ignored` unasked: those tests overwrite the clipboard and put a file in the recycle bin.
- End-to-end tests: `app/tests/e2e/`, real exe in a private registry key and temp folder, which also names the instance: only launches in one `Environment` find each other. Never let one use the clipboard, delete a file through the app or open a native dialog. Under a test the app writes the wallpaper file but does not hand it to Windows (`app/src/win/wallpaper.rs`): no test changes the wallpaper, and one that does is `#[ignore]`.
- UI change → needs a look at the running app in light and dark. Cannot run it → look at the `screenshots` artifact of the PR's CI run, and tell the user what it does not show. New UI state → add a screenshot of it to `app/tests/e2e/main.rs`.

## Code

- Pure logic goes in its own module with unit tests (as `viewport.rs`, `crop.rs`, `ui_state.rs`); `controller.rs` only wires it.
- Never hold a `RefCell` borrow of the document across a call into Slint or `ImageHost`: they call back into the controller → panic.
- Decode, encode and network run on worker threads; results return through the Slint event loop.
- Image files, EXIF and clipboard data are untrusted: bounds-check, no panic on bad input.
- Comments that mention 1.x refer to the original C# app.

## Upstream and licensing

- Keep rebrand and refactor diffs small: upstream fixes are still merged in.
- Upstream remote (`git remote add upstream https://github.com/dragonofmercy/image-viewer.git`) → fetch with `--no-tags`: its `v2.x` tags would mix with PicPic versions.
- `LICENSE` keeps the original copyright line. About dialog keeps `AboutSlint` (required by the Slint Royalty-free license) and the third-party list.
- Never copy code from `PicPic-Archived` or Quick Picture Viewer: GPL-3. Re-implement the behavior.

## Git

- One change per branch + PR, never straight to `main`.
- Always open PRs as draft. Finish any work left before marking ready.
- No local compile: GitHub Actions builds and tests.
- Asked to watch CI → `check-ci` skill: all checks pass, screenshots and real setup size looked at, then PR marked ready.
- Conventional Commits for commits and PR titles: single-line subject + optional one-sentence body.
