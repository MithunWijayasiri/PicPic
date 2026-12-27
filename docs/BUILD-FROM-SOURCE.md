# Build from source

## Requirements

- Windows 10 version 1809 or later (x64)
- [rustup](https://rustup.rs/). It installs the Rust version named in `rust-toolchain.toml`.
- Visual Studio Build Tools with the **Desktop development with C++** workload

## Build and run

```bash
cargo build --release
```

The app is `target\release\PicPic.exe`. The build copies the DLLs from `native\` next to it, and they must stay there: the C++ runtime is needed to start the app, libheif to open HEIC, HEIF and AVIF files, and libjxl to save JPEG XL.

To run a debug build with an image:

```bash
cargo run -p picpic -- <image path>
```

## Checks

CI runs these on every pull request. `cargo test` opens app windows.

```bash
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

CI also runs [typos](https://github.com/crate-ci/typos), [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) (`cargo deny check`) and [cargo-shear](https://github.com/Boshen/cargo-shear) (`cargo shear`).

## Installer

The setup script is `installer\PicPic.nsi`, built with [NSIS](https://nsis.sourceforge.io/). The paths must be absolute:

```bash
makensis /DVERSION=<x.y.z> "/DSRCDIR=<folder with PicPic.exe and the DLLs>" "/DOUTFILE=<setup path>" installer\PicPic.nsi
```

To get a test setup and portable zip without build tools, run the **Build** workflow on GitHub (`.github/workflows/build.yml`).
