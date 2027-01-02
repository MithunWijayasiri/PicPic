# Native runtime DLLs

Loaded at runtime by `viewer-core`: `src\picture\heif.rs` for HEIC / HEIF / AVIF. `viewer-core\build.rs` copies every `*.dll` here next to the built binaries. Test executables are elsewhere: a test that loads one of these DLLs calls `fixture_dir()` (`viewer-core\tests\support`), which copies them beside it.

| File | Version | Source | SHA-256 |
|------|---------|--------|---------|
| `libheif.dll` | libheif 1.23.7 (x64) | Built from source via `.github/workflows/build-libheif.yml` (decode-only, no plugins, no `libaom`) | `5B6ED81D25E2BC17A6561E6F54C2D95257CF6B1593D523CF3A8942E242D3B5CC` |
| `msvcp140.dll` | 14.44.35211.0 | Microsoft Visual C++ 2015-2022 redistributable, x64 (copied from the native folder of upstream's C# app) | `0F885B509A685D2BBFA652FED26B5FB31D88FBDAB0A978C641D1C7B8AA460AA9` |
| `vcruntime140.dll` | 14.44.35211.0 | same | `D5E4D9A3E835FA679450145D6A7D94E36573A509317111904D9B3712C30D9066` |
| `vcruntime140_1.dll` | 14.44.35211.0 | same | `1F2D41C4AA5DB0BC33EBF7B66D72943A817D7CE6CBE880502A9403823633093F` |

`libheif.dll` is built from [strukturag/libheif](https://github.com/strukturag/libheif) with plugins and encoders disabled (`ENABLE_PLUGIN_LOADING=OFF`, `WITH_UNCOMPRESSED_CODEC=OFF`): HEVC (`libde265`) and AV1 (`dav1d`) decoders are compiled in statically, no plugin files needed. It decodes HEVC and AV1 only.

## Compiled into the DLLs

| In | Library | Version | How it is known |
|----|---------|---------|-----------------|
| `libheif.dll` | libde265 | 1.1.3 | Pinned tarball + SHA-256 in `.github/workflows/build-libheif.yml` |
| `libheif.dll` | dav1d | 1.6.0 | Pinned tarball + SHA-256 in `.github/workflows/build-libheif.yml` |

`libaom`, `libsharpyuv`, `x265`, `libjpeg`, `zlib`, and the uncompressed codec are not in `libheif.dll`.

Changing a DLL → update `THIRD-PARTY-NOTICES.txt` (sections 1 and 2: versions, license texts, source archives and their hashes) and the About dialog's list.

The FFI in `heif.rs` follows the libheif 1.23.7 C headers (decode-only symbols; unchanged ABI since 1.20.2). Upgrading this DLL means re-checking those prototypes and enum values.
