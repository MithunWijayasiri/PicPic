---
paths:
  - "app/src/feed.rs"
  - "app/src/updates.rs"
  - "app/src/install.rs"
  - "app/src/launch.rs"
  - "app/src/win/instance.rs"
  - "app/build.rs"
  - "app/Cargo.toml"
  - "installer/**"
  - ".github/workflows/build.yml"
  - ".github/workflows/release.yml"
  - "viewer-core/src/association.rs"
  - "viewer-core/src/settings.rs"
---

# App identity

Name, exe, registry keys, install folder, URI protocol, toast id (`AUMID`) and update feed are repeated in Rust, in the NSIS script and in the smoke test of `build.yml`. Change one → change all, then grep for the old value.

- Name and exe `PicPic`, publisher `Mithun Wijayasiri`, settings key `SOFTWARE\Mithun Wijayasiri\PicPic`, ProgIDs `PicPic.<ext>`, protocol `picpic:`, `AUMID` `MithunWijayasiri.PicPic`, setup `PicPic-<version>-setup.exe`.
- Instance name `MithunWijayasiri.PicPic.Instance` + user SID (`app/src/win/instance.rs`): window class and mutex by which a new process finds the running one. Under the `e2e` feature the private registry key is added, so tests never join a real PicPic or each other.
- Message format between two processes (`app/src/handover.rs`) changed → change `MESSAGE` in `instance.rs`.
- Must differ from upstream's values, or PicPic and Image Viewer overwrite each other's settings, file associations and uninstall entry.
- Must not change after the first PicPic release without a migration: users lose settings and associations.
- `FEED_URL` and `PUBLIC_KEY` in `feed.rs` belong together. Both are PicPic's own: a setup verifies only when signed with the owner's secret key.
- The test keys and `app/src/testdata/` are throwaway: a new setup name or test payload → new key pair with minisign 2.x, and delete its secret key.
- The updater runs a setup only after its minisign signature and file name check out. Never weaken or skip that.
- Asset names, tag `v<version>`, `latest.json` and the signature file (`.minisig2`) are written by `release.yml` and read by `feed.rs` and `updates.rs` → change both sides together.
- Signing secret key: never in the repo, logs or chat. Only in GitHub Actions secrets and the owner's backup.
