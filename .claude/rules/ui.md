---
paths:
  - "app/ui/**/*.slint"
  - "viewer-core/strings/**"
---

# UI

- Colors, radii and shadows come from the `Theme` global (`app/ui/theme.slint`), with a dark and a light value each. No literal colors in components.
- `Theme.material` / `Theme.acrylic` = Mica or acrylic shows behind the window: check a surface change with the backdrop on and off.
- Icons: `Icon { glyph }` takes a code point of `app/assets/FluentSystemIcons-Regular.ttf` (Fluent UI System Icons, MIT, upstream commit `acc9fda`), looked up by name in that repo's `fonts/FluentSystemIcons-Regular.json`. A filled symbol → SVG `path-data`.
- That font holds only the icons used in `app/ui/`, any other code point is missing. New icon → rebuild it from the full font of that commit (needs `pip install fonttools`):

  ```bash
  git grep --untracked -hoiP '\\u\{\K(E|F|10)[0-9A-F]{3,4}(?=\})' -- app/ui | sort -u > icons.txt
  pyftsubset <full font> --unicodes-file=icons.txt --output-file=app/assets/FluentSystemIcons-Regular.ttf
  rm icons.txt
  ```

- Reuse `app/ui/widgets/` before adding a component. `std-widgets` only for what is missing there; its look does not follow `Theme`.
- Rust talks to the UI through globals (`Commands`, `AppState` in `app/ui/app-state.slint`, `SettingsState`, `AboutState`). New action → callback on `Commands`, enabled state decided in `app/src/ui_state.rs`.
- Title bar (`app/ui/titlebar.slint`): everything drags the window except the elements listed in `TitleBar.button-rects`. New bar button → add it there, to the e2e hit test, and check it at the minimum width.
- Yellow (`Theme.switched-on`) is only for something that is switched on: `AppBarButton { checkable; checked }`. An open panel is `active`, which stays neutral.
- Nothing may change the window's size limits while it runs (a layout around something that shows, hides or resizes does): on Windows winit then grows the frameless window by a caption's height.
- Shortcuts live in the one `key-pressed` handler of `main.slint`. Show the shortcut in the tooltip or menu entry too.

## Text

- User-visible text → `Tr.t("KEY")`, key added to all 8 `viewer-core/strings/*/Resources.resw`: a test fails when key sets differ. Missing key shows as `[KEY]`.
- Exception: third-party library names and descriptions in About stay in English.
