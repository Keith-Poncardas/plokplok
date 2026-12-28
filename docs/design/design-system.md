---
artifact: design-system
status: approved
version: 2
updated_at: '2026-12-27T14:39:39Z'
upstream_hashes:
  project_context: 705b3c337820bd253650c309d12f93022b0499e3d272978c94fe56841cea9f7c
---

# UI/UX Design System — PlokPlok

## 1. Visual Direction & Preferred Design Skill
- **Aesthetic Direction:** **Horological Minimalism** — disciplined, tactile, high-contrast industrial craft inspired by mechanical split-flap clocks (anchored on the Fliqlo reference) and precision Swiss/Braun instrumentation. Surfaces are calm, uncluttered, monochrome-first (`obsidian`, `charcoal`, `studio white`), accented sparingly with warm horological amber (`#F59E0B`) for active focus, brand craft, and subtle indicators.
- **Preferred Design Skill:** Built-in `/agentic-design` (no external `workflow.design.preferred_skill` configured).
- **UI Frameworks & Rendering Targets:**
  - **Screensaver Engine:** Pure-Rust CPU-first 2D renderer (`tiny-skia` + `winit` + `softbuffer`) rendering crisp resolution-independent vector geometry and embedded condensed/geometric font glyphs.
  - **Compact Management GUI:** Pure-Rust native desktop UI (`iced`) using custom theme tokens matching this design system (Light & Dark parity), embedding live `tiny-skia` clock previews.
  - **Dedicated Download Website (`website/`):** Zero-framework semantic HTML5, modern CSS custom properties (mapped 1:1 from `docs/design/tokens.json`), and minimal vanilla JavaScript for OS detection, interactive skin preview, and GitHub Releases synchronization.

## 2. Custom References Index
- [fliqlo-reference.jpg](file:///c:/Users/keith/OneDrive/Documents/GitHub/plokplok/docs/design/references/fliqlo-reference.jpg) — Primary visual anchor for **Classic Dark** split-flap proportions: pure black backdrop (`#000000`), deep charcoal rounded-rectangle flip tiles, bold condensed light-gray numerals, crisp center horizontal hinge split, compact uppercase `AM`/`PM` badge in the top-left of the hour tile, and responsive landscape (side-by-side) vs. portrait (stacked) card geometry.

### Official Brand Mark & Icon System
- **Logo Concept:** Minimalist split-flap clock tile mark — a rounded matte charcoal squircle (`#141416`, subtle `#2A2A2E` rim highlight) bisected by a crisp dark horizontal hinge seam (`#050506`), featuring a bold condensed geometric flap motif in crisp off-white (`#E4E4E7`) accented by a restrained warm amber indicator dot (`#F59E0B`).
- **Optical Scaling Rules:**
  - `16×16` / `24×24` (taskbar, tray, favicon): Simplified high-contrast tile + thicker center hinge + high-visibility motif (no micro-bevels that blur).
  - `32×32` – `128×128` (desktop shortcuts, File Explorer, installer icon): Full tile silhouette with crisp hinge shadow and subtle bezel edge.
  - `256×256` – `1024×1024` (macOS dock, installer wizard banner, website hero): Full refined surface sheen, hairline hinge recess, and crisp geometric precision.
- **Required Platform Assets:**
  - **Windows:** Multi-size `plokplok.ico` (`16, 24, 32, 48, 64, 128, 256` px) embedded into the **NSIS `.exe` installer** (pre-install branding), desktop app `.exe`, `.scr` binary, and desktop shortcut, plus branded NSIS header (`150×57` BMP) and sidebar (`164×314` BMP) bitmaps.
  - **macOS:** `PlokPlok.icns` (`16`–`1024` px `@1x`/`@2x`) for `PlokPlok.app`, `PlokPlok.saver` thumbnail (`thumbnail.png` / `thumbnail@2x.png`), and `.dmg` volume icon.
  - **Linux:** `hicolor` PNG set (`16, 32, 48, 128, 256, 512` px) + master vector `plokplok.svg` referenced by `.desktop` and `.AppImage`.

## 3. Color Palette & Semantic Tokens

Machine-readable tokens live in [tokens.json](file:///c:/Users/keith/OneDrive/Documents/GitHub/plokplok/docs/design/tokens.json).

### 3.1 Application Shell & Website UI Tokens (Dark & Light Parity)

| Token | Dark Mode (Default) | Light Mode | Usage |
|---|---|---|---|
| `surface.canvas` | `#09090B` | `#FAFAFA` | Window / page background |
| `surface.card` | `#121215` | `#FFFFFF` | Cards, panels, settings groups |
| `surface.elevated` | `#1A1A1F` | `#F4F4F5` | Hover states, segmented tracks, inputs |
| `border.subtle` | `#242429` | `#E4E4E7` | Dividers, card hairlines |
| `border.strong` | `#36363D` | `#D4D4D8` | Input outlines, hovered borders |
| `text.primary` | `#F4F4F5` | `#18181B` | Headings, primary labels, active controls |
| `text.secondary` | `#A1A1AA` | `#52525B` | Supporting copy, control captions |
| `text.muted` | `#71717A` | `#71717A` | Disabled states, secondary metadata |
| `accent.primary` | `#F59E0B` | `#D97706` | Active skin selection ring, primary focus accent, brand dot |
| `accent.primary_fg` | `#09090B` | `#FFFFFF` | Text/icons on primary accent fill |
| `action.primary_bg` | `#F4F4F5` | `#18181B` | High-contrast primary CTA (`Save & Apply`, `Download`) |
| `action.primary_fg` | `#09090B` | `#FAFAFA` | Primary CTA label |
| `status.success` | `#22C55E` | `#16A34A` | Applied / active screensaver badge |
| `status.warning` | `#F59E0B` | `#D97706` | Unsaved changes indicator, unsigned installer note |
| `status.danger` | `#EF4444` | `#DC2626` | Error states, validation failures |

### 3.2 Six Built-In Clock Skin Palettes (`ClockSkin` Specifications)

| # | Skin ID | Display Name | Canvas BG | Tile / Dial Fill | Hinge / Border | Primary Digits / Hands | Secondary (AM/PM, Date, Accent) |
|---|---|---|---|---|---|---|---|
| 1 | `classic_dark` | **Classic Dark** | `#000000` | `#141416` (top `#18181B` → bottom `#121214`) | `#000000` hinge | `#D4D4D8` | `#B4B4BC` (`AM`/`PM` top-left) |
| 2 | `light_edition` | **Light Edition** | `#F4F4F5` | `#FFFFFF` | `#E4E4E7` hinge & border | `#18181B` | `#52525B` |
| 3 | `midnight_oled` | **Midnight OLED Minimal** | `#000000` | Transparent (pure black OLED) | None | `#E4E4E7` | `#71717A` (date / `AM`/`PM`) |
| 4 | `warm_paper` | **Warm Paper** | `#F6F1E7` | `#EFE8DA` | `#D4C8B4` hinge / `#DFD5C3` border | `#26211B` | `#6B5E4F` |
| 5 | `retro_amber` | **Retro Amber Digital** | `#0A0805` | `#14100A` (ghost `#2A1E0A`) | `#231B0E` bezel | `#FFB000` (subtle `#F59E0B` halo) | `#C27803` |
| 6 | `swiss_analog` | **Swiss Analog** | `#0E0E10` | `#161619` dial face | `#2C2C32` rim ticks | `#F4F4F5` hands & batons | `#E11D48` Swiss red second hand; `#A1A1AA` date window |

> **Brightness Dimming Invariant:** The user's `brightness` setting (`20%`–`100%`) scales luminance uniformly over rendered clock content toward pure black `#000000` (never altering hue or crushing contrast ratios unevenly), preserving true OLED blackness at all levels.

## 4. Typography & Scale

### 4.1 Clock Display Fonts (Bundled Pure-Rust Assets — Zero System-Font Drift)
- **Split-Flap & Condensed Numerals (`Classic Dark`, `Light Edition`, `Warm Paper`):** Open-licensed condensed geometric bold typeface bundled into the binary (e.g., **Oswald Bold / SemiBold** or **DIN-inspired condensed geometric SIL OFL font**, subsetted to digits `0–9`, `A`, `M`, `P`, `:`, date characters for minimal binary size). Strictly **tabular (`tnum`)** widths so digits never jitter horizontally during flips.
- **Minimal OLED Display (`Midnight OLED Minimal`):** Clean geometric sans (**Inter Medium/Light** or **Outfit** SIL OFL subset) with tabular numerals.
- **Retro Digital (`Retro Amber Digital`):** Custom vector-drawn crisp 7-segment / chamfered geometric numerals rendered directly in `tiny-skia` (zero font overhead, razor-sharp at 4K/5K).

### 4.2 Management GUI (`iced`) & Website Typography
- **UI Sans:** `Inter` (bundled/web) with native system fallback (`-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif`).
- **Monospace (Checksums / CLI / Release Tags on Website & Docs):** `JetBrains Mono` / `ui-monospace, SFMono-Regular, Menlo, Consolas, monospace`.

| Role | GUI (`iced`) Size / Weight | Website Size / Weight | Line Height |
|---|---|---|---|
| Website Hero Display | — | `clamp(2.5rem, 5vw, 4rem)` / `700` | `1.05` (tracking `-0.03em`) |
| Section Heading | `16px` / `600` | `clamp(1.5rem, 3vw, 2.25rem)` / `600` | `1.2` |
| Panel / Card Title | `14px` / `600` | `18px` / `600` | `1.3` |
| Body / Control Label | `13px` / `500` | `16px` / `400` | `1.5` |
| Caption / Helper | `11.5px` / `400` | `14px` / `400` | `1.45` |
| Tabular Value Readout | `12px` / `600` (`tabular-nums`) | `14px` / `500` (`tabular-nums`) | `1.2` |

## 5. Layout, Grid & Spacing

### 5.1 Spacing & Radius Scale
- **Base Grid:** `4px` unit (`4, 8, 12, 16, 20, 24, 32, 48, 64`).
- **Border Radii:**
  - Controls / Buttons / Inputs: `8px`
  - Skin Cards / Preview Frame: `12px`
  - Website Feature Panels: `16px`
  - Split-Flap Clock Tiles (Proportional): `~8%` of tile width (matching `fliqlo-reference.jpg` generous rounded corners).

### 5.2 Screensaver Proportional Layout (Resolution & Orientation Independent)
- **Landscape (`aspect >= 1.0`):** Centered horizontal pair of equal flip tiles (`HH` | `MM`), expanding smoothly to 3 tiles (`HH` | `MM` | `SS`) when `Show Seconds` is enabled. Tile gap = `~4.5%` of base tile width; base scale `100%` fills `~72%` of the limiting viewport dimension (`scale` slider scales `50%`–`125%` safely clamped within `6%` safe margins).
- **Portrait (`aspect < 1.0`, matching `fliqlo-reference.jpg`):** Automatically switches to vertically stacked tiles (`HH` over `MM`, optional `SS` below) so vertical/rotated monitors look intentionally composed.
- **Optional Date Display:** Centered subtle caption positioned cleanly below the clock cluster (`~24px` proportional gap) with muted contrast.
- **OLED Burn-In Pixel Shift:** When enabled, smoothly shifts the entire clock cluster by a slow deterministic micro-offset (`±12px` to `±24px` max, updating subtly once per minute) while staying strictly inside safe margins.

### 5.3 Compact Management GUI (`iced`) Layout
- **Window Dimensions:** Default `700 × 470 px` (min `620 × 440 px`, max `920 × 620 px`) — intentionally compact, immediately scannable with zero scrolling on primary controls.
- **Structure (3 Clean Zones):**
  1. **Compact Header (`44px`):** Official PlokPlok mark + title left; active screensaver status pill (e.g., `Active` / `Not Set`) + Light/Dark GUI theme toggle right.
  2. **Main 2-Column Workspace (`16px` padding, `16px` gap):**
     - **Left Stage (`58%`):**
       - 16:9 **Embedded Live Preview** card (real `tiny-skia` rendered clock ticking live) with an overlaid or bottom-anchored **`Fullscreen Preview`** button (`F11` / click).
       - **Clock Style Picker:** Compact `3 × 2` grid of the 6 skins, each showing a crisp mini visual swatch + plain skin name + amber active border ring.
     - **Right Controls Rail (`42%`):**
       - **Time & Display:** Segmented `12-Hour | 24-Hour` toggle; `Show Seconds` switch; `Show Date` switch.
       - **Appearance:** `Clock Size` slider (`50%–125%` with tabular `%` readout); `Brightness` slider (`20%–100%`); `Transition` segmented control (`Flip | Fade | Instant`).
       - **Displays & Screen Care:** `Monitors` segmented control (`All Displays | Primary Only`); `OLED Pixel Shift` switch.
  3. **Anchored Footer Bar (`52px`, top hairline border):**
     - Left: Subtle unsaved-changes status dot + `Reset` button (visible/enabled only when settings differ from saved `config.toml`).
     - Right: Secondary `Open OS Settings` shortcut (where applicable, e.g., Windows/macOS idle timeout) + Primary **`Save & Apply`** CTA (disabled when clean; saves `config.toml` and activates/registers PlokPlok as the OS screensaver).

### 5.4 Dedicated Download Website (`website/`) Layout & Breakpoints
- **Max Container Width:** `1120px` centered with `24px` horizontal padding.
- **Breakpoints:** Mobile `< 640px` (single column, stacked skin cards), Tablet `640px–1023px` (2-column grids), Desktop `≥ 1024px` (split hero + 3-column skin gallery + 3-column OS download matrix).

## 6. Component Patterns & States

### Core Reusable Primitives (Shared Concepts Across `iced` GUI & `website/`)
- **Skin Swatch Card:** Visual miniature preview + single-line label; states: `default` (subtle border), `hover` (elevated border), `selected` (`2px` `accent.primary` border + subtle glow tint), `focus-visible` (high-contrast keyboard ring).
- **Segmented Control:** Equal-width pill track (`surface.elevated`, `3px` inner padding) with crisp active thumb (`surface.card` + hairline border); `select-none`, zero height jump on toggle.
- **Labeled Slider Row:** Plain business label left, `tabular-nums` percentage readout right, tactile thumb with `hover`/`dragging` ring.
- **Toggle Switch:** Accessible pill switch with clear checked (`accent.primary` or high-contrast `text.primary`) vs. unchecked state.
- **Action Buttons:** Strictly uniform button heights (`36px` standard in GUI; `44px` standard on website); primary solid (`action.primary_bg`), secondary outline (`surface.card` + `border.strong`), ghost utility buttons.
- **Feedback & States:**
  - **Dirty State:** `Save & Apply` disabled until at least one setting differs from the saved config; `Reset` reverts cleanly to last saved config.
  - **Applied / Feedback Banner:** Inline semantic status toast/pill (`Applied to Windows Screen Saver`, `Saved — configure idle timeout in System Settings`, or actionable error message if OS registration fails).
  - **Website Release Fetch States:** Instant render with baked-in latest stable release fallback version, seamlessly upgraded by live GitHub Releases API check (zero layout shift, graceful offline fallback).

## 7. Accessibility & Responsiveness
- **Contrast Targets:** Minimum **WCAG 2.1 AA** (`≥ 4.5:1`) for all GUI and website body text, and **AAA** (`≥ 7:1`) for primary clock digits across all 6 skins at `100%` brightness.
- **Keyboard Navigation:**
  - Full `Tab` / `Shift+Tab` traversal and arrow-key navigation across skin cards and segmented controls in both the `iced` GUI and website.
  - Visible `2px` focus rings (`accent.primary` with `2px` offset) on every interactive element.
  - Global shortcuts in management GUI: `Ctrl/Cmd + S` to Save & Apply, `Space` or `P` for Fullscreen Preview, `Esc` to exit Fullscreen Preview.
- **Plain Business Copy:** Zero technical jargon in user-facing UI (never expose internal terms like `tiny-skia`, `TOML`, `winit`, `HWND`, `objc2`, or `softbuffer` in labels, tooltips, or errors).
- **Website Semantics:** Proper landmark regions (`<header>`, `<main>`, `<section>`, `<footer>`), descriptive `alt` text for screenshots/mockups, `prefers-color-scheme` sync, and `prefers-reduced-motion` support.

## 8. Motion & Micro-Interactions
- **2.5D Split-Flap Animation (Default for Flip Skins):**
  - Duration: `280ms` total (`140ms` top-half fold-down ease-in `cubic-bezier(0.55, 0.055, 0.675, 0.19)` → `140ms` bottom-half unfold ease-out `cubic-bezier(0.215, 0.61, 0.355, 1)`), with subtle dynamic hinge shadow darkening as the flap crosses 90°.
  - **CPU Efficiency Rule:** The screensaver render loop sleeps completely between ticks (0% rendering CPU while static) and wakes strictly for the `~280ms` animation window at `60fps` before returning to idle sleep.
- **Crossfade Mode:** `180ms` linear opacity blend for ultra-calm transitions.
- **Instant Mode:** `0ms` immediate frame swap (also automatically respected if the user enables OS reduced-motion preferences or selects `Instant`).
- **GUI & Website Micro-Interactions:** Subtle `120ms–160ms` hover/focus transitions; website honors `@media (prefers-reduced-motion: reduce)`.

## 9. Explicit Anti-Patterns
1. **No WebView or Heavy Web Runtimes in the Desktop App:** Never introduce Electron, Tauri/WebView2, Chromium, or browser-based rendering into the desktop binary.
2. **No Bloated Multi-Tab Dashboards:** Never turn the compact management window into a sprawling sidebar-and-tabs enterprise console; keep everything scannable inside the compact single-screen layout.
3. **No Continuous 60fps Busy-Loop When Idle:** Never redraw static clock frames at 60Hz when no digit/second/animation is changing; idle CPU usage while screensaving must stay near zero.
4. **No Generic Pre-Install Icons:** Never ship an installer executable (`.exe` / `.dmg` / `.AppImage`) displaying a default OS/NSIS/generic package icon before installation finishes.
5. **No Technical Jargon in User-Facing Copy:** Never leak internal crate names, file extensions (`config.toml`), or OS APIs (`HWND`, `ScreenSaverView`, `SPI_SETSCREENSAVEACTIVE`) into GUI labels or non-technical website instructions.
6. **No Cluttered Screensaver Overlays:** Never place persistent watermarks, corner logos, FPS counters, or "Press ESC to exit" nag banners over the running clock screensaver.
