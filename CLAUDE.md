# PicPic

Windows image viewer. WinForms, C#, `net8.0-windows`. Fork of ModuleArt/quick-picture-viewer (QPV, GPL-3, unmaintained since 2023). Fully standalone: no submodules, no other repos. Third-party code only via NuGet or vendored source.

## Keep this file current

Architecture only: project structure, build/run commands, dependencies, conventions. Update in the same change when any of these change. No status, progress, roadmap, or issue lists here.

## Layout

| Path | What |
|:--|:--|
| `PicPic/` | App project (`PicPic.csproj`, WinExe). |
| `PicPic/forms/` | Forms: `MainForm` (viewer), `SettingsForm`, `AboutForm`, `InfoForm`, `MiniViewForm`, `PrintForm`, `PluginManForm`, … |
| `PicPic/typewrappers/` | Format decoders/encoders. Dispatch in `system/FileTypeMan.cs` (`Open`, `Save`; switch on extension). Supported extensions live in `PicPic.Library/Managers/ImageFormats.cs`. |
| `PicPic/typewrappers/engines/` | In-repo engines: `WebpEngine.cs` (libwebp P/Invoke), `IcoEngine.cs`. |
| `PicPic/languages/` | `lang_<code>.resx` UI strings (14 languages), read via `LangMan.Get(key)` (ResourceManager; no generated `.Designer.cs`). |
| `PicPic/resources/` | Icons, images, `dlls/` (libwebp x86/x64, SimplePsd). |
| `PicPic.Library/` | Vendored from ModuleArt/quick-library @ `ffe09a3` (GPL-3). Custom `Qlib*` controls, `ThemeMan`, `LangMan`, `NativeMan`, `UpdateMan`, `PluginMan` (plugins in `%LOCALAPPDATA%\PicPic\plugins`, scanned from disk), `PluginInstaller` (zip manifest/install validation). Owned code now — edit freely. |
| `PicPic.Library.Tests/` | xUnit (`net8.0-windows`) logic tests for plugin manifest validation, install compatibility, folder scan, icons, image format registry. Builds zips in temp dirs; no UI automation. |
| `docs/plugins.md` | Plugin author/user guide (API v4, manifest, zip layout). |
| `assets/` | Brand icon pack (source of truth): SVGs, `png/`, `favicon.ico`, `picpic.ico` (app icon, 16–256). |
| `libs/SimplePsd.dll` | PSD decoder (HintPath reference). |
| `inno-setup/` | QPV-era Inno Setup installer script (hardcoded local paths; not used by any build). |
| `site/` | Website (GitHub Pages "coming soon" page). Deployed by `.github/workflows/pages.yml` on push to `master`; the workflow copies favicons from `assets/` into the build. |
| `.editorconfig` | LF, final newline, trimmed trailing whitespace; tabs size 4 for `*.cs`. Checked by `dotnet format whitespace`. |
| `.gitattributes` | `* text=auto eol=lf` (`*.sln` CRLF). |
| `.git-blame-ignore-revs` | One-time reformat commit(s); skipped by `git blame` (`git config blame.ignoreRevsFile .git-blame-ignore-revs`). |
| `.claude/skills/` | Project skills. `pr-guidelines`: PR title, description and test-plan conventions. |
| `.github/` | Workflows: `ci.yml` (build + `dotnet test` + `dotnet format whitespace --verify-no-changes` on PR + push to `master`, `windows-latest`), `pr-title.yml` (Conventional Commits PR title), `codeql.yml` (C# CodeQL: PR, push to `master`, weekly), `pages.yml` (site), `release.yml` (manual `workflow_dispatch` from `master`, inputs `version` + `prerelease`: publishes self-contained single-file + framework-dependent win-x64 zips, creates tag `v<version>` + GitHub release). `dependabot.yml`: monthly `nuget` + `github-actions`, one grouped PR per ecosystem. |

## Build

Requires .NET 8 SDK.

```bash
dotnet restore
dotnet build
dotnet test
dotnet run --project PicPic
```

Warnings are errors (`TreatWarningsAsErrors` in every csproj). Existing warnings listed per project in `WarningsNotAsErrors`; new warnings fail the build.

## Conventions

- Version is set at release time only: Release workflow passes `-p:Version=<input>`; `Directory.Build.props` writes it into `AssemblyVersion`/`AssemblyFileVersion` (About box reads it). Default `0.0.0` for local builds. Tags `v0.1.0`. No version in source to keep in sync.
- Workflow `name:`s use a prefix (`CI:`, `PR:`, `Site:`, `Release:`) so the Actions sidebar groups them.
- UI layout in `*.Designer.cs`, logic in code-behind. Edit Designer files by hand; no Visual Studio required.
- Formatting: run `dotnet format whitespace` before pushing; CI fails on diffs. Reformat-only commits → add SHA to `.git-blame-ignore-revs`.
- Don't enable `Nullable`/`ImplicitUsings` project-wide (legacy code floods warnings).
- Formats: `PicPic.Library/Managers/ImageFormats.cs` owns the extension list (open/save dialog filters, save eligibility, save filter index). New format → add an entry there, a decoder wrapper registered in `FileTypeMan.Open`, and an encoder case in `FileTypeMan.Save` if `canSave`. No extension literals in `MainForm`.
- New user-visible strings → add key to every `languages/lang_*.resx` (English text as fallback).
- No network calls to ModuleArt endpoints. No new heavy runtimes (Chromium, WebView2, Magick.NET).
- Keep GPL-3 and Module Art copyright notices; add PicPic notices alongside.
- Icon change → update `assets/` first, regenerate `assets/picpic.ico`, then sync: `$this.Icon` in every form `.resx`, `logoPictureBox.Image` in `AboutForm.resx`. Exe icon + output `picpic.ico` come from `assets/picpic.ico` via csproj.
- PR titles follow Conventional Commits (squash merge uses PR title); checked by `pr-title.yml`.
- One phase per branch + PR.
