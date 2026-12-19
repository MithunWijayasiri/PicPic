<p align="center">
  <img src="assets/picpic-icon.svg" width="96" height="96" alt="">
</p>

<h1 align="center">PicPic</h1>

<p align="center">
  A fast, minimal image viewer for Windows.
</p>

> [!WARNING]
> **This project is archived and no longer maintained.** I only wanted a lightweight image viewer, and [dragonofmercy/image-viewer](https://github.com/dragonofmercy/image-viewer) already does that, so there is no need to build my own. Please use it instead. Existing builds remain on the [Releases](https://github.com/MithunWijayasiri/PicPic/releases) page.

PicPic is a fork of [Quick Picture Viewer](https://github.com/ModuleArt/quick-picture-viewer) by Module Art, which is no longer maintained. It aimed for a cleaner, distraction-free UI, modern .NET, and support for newer image formats.

## Features

- Opens .png, .jpg, .jpeg, .jpe, .jfif, .exif, .gif, .bmp, .dib, .rle, .tiff, .tif, .ico, .webp, .svg, .dds, .tga, .psd and .cr2
- Basic editing: rotate, flip, crop, change file type
- Picture-in-picture, frameless and always-on-top modes
- Slideshow and checkerboard background
- Print or export to PDF
- Set an image as the desktop background
- Image details view
- Dark mode

## Plugins

PicPic loads plugins compatible with Quick Picture Viewer, such as [qpv-plugins](https://github.com/ModuleArt/qpv-plugins). See the [plugin guide](docs/plugins.md) to install or write one.

## Building

Requires Windows and the [.NET 8 SDK](https://dotnet.microsoft.com/download/dotnet/8.0).

```powershell
git clone https://github.com/MithunWijayasiri/PicPic
cd PicPic
dotnet build
```

## Credits

PicPic is built on Quick Picture Viewer by [Module Art](https://github.com/ModuleArt) and its contributors.

<details>
<summary>Quick Picture Viewer contributors</summary>

Code:

- [Beelink](https://github.com/Beelink): original author
- [adriengivry](https://github.com/adriengivry): texture filtering modes
- [FLeXyo](https://github.com/FLeXyo): open folder recursively

Translations:

- Arabic: [Jalal-Althahab](https://github.com/Jalal-Althahab)
- Chinese: [jiwangyihao](https://github.com/jiwangyihao)
- Croatian: [anotherus3r](https://github.com/anotherus3r)
- French: [b0bdN](https://github.com/b0bdN)
- German: [l-33ter](https://github.com/l-33ter), [tomo2403](https://github.com/tomo2403)
- Hungarian: [KristofKekesi](https://github.com/KristofKekesi)
- Russian: [Beelink](https://github.com/Beelink)
- Spanish: [asluppiter](https://github.com/asluppiter), [Alplox](https://github.com/Alplox)
- Turkish: [ataberkcemunal](https://github.com/ataberkcemunal)
- Ukrainian: [koliasa](https://github.com/koliasa)

</details>

## License

[GPL-3.0](LICENSE), the same as Quick Picture Viewer.
