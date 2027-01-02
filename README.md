<p align="center">
  <img src=".github/icon.png" width="64" height="64" alt="PicPic icon">
</p>

<h1 align="center">PicPic</h1>

<p align="center">
  Image viewer for Windows
</p>

<p align="center"><img src=".github/preview.webp" alt="PicPic dark theme showing a coastal sunset photo with the file info pane open" width="880" /></p>

PicPic is an image viewer for Windows that opens a picture and lets you move through its folder. It can also crop, rotate, flip, convert and print.

## Features

- **Formats.** JPEG, PNG, GIF, BMP, TIFF, TGA, ICO, WebP, SVG, JPEG XL, AVIF and HEIC, including animations and Display P3 and Adobe RGB color profiles.
- **Browsing.** Zoom, pan, fullscreen, and folder navigation.
- **Editing.** Crop, rotate, flip, and save as JPEG, PNG, WebP, BMP, GIF, TIFF or TGA. Keeps EXIF data and the color profile when saving as JPEG, PNG or WebP.
- **Tools.** Print, copy and paste, send to the recycle bin, view file and camera info with a map link, reload after edits in another app, and set the wallpaper.
- **Windows.** Light and dark themes, **Always on top**, single-window or new-window mode, and **Open with** without changing your defaults.
- **Languages.** English, French, German, Spanish, Italian, Brazilian Portuguese, Russian and Simplified Chinese.

## Install

You need Windows 10 version 1809 or later, 64-bit x64.

1. Download `PicPic-<version>-setup.exe` from the [releases page](https://github.com/MithunWijayasiri/PicPic/releases).
2. Run it. If Windows SmartScreen warns you, click **More info**, then **Run anyway**.

The setup installs PicPic for your user in `%LOCALAPPDATA%\Programs\PicPic` and adds a Start menu shortcut. To remove it, open **Settings > Apps > Installed apps** and uninstall PicPic. Uninstalling keeps your settings. It also keeps the wallpaper you set unless you tick **Saved wallpaper** in the uninstaller.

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

While PicPic runs, the next picture you open from Explorer replaces the one in its window, and starting PicPic again brings that window to the front. A picture opens in a new window instead if the first window has unsaved edits, is cropping or saving, or has a dialog open. To always get a new window, set **Settings > Open pictures in** to **A new window**.

<details>
<summary>Keyboard shortcuts</summary>

| Action | Shortcut | Action | Shortcut |
| --- | --- | --- | --- |
| Open | <kbd>Ctrl</kbd>+<kbd>O</kbd> | Save / Save as | <kbd>Ctrl</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> |
| Previous / next | <kbd>←</kbd> <kbd>↓</kbd> / <kbd>→</kbd> <kbd>↑</kbd> | Copy / paste | <kbd>Ctrl</kbd>+<kbd>C</kbd> / <kbd>Ctrl</kbd>+<kbd>V</kbd> |
| First / last | <kbd>Home</kbd> / <kbd>End</kbd> | Edit externally | <kbd>Ctrl</kbd>+<kbd>E</kbd> |
| Zoom in / out | <kbd>+</kbd> / <kbd>-</kbd> | File info | <kbd>Ctrl</kbd>+<kbd>I</kbd> |
| Fit / actual size | <kbd>Ctrl</kbd>+<kbd>0</kbd> / <kbd>Ctrl</kbd>+<kbd>1</kbd> | Print | <kbd>Ctrl</kbd>+<kbd>P</kbd> |
| Fullscreen | <kbd>F11</kbd> | Delete | <kbd>Delete</kbd> |
| Always on top | <kbd>Ctrl</kbd>+<kbd>T</kbd> | Settings | <kbd>F10</kbd> |
| Crop | <kbd>Alt</kbd>+<kbd>C</kbd> | About | <kbd>Ctrl</kbd>+<kbd>F1</kbd> |
| Rotate left / right | <kbd>Alt</kbd>+<kbd>←</kbd> / <kbd>Alt</kbd>+<kbd>→</kbd> | Quit | <kbd>Ctrl</kbd>+<kbd>Q</kbd> |
| Flip horizontally / vertically | <kbd>Alt</kbd>+<kbd>H</kbd> / <kbd>Alt</kbd>+<kbd>V</kbd> | | |

</details>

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

- **Update check.** Reads `latest.json` from this repository's [releases](https://github.com/MithunWijayasiri/PicPic/releases) on GitHub. It runs when you press the button in **About**, or at startup if you chose a daily, weekly or monthly check. No schedule is set by default.
- **Update download.** Fetches the new setup only when you ask for it, and runs it only if the signature is valid.

As with any download, GitHub sees your IP address. PicPic does not send your images or their data.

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
- [libheif](https://github.com/strukturag/libheif) with [libde265](https://github.com/strukturag/libde265) and [dav1d](https://code.videolan.org/videolan/dav1d): HEIC, HEIF and AVIF
- [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons): icons
- [NSIS](https://nsis.sourceforge.io/): installer

**About > Third-party licenses** lists their licenses, and [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) has their texts.

## License

[BSD-3-Clause](LICENSE)
