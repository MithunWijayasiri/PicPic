---
paths:
  - "app/src/feed.rs"
  - "app/src/updates.rs"
  - "app/src/install.rs"
  - "app/src/launch.rs"
  - "app/build.rs"
  - "app/Cargo.toml"
  - "installer/**"
  - "viewer-core/src/association.rs"
  - "viewer-core/src/settings.rs"
---

# App identity

Name, exe, registry keys, install folder, URI protocol, toast id (`AUMID`) and update feed are repeated in Rust and in the NSIS script. Change one → change all, then grep for the old value.

- Must differ from upstream's values, or PicPic and Image Viewer overwrite each other's settings, file associations and uninstall entry.
- Must not change after the first PicPic release without a migration: users lose settings and associations.
- `FEED_URL` and `PUBLIC_KEY` in `feed.rs` belong together. Never publish a release while either is upstream's: users would be offered upstream's app as an update.
- The updater runs a setup only after its minisign signature and file name check out. Never weaken or skip that.
- Signing secret key: never in the repo, logs or chat. Only in GitHub Actions secrets and the owner's backup.
