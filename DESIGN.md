---
name: PicPic Site
description: "Dark obsidian gradient landing page for PicPic (Windows image viewer): fixed ambient radial washes, frosted dark surfaces, warm amber CTAs, static visual vignettes, and zero interactive demos."
colors:
  bg: "#080c13"
  surface: "rgba(16, 23, 35, 0.72)"
  surface-solid: "#101723"
  surface-mat: "#0b111b"
  surface-hover: "rgba(255, 255, 255, 0.05)"
  studio: "rgba(7, 10, 16, 0.82)"
  studio-surface: "rgba(17, 25, 38, 0.85)"
  rule: "rgba(255, 255, 255, 0.09)"
  rule-strong: "rgba(255, 255, 255, 0.18)"
  ink: "#f5f7fa"
  ink-body: "#c3cbd6"
  ink-muted: "#8f9bad"
  studio-muted: "#93a0b3"
  amber: "#f59e0b"
  amber-hover: "#fbbf24"
  amber-ink: "#090d14"
  coral: "#ff3d6e"
  cyan: "#22d3ff"
  gold: "#ffe14d"
typography:
  sans: '"Plus Jakarta Sans", system-ui, -apple-system, "Segoe UI", Roboto, sans-serif'
  mono: '"JetBrains Mono", ui-monospace, "Cascadia Code", Consolas, monospace'
  hosting: "Self-hosted in site/assets/fonts/ (PlusJakartaSans-latin.woff2 variable 200-800, JetBrainsMono-*.ttf 400/500/700)"
  h1:
    fontSize: "clamp(2.75rem, 6.8vw, 5.15rem)"
    fontWeight: 800
    lineHeight: 0.98
    letterSpacing: "-0.045em"
  h2:
    fontSize: "clamp(1.85rem, 3.8vw, 2.75rem)"
    fontWeight: 800
    lineHeight: 1.08
    letterSpacing: "-0.03em"
  h3:
    fontSize: "19px"
    fontWeight: 800
    letterSpacing: "-0.02em"
  body:
    fontSize: "16px"
    fontWeight: 400
    lineHeight: 1.65
  label:
    fontSize: "12px"
    fontWeight: 700
    letterSpacing: "0.08em"
rounded:
  xs: "6px"
  sm: "8px"
  md: "10px"
  lg: "12px"
  xl: "16px"
  pill: "999px"
spacing:
  wrap: "1120px"
  navHeight: "64px"
  gutter: "clamp(20px, 4vw, 36px)"
  sectionY: "clamp(56px, 7vw, 96px)"
components:
  button-primary:
    background: "{colors.amber}"
    hover: "{colors.amber-hover}"
    color: "{colors.amber-ink}"
    radius: "{rounded.pill}"
    minHeight: "48px"
    padding: "0 22px"
  button-secondary:
    background: "rgba(255, 255, 255, 0.04)"
    border: "{colors.rule-strong}"
    color: "{colors.ink}"
    radius: "{rounded.pill}"
    minHeight: "48px"
    padding: "0 22px"
  card:
    background: "{colors.surface}"
    border: "{colors.rule}"
    radius: "{rounded.xl}"
    backdropFilter: "blur(12px)"
  chip-format:
    background: "{colors.surface}"
    border: "{colors.rule}"
    radius: "{rounded.sm}"
    padding: "7px 13px"
---

# Design System: PicPic Site

Static GitHub Pages site (`site/index.html`, `site/styles.css`, `site/app.js`). Dark obsidian editorial layout with fixed ambient gradients, frosted translucent panels, amber primary actions, and static CSS visual vignettes. No interactive app demos or viewer mockups.

## Palette & Surfaces

| Token | Value | Use |
| :--- | :--- | :--- |
| `--bg` | `#080c13` | Base page ground, `<meta name="theme-color">` |
| `--surface` | `rgba(16, 23, 35, 0.72)` | Translucent cards, format chips (`backdrop-filter: blur(12px)`) |
| `--surface-solid` | `#101723` | Inner vignette layers, spec sheet, output pills |
| `--surface-mat` | `#0b111b` | Recessed card stages (`.v-stage-*`) |
| `--studio` | `rgba(7, 10, 16, 0.82)` | Elevated code/directory panels (`.dir-sheet`) |
| `--studio-surface` | `rgba(17, 25, 38, 0.85)` | Package rows (`.pkg-row`), directory header |
| `--rule` / `--rule-strong` | `rgba(255, 255, 255, 0.09)` / `0.18` | Section dividers, card/button hairlines |
| `--ink` / `--ink-body` / `--ink-muted` | `#f5f7fa` / `#c3cbd6` / `#8f9bad` | Headings, body copy, metadata/labels |
| `--amber` / `--amber-hover` / `--amber-ink` | `#f59e0b` / `#fbbf24` / `#090d14` | Primary CTAs, focus rings, active chips, beta badge |
| `--coral` / `--cyan` / `--gold` | `#ff3d6e` / `#22d3ff` / `#ffe14d` | Tiny hero kicker dots from `site/assets/picpic-mark.svg` |

Ambient background renders via fixed `body::before` (`z-index: -1`, `pointer-events: none`) to avoid scroll jank:

- Upper-left warm amber wash: `radial-gradient(54% 42% at 28% 6%, rgba(245, 158, 11, 0.12), transparent 68%)`
- Mid-right cyan-blue wash: `radial-gradient(50% 48% at 88% 36%, rgba(26, 118, 178, 0.26), transparent 72%)`
- Lower-left deep navy wash: `radial-gradient(46% 42% at 12% 76%, rgba(38, 78, 145, 0.19), transparent 70%)`
- Lower-right subtle coral depth: `radial-gradient(40% 34% at 76% 88%, rgba(255, 61, 110, 0.06), transparent 70%)`
- Base vertical gradient: `linear-gradient(180deg, #0b111c 0%, #080c13 55%, #06090f 100%)`

## Typography

Self-hosted in `site/assets/fonts/` (`font-display: swap`; zero external CDN requests):

- Display & UI: `Plus Jakarta Sans` (`PlusJakartaSans-latin.woff2`, variable `200`–`800`; site uses `400`, `700`, `800`)
- Code, extensions, indices, badges: `JetBrains Mono` (`JetBrainsMono-*.ttf`, `400`, `500`, `700`)

| Role | Font | Size | Weight | Tracking / Line |
| :--- | :--- | :--- | :--- | :--- |
| Hero `h1` | Plus Jakarta Sans | `clamp(2.75rem, 6.8vw, 5.15rem)` | 800 | `-0.045em` / `0.98` |
| Release `h2` | Plus Jakarta Sans | `clamp(2.25rem, 5vw, 3.75rem)` | 800 | `-0.04em` / `1.02` |
| Chapter `h2` | Plus Jakarta Sans | `clamp(1.85rem, 3.8vw, 2.75rem)` | 800 | `-0.03em` / `1.08` |
| Specimen stat (`19`) | Plus Jakarta Sans | `clamp(4.25rem, 9vw, 6.5rem)` | 800 | `-0.055em` / `0.9` |
| Card `h3` | Plus Jakarta Sans | `19px` | 800 | `-0.02em` |
| Body | Plus Jakarta Sans | `16px` (`15px` card body) | 400 | `1.65` (`1.6` card) |
| Kickers & chapter index | JetBrains Mono | `12px` uppercase | 500–700 | `0.06em`–`0.08em` |

## Layout & Sections

Container `.wrap`: `max-width: 1120px`, `padding-inline: clamp(20px, 4vw, 36px)`. Chapters separate by `1px solid var(--rule)` and pair a `240px` mono index (`01 / ...`) with title + lead.

1. **Masthead (`.masthead`):** Sticky `64px` frosted bar (`rgba(8, 12, 19, 0.78)`, `blur(16px)`). Brand mark (`picpic-mark.svg`) + amber `BETA` pill + nav links (`Capabilities`, `Formats`, `Plugins`, `Download`, `GitHub ↗`). Mobile drawer (`#mobileMenu`) controlled by `site/app.js` only.
2. **Hero (`.hero`):** Asymmetric 2-column grid (`1.25fr 0.85fr`, bottom-aligned). Left: 3 brand dots + platform kicker + `h1`. Right: concise lead (`max-width: 44ch`) + amber primary CTA (`#release`) + translucent outline CTA (GitHub). No viewer mockup.
3. **01 / Capabilities (`.vignette-grid`):** 12-column bento (`7 + 5` top row, `4 + 4 + 4` bottom row) with static `aria-hidden` visual stages:
   - Basic editing (`span 7`): crop brackets over `assets/demo-prism-study.jpg` + mono readout.
   - Slideshow & transparency (`span 5`): dark conic-gradient checkerboard (`#111825` / `#1b2537`, `24px`) behind `assets/picpic-mark.svg`.
   - Window modes (`span 4`): staggered 3-layer stack; front `Picture-in-picture` card carries amber tint/border.
   - Image details (`span 4`): monospace `<dl>` key-value spec sheet.
   - Print, PDF & desktop (`span 4`): pill cluster with amber-tinted `Dark mode` chip.
4. **02 / Formats (`.specimen-grid`):** `240px` oversized `19` stat beside 3 hairline-divided rows (`Everyday` 11, `Web & vector` 2, `Pro & RAW` 6). Hover shifts format chips to amber tint (`rgba(245, 158, 11, 0.14)`).
5. **03 / Extensibility (`.plugin-spread`):** `0.95fr 1.05fr` split. Left: hairline catalog links (`A` `qpv-plugins`, `B` plugin guide). Right: frosted `.dir-sheet` showing `%LOCALAPPDATA%\PicPic\plugins`, `API v4` badge, example DLL rows, and note.
6. **04 / Beta release (`.release-band`):** Deep dark closing band (`rgba(6, 9, 15, 0.72)` + right-side amber glow), anchors `#release` and `#beta`. Left: heading, zip guidance, CTAs. Right: `Self-contained zip` (`win-x64`) and `Framework-dependent zip` (`.NET 8`) `.pkg-row` cards + unsigned beta issue note.
7. **Footer (`.site-footer`):** Compact single-row bar (`rgba(6, 9, 15, 0.85)`). Preserves copyright, Quick Picture Viewer / Module Art attribution, and `GitHub`, `Issues`, `GPL-3.0` links.

## Accessibility & Responsive Rules

- **Focus:** Global `:focus-visible` uses `2px solid #fbbf24` (`outline-offset: 3px`, `border-radius: 4px`). Includes `.skip-link` to `#main`.
- **Contrast:** Body `#c3cbd6` (~11:1), muted `#8f9bad` (~6.3:1), and dark `#090d14` on `#f59e0b` (>10:1) all clear WCAG AA.
- **Touch targets:** All nav links, buttons, menu toggle, and footer links enforce `min-height: 44px` (`48px` on `.btn`).
- **Motion & JS fallback:** `prefers-reduced-motion: reduce` disables smooth scroll and transitions. `<noscript>` hides `.menu-btn` and reveals wrapped `.masthead-nav`.
- **Breakpoints:**
  - `<= 960px`: Collapse asymmetric/split grids to 1 column; vignette cards become `6 + 6`, `6 + 6`, and full-width `12` for the 5th card.
  - `<= 720px`: Hide desktop nav, show `.menu-btn`, stack all vignette cards to `span 12`.
  - `<= 580px`: Stack `.dir-list li` rows vertically left-aligned.
