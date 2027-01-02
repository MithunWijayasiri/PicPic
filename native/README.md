# Native runtime DLLs

Loaded at runtime by `viewer-core`: `src\picture\heif.rs` for HEIC / HEIF / AVIF. `viewer-core\build.rs` copies every `*.dll` here next to the built binaries. Test executables are elsewhere: a test that loads one of these DLLs calls `fixture_dir()` (`viewer-core\tests\support`), which copies them beside it.

| File | Version | Source | SHA-256 |
|------|---------|--------|---------|
| `libheif.dll` | libheif 1.20.2 (x64) | NuGet `LibHeif.Native.Runtime` 1.20.2, `runtimes\win-x64\native\` | `D7CB4F5AB61DEC6C2619A502763608CF69EC73ED421700C4FEF03D60ADC4B621` |
| `msvcp140.dll` | 14.44.35211.0 | Microsoft Visual C++ 2015-2022 redistributable, x64 (copied from the native folder of upstream's C# app) | `0F885B509A685D2BBFA652FED26B5FB31D88FBDAB0A978C641D1C7B8AA460AA9` |
| `vcruntime140.dll` | 14.44.35211.0 | same | `D5E4D9A3E835FA679450145D6A7D94E36573A509317111904D9B3712C30D9066` |
| `vcruntime140_1.dll` | 14.44.35211.0 | same | `1F2D41C4AA5DB0BC33EBF7B66D72943A817D7CE6CBE880502A9403823633093F` |

`libheif.dll` is built from [strukturag/libheif](https://github.com/strukturag/libheif) with the `release-noplugins` preset: HEVC (libde265) and AV1 (dav1d / libaom) codecs are compiled in, no plugin files needed. It decodes HEVC and AV1 and encodes AV1 only.

## Compiled into the DLLs

| In | Library | Version | How it is known |
|----|---------|---------|-----------------|
| `libheif.dll` | libde265 | 1.0.16 | The string its version function returns |
| `libheif.dll` | dav1d | 1.5.3 (inferred) | No version string. Its assembly matches 1.5.2 and 1.5.3, its `w_mask` C code only 1.5.3 |
| `libheif.dll` | aom | 3.13.1 | Its version string |

libsharpyuv, x265, libjpeg and zlib are not in `libheif.dll`. The NuGet package's build repository is not public, so its exact build options and patches are unknown.

Changing a DLL → update `THIRD-PARTY-NOTICES.txt` (sections 1 and 2: versions, license texts, source archives and their hashes) and the About dialog's list.

The FFI in `heif.rs` follows the libheif 1.20.2 C headers. Upgrading this DLL means re-checking those prototypes and enum values.
