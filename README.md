# PicPic

<p align="center"><img src=".github/banner.png" alt="PicPic, an image viewer for Windows" /></p>

<p align="center">
  <a href="https://github.com/MithunWijayasiri/PicPic/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/MithunWijayasiri/PicPic"></a>
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows&logoColor=white">
</p>

PicPic is an image viewer for Windows that opens a picture and lets you move through its folder. It can also crop, rotate, flip, convert and print.

## Features

- Opens JPEG (including `.jfif`), PNG, GIF, BMP, TIFF, TGA, ICO, WebP, SVG, JPEG XL, AVIF and HEIC files, with no codecs to install.
- Steps through the images of a folder in natural order, loading the next one in advance.
- Zooms from 10% to 1000%, fits to the window or shows the actual size, pans by dragging and goes fullscreen.
- Plays animated GIF, WebP and PNG, and lets you pick each size stored in an ICO file.
- Crops (free, original proportions, 1:1, 16:9, 16:10 or 4:3), rotates and flips.
- Saves as JPEG, PNG, WebP, BMP, GIF, TIFF, TGA or JPEG XL, with a quality setting for JPEG and WebP. GIF, WebP and PNG keep their animation.
- Shows photos with a color profile, such as Display P3 or Adobe RGB, in their true colors.
- Keeps EXIF data and the color profile when saving as JPEG, PNG or WebP.
- Copies and pastes through the clipboard, and opens a file you drop on the window.
- Prints, moves files to the recycle bin, and shows file and camera details, with the photo's location on a map.
- Sends the image to an external editor (Paint by default) and reloads it when you switch back after saving.
- Opens the next picture in the window you already have, or in a new one if you prefer.
- Stays above other windows when you turn on **Always on top**.
- Sets the picture as shown, edits included, as your desktop wallpaper: fit, centered or tiled.
- Has light and dark themes and an optional checkerboard behind transparent images.
- Speaks English, French, German, Spanish, Italian, Portuguese (Brazil), Russian and Simplified Chinese.
- Adds itself to the Windows **Open with** menu without changing your default apps.

## Install

You need Windows 10 version 1809 or later, 64-bit (x64).

1. Download `PicPic-<version>-setup.exe` from the [releases page](https://github.com/MithunWijayasiri/PicPic/releases).
2. Run it. If Windows SmartScreen warns you, click **More info**, then **Run anyway**.

The setup installs PicPic for your user in `%LOCALAPPDATA%\Programs\PicPic` and adds a Start menu shortcut. To remove it, open **Settings > Apps > Installed apps** and uninstall PicPic. Your settings are kept, and so is the wallpaper you set, unless you tick **Saved wallpaper** in the uninstaller.

<details>
<summary>Portable zip</summary>

1. Download `PicPic-<version>-portable.zip` from the [releases page](https://github.com/MithunWijayasiri/PicPic/releases).
2. Unzip the whole archive into a folder you will keep.
3. Run `PicPic.exe`.

The portable copy does not check for updates and does not add itself to **Open with**.

</details>

To build it yourself, see [Build from source](docs/BUILD-FROM-SOURCE.md).

## Usage

Open an image with `Ctrl+O`, drop a file on the window, or right-click a file in Explorer and choose **Open with > PicPic**. Scroll to zoom. The arrow keys, the back and forward mouse buttons, or the arrows that appear at the sides of the picture move through the folder.

While PicPic runs, the next picture you open from Explorer replaces the one in its window, and starting PicPic again brings that window to the front. A picture gets a new window instead when it could cost you something: the first window has unsaved edits, is cropping or saving, or has a dialog open. To always get a new window, set **Settings > Open pictures in** to **A new window**.

| Action | Shortcut |
| --- | --- |
| Open | `Ctrl+O` |
| Previous / next image | `←` `↓` / `→` `↑` |
| First / last image | `Home` / `End` |
| Zoom in / out | `+` / `-` |
| Zoom to fit / actual size | `Ctrl+0` / `Ctrl+1` |
| Fullscreen | `F11` |
| Always on top | `Ctrl+T` |
| Crop | `Alt+C` |
| Rotate left / right | `Alt+←` / `Alt+→` |
| Flip horizontally / vertically | `Alt+H` / `Alt+V` |
| Copy / paste | `Ctrl+C` / `Ctrl+V` |
| Save / save as | `Ctrl+S` / `Ctrl+Shift+S` |
| Edit in external editor | `Ctrl+E` |
| File info | `Ctrl+I` |
| Print | `Ctrl+P` |
| Move to recycle bin | `Delete` |
| Settings | `F10` |
| About | `Ctrl+F1` |
| Quit | `Ctrl+Q` |

## Troubleshooting

**Windows SmartScreen blocks the setup**

- Click **More info**, then **Run anyway**. The warning appears because the setup is not code-signed.

**The portable copy does not start, or HEIC and AVIF files do not open**

- Unzip the whole archive again. The DLL files must stay in the same folder as `PicPic.exe`.

**Double-clicking a picture opens another app**

- PicPic never changes your default apps. Right-click a picture, choose **Open with > Choose another app**, pick PicPic and select **Always**.

**PicPic is not listed under Open with**

- Start the installed app once. The portable copy is not listed.

**No update notification appears**

- PicPic checks only when you ask until you choose a schedule under **Settings > Find updates**. You can also check from the **About** dialog. The portable copy never checks.

## Contributing

Open an [issue](https://github.com/MithunWijayasiri/PicPic/issues) to discuss a change first. Then branch off `main`, follow [Build from source](docs/BUILD-FROM-SOURCE.md) to set up, and open a pull request against `main`.

AI-assisted contributions are welcome if you understand and have tested the change.

Report security problems privately, as described in the [security policy](SECURITY.md).

## Privacy

PicPic has no telemetry and no account. It goes online only to update itself, and only the installed copy does:

- **Update check:** reads `latest.json` from this repository's [releases](https://github.com/MithunWijayasiri/PicPic/releases) on GitHub. It happens when you press the button in **About**, or at startup if you chose a daily, weekly or monthly check. No schedule is set by default.
- **Update download:** fetches the new setup only when you ask for it. It runs only if its signature is valid.

As with any download, GitHub sees your IP address. Your images and their data are not sent.

Links you click open in your browser. **Show on map** opens [openstreetmap.org](https://www.openstreetmap.org/) with the photo's GPS coordinates.

Everything else stays on your PC: settings in the registry under `HKEY_CURRENT_USER\SOFTWARE\Mithun Wijayasiri\PicPic`, downloaded updates in `%LOCALAPPDATA%\PicPic\updates`, a copy of the wallpaper you set in `%LOCALAPPDATA%\PicPic\wallpaper`, and temporary files made for printing in `%TEMP%`.

## Support

If PicPic is useful to you, you can support it on [Ko-fi](https://ko-fi.com/mithunwijayasiri).

## Credits

PicPic is based on [Image Viewer](https://github.com/dragonofmercy/image-viewer) by DragonOfMercy. It is built with:

- [Slint](https://slint.dev/): user interface, under the Slint Royalty-free license
- [image](https://github.com/image-rs/image): image decoding, encoding and processing
- [jxl-oxide](https://github.com/tirr-c/jxl-oxide): JPEG XL decoding
- [resvg](https://github.com/linebender/resvg): SVG rendering
- [libheif](https://github.com/strukturag/libheif) with [libde265](https://github.com/strukturag/libde265), [dav1d](https://code.videolan.org/videolan/dav1d) and [aom](https://aomedia.googlesource.com/aom/): HEIC, HEIF and AVIF
- [libjxl](https://github.com/libjxl/libjxl) with [Brotli](https://github.com/google/brotli): JPEG XL encoding
- [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons): icons
- [NSIS](https://nsis.sourceforge.io/): installer

Their licenses are listed in the app under **About > Third-party licenses**, and their texts are in [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).

## License

[BSD-3-Clause](LICENSE)
