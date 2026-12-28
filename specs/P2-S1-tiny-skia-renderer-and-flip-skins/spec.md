---
artifact: spec
status: approved
version: 2
updated_at: '2026-12-27T15:53:16Z'
upstream_hashes:
  project_context: 705b3c337820bd253650c309d12f93022b0499e3d272978c94fe56841cea9f7c
  design: 34f4b2cfdb63e3fa9758247347aa5909a238792d65da98c13c007830defadd1b
---

# Specification: P2-S1 — `tiny-skia` Core Renderer, Bundled Fonts & Split-Flap Skins

## 1. Traceability
- **Roadmap Phase:** `PHASE-2` — CPU-First 2D Clock Rendering Engine & Six Curated Skins
- **Specification ID:** `P2-S1`
- **Depends On:** `P1-S3` (`IMPLEMENTED`)
- **Project Context References:**
  - Section 4.1 (Clock Screensaver & Variants — Fliqlo Visual Baseline, Classic Dark, Light Edition, Warm Paper, Customization Controls)
  - Section 4.2 (Screensaver Runtime Rules — 2.5D Split-Flap, Crossfade & Instant Transitions)
  - Section 5 (Technology Stack & Architectural Constraints — Pure-Rust CPU-First `tiny-skia` Core, Zero GPU Requirement, "Less Is More")
- **Design System References:**
  - `docs/design/references/fliqlo-reference.jpg` (Visual Anchor for Classic Dark Proportions, Unpadded 12h Hour, Top-Left `AM`/`PM`, Landscape vs. Portrait Orientation)
  - `docs/design/design-system.md` Section 3.2 (Skin Palettes & Brightness Dimming Invariant)
  - `docs/design/design-system.md` Section 4.1 (Bundled SIL OFL Fonts & Strict Tabular Numeral Widths)
  - `docs/design/design-system.md` Section 5.1 & 5.2 (Tile Radius `~8%`, Landscape/Portrait Proportional Layout, Safe Margins, Date Caption & OLED Pixel Shift)
  - `docs/design/design-system.md` Section 8 (280ms 2.5D Split-Flap Fold/Unfold Animation, 180ms Crossfade, 0ms Instant)
  - `docs/design/tokens.json` (Canonical Palette Hexes, `tileRatio: 0.08`, Motion Timings)
- **ADR References:**
  - `ADR-001` (Pure-Rust Dual-Surface Architecture — Shared `tiny-skia` Core)
  - `ADR-004` (v1 Skin Roster & Dual Preview)
  - `ADR-006` (Horological Minimalism Design System & Bundled SIL OFL Fonts)

## 2. Objective & Scope
Build the CPU-first, GPU-free 2D clock rendering engine in `crates/plokplok-render` using `tiny-skia` and pure-Rust bundled open-licensed fonts (`ttf-parser` outline vectorization), complete with responsive landscape/portrait layout geometry, uniform brightness luminance dimming, OLED pixel-shift translation, `280ms` 2.5D split-flap / `180ms` crossfade / `0ms` instant animation rendering, and the three curated split-flap skins: **Classic Dark** (anchored on `fliqlo-reference.jpg`), **Light Edition**, and **Warm Paper**.

### In Scope
- **CPU-First Framebuffer Pipeline (`RenderSurface` & `ClockRenderer`):**
  - Reusable `tiny_skia::Pixmap` wrapper supporting zero-reallocation same-size frame redraws and clean resize.
  - Pixel export helpers for every downstream consumer without extra GPU dependencies:
    - Packed `0x00RRGGBB` (`u32`) slice writer for `softbuffer` (`P3-S1`).
    - Unpremultiplied straight `RGBA8` (`u8`) buffer writer for `iced` live preview images (`P4-S1`).
    - Unpremultiplied `BGRA8` (`u8`) buffer writer for native Win32/macOS surfaces (`P3-S2`, `P3-S3`).
    - PNG byte export helper for visual inspection, tests, and mockup generation (`P5-S2`).
- **Bundled SIL OFL Fonts & Pure-Rust Vector Typography (`fonts`):**
  - Embed open-licensed (SIL OFL 1.1) fonts directly via `include_bytes!` under `assets/fonts/` with accompanying `OFL.txt` license attribution:
    - Condensed bold geometric display face (**Oswald Bold**) for split-flap clock numerals.
    - Clean geometric sans face (**Inter SemiBold**) for `AM`/`PM` badges and optional date captions (and reusable by `P2-S2` skins).
  - Pure-Rust glyph outline extraction via `ttf-parser` directly into `tiny_skia::Path` (100% safe Rust, zero `unsafe`, resolution-independent vector rendering at any scale or vertical flap foreshortening).
  - Strict programmatic tabular numeral layout (`0`–`9` centered inside a uniform digit cell width) so digits never shift horizontally during transitions.
- **Responsive Layout Geometry (`layout`):**
  - Automatic orientation switching: **Landscape** (`width >= height`) renders equal split-flap tiles side-by-side (`HH | MM`, expanding to `HH | MM | SS` when `show_seconds` is enabled); **Portrait** (`width < height`) renders tiles stacked vertically (`HH` over `MM`, optional `SS` below), matching `fliqlo-reference.jpg`.
  - Proportional sizing: base `100%` scale fills `~72%` of the limiting viewport dimension; tile corner radius `8%` of tile width (`tokens.json` `radii.tileRatio = 0.08`); inter-tile gap `~4.5%` of tile width; `scale` (`50%`–`125%`) safely clamped within `6%` viewport safe margins so tiles and optional date captions never clip at any aspect ratio or preview size (`400×225`, `1920×1080`, `1080×1920`).
  - Centered optional date caption below the clock cluster (`~24px` proportional gap at `1080p`) and compact top-left `AM`/`PM` badge inside the hour card.
  - OLED burn-in `PixelOffset` translation applied to the entire clock cluster and clamped so shifted content never exits the viewport bounds.
- **Uniform Brightness Dimming (`color`):**
  - Delegates color luminance scaling to `plokplok_core::RgbColor::dimmed(config.brightness_factor())`, scaling luminance uniformly toward `#000000` without hue drift while guaranteeing pure-black canvas pixels remain strictly `#000000` across `20%`–`100%` brightness.
- **Animation Engine & Built-In Split-Flap Skins (`skins`):**
  - `RenderableClockSkin: ClockSkin` trait extending `plokplok_core::ClockSkin`.
  - Per-tile selective animation driven by `plokplok_core::ClockTransition`: only tiles whose visible value changed animate (hour tile on `hours || meridiem`, minute tile on `minutes`, second tile on `seconds`).
  - `280ms` 2.5D split-flap folding (`FlipTopFolding` `0..140ms` foreshortening old top flap into center hinge with dynamic hinge darkening → `FlipBottomUnfolding` `140..280ms` unfolding new bottom flap from center hinge to rest), `180ms` smooth `Crossfade`, and `0ms` `Instant` swap.
  - Concrete built-in implementations for **`ClassicDarkSkin`**, **`LightEditionSkin`**, and **`WarmPaperSkin`** using exact palette tokens from `plokplok_core::SkinId::palette()`.
- **Local Visual Preview Example & Automated Tests:**
  - Executable example (`cargo run -p plokplok-render --example render_preview`) generating preview PNGs under `target/previews/` for immediate visual inspection of all 3 skins across landscape, portrait, compact preview, and mid-flip animation frames.
  - Comprehensive unit and integration tests covering layout bounds/non-clipping, pixel buffer conversions (`XRGB`, `RGBA`, `BGRA`), 2.5D split-flap interpolation across `0..280ms`, crossfade/instant modes, uniform brightness dimming luminance invariants, and OLED pixel-shift rendering.

### Out of Scope
- Remaining 3 curated skins (**Midnight OLED Minimal**, **Retro Amber Digital**, **Swiss Analog**) and the unified 6-skin `SkinRegistry` + GUI thumbnail swatch helper — covered in `P2-S2`.
- `winit` + `softbuffer` window hosting, multi-monitor management, smart sleep event loop, and input dismissal — covered in `P3-S1`.
- Native OS screensaver packaging (`.scr`, `.saver`, Linux idle daemons) — covered in `P3-S2` and `P3-S3`.
- `iced` management GUI integration — covered in `P4-S1` and `P4-S2`.
- Committed `docs/media/` marketing mockups and `README.md` — covered in `P5-S2`.

## 3. Functional Requirements

### 3.1 CPU-First Framebuffer Pipeline (`RenderSurface` & `ClockRenderer`)
1. `RenderSurface::new(width: u32, height: u32) -> Result<Self, RenderError>` validates that `width > 0` and `height > 0` (rejecting zero dimensions or overflow sizes with `RenderError::InvalidDimensions`) and allocates a `tiny_skia::Pixmap`.
2. `RenderSurface::resize(&mut self, width: u32, height: u32) -> Result<(), RenderError>` is a zero-allocation no-op when `(width, height)` matches the current surface dimensions, and reallocates cleanly when dimensions change.
3. Buffer conversion helpers MUST operate strictly on CPU memory with zero `unsafe` code:
   - `copy_xrgb_u32(&self, dst: &mut [u32])`: writes `width * height` pixels in `0x00RRGGBB` format (unpremultiplying alpha cleanly where `a < 255`, or direct `(r << 16) | (g << 8) | b` fast-path for opaque `a == 255` pixels).
   - `copy_rgba8(&self, dst: &mut [u8])`: writes `width * height * 4` unpremultiplied `[R, G, B, A]` bytes.
   - `copy_bgra8(&self, dst: &mut [u8])`: writes `width * height * 4` unpremultiplied `[B, G, R, A]` bytes.
   - `encode_png(&self) -> Result<Vec<u8>, RenderError>`: encodes the current frame as PNG bytes via `tiny_skia::Pixmap::encode_png`.
4. `RenderFrame` bundles deterministic render inputs:
   - `previous: ClockSnapshot`, `current: ClockSnapshot`, `transition: ClockTransition`, `config: AppConfig`.
   - `RenderFrame::static_frame(snapshot, config)` constructs an idle frame (`previous == current`, `TransitionPhase::Idle`).
   - `RenderFrame::animated(previous, current, config, elapsed_ms)` evaluates `ClockTransition::evaluate` using `config.skin_id.effective_transition(config.transition_mode)`.
5. `ClockRenderer::render(surface: &mut RenderSurface, frame: &RenderFrame) -> Result<(), RenderError>` dispatches to the built-in skin renderer for `frame.config.skin_id`. For skins scheduled in `P2-S2` (`MidnightOled`, `RetroAmber`, `SwissAnalog`), `P2-S1` returns `Err(RenderError::UnsupportedSkin(id))` cleanly without panicking.

### 3.2 Bundled SIL OFL Fonts & Pure-Rust Vector Glyph Rendering
1. Two open-licensed (SIL OFL 1.1) font binaries are checked into `assets/fonts/` alongside `assets/fonts/OFL.txt` and embedded into `plokplok-render` via `include_bytes!`:
   - `assets/fonts/Oswald-Bold.ttf` (condensed geometric bold numerals for split-flap cards).
   - `assets/fonts/Inter-SemiBold.ttf` (clean geometric sans for `AM`/`PM` badge and optional date captions).
2. Glyph outlines are parsed in 100% safe Rust using `ttf-parser` and converted directly to `tiny_skia::Path` (supporting `move_to`, `line_to`, `quad_to`, `curve_to`, `close`, flipping font Y-up coordinates into screen Y-down coordinates).
3. **Strict Tabular Numeral Alignment:**
   - For the display numeral font, the engine computes a uniform tabular advance cell width equal to the maximum horizontal advance across digits `'0'..='9'` plus subtle kerning/tracking balance (`~4%` of digit cell width).
   - Each digit glyph is horizontally centered within its fixed tabular cell, and vertically centered using the shared optical cap-height bounding box of `'0'..='9'` (not raw font ascender/descender metrics), ensuring:
     - Single-digit hours (`"1"`–`"9"` in `12h` mode) sit optically centered inside the hour card just like `"9"` in `fliqlo-reference.jpg`.
     - Two-digit values (`"00"`–`"59"`, `"10"`–`"23"`) sit balanced and symmetrical across the horizontal center hinge, with zero horizontal shift when digits flip (e.g., `"09"` → `"10"` or `"19"` → `"20"`).
4. Missing glyphs degrade gracefully (skipping the missing glyph without panicking).

### 3.3 Responsive Landscape & Portrait Layout Engine
1. **Orientation Rule (`Design System Section 5.2`):**
   - `Orientation::Landscape` when `viewport_width >= viewport_height`.
   - `Orientation::Portrait` when `viewport_width < viewport_height`.
2. **Safe Margin & Scale Clamping:**
   - Safe margin = `6%` of viewport width horizontally and `6%` of viewport height vertically (`safe_bounds` spans `[0.06*W .. 0.94*W] × [0.06*H .. 0.94*H]`).
   - Tile aspect ratio: square-proportioned flip cards (`tile_width / tile_height = 0.96`, faithfully matching `fliqlo-reference.jpg` across both desktop landscape and mobile portrait displays).
   - Inter-tile gap = `4.5%` of `tile_width` (`0.045 * tile_width`).
   - Tile corner radius = `8%` of `tile_width` (`0.08 * tile_width`, matching `docs/design/tokens.json` `radii.tileRatio`).
   - Base (`scale = 100%`) sizing:
     - Computes the maximum cluster size fitting `72%` of the limiting viewport dimension (`0.72 * W` and `0.72 * H`) while reserving vertical space for the optional date caption when `show_date` is `true`.
     - Multiplies tile dimensions by `config.scale_factor()` (`0.50..=1.25`).
     - Clamps the final scaled cluster (all tiles + optional date caption height & gap) proportionally so it ALWAYS fits strictly inside `safe_bounds` (`<= 88%` of viewport width and height).
3. **Tile Placement:**
   - **Landscape:** `2` tiles (`HH`, `MM`) or `3` tiles (`HH`, `MM`, `SS` when `show_seconds == true`) arranged in one centered horizontal row.
   - **Portrait:** `2` tiles (`HH` over `MM`) or `3` tiles (`HH`, `MM`, `SS`) arranged in one centered vertical column.
4. **Meridiem (`AM`/`PM`) Badge Placement:**
   - When `snapshot.meridiem` is `Some(_)`, placed inside the top-left quadrant of the hour tile (`inset_x ≈ 0.085 * tile_width`, `inset_y ≈ 0.085 * tile_height`, font height `≈ 0.115 * tile_height`) matching `fliqlo-reference.jpg` and never colliding with single-digit or two-digit hours (`"12"`).
5. **Optional Date Caption Placement:**
   - When `snapshot.date_text` is `Some(_)`, centered horizontally below the bottom-most tile with a proportional vertical gap (`≈ 0.055 * tile_height`, scaling to `~24px` at `1080p` landscape) and clean caption height (`≈ 0.075 * tile_height`, clamped for legibility at compact `400×225` previews).
6. **OLED Pixel-Shift Translation:**
   - Applies `snapshot.pixel_shift` (`(x, y)`) scaled proportionally on compact preview viewports (`scale = min(1.0, min(W, H) / 720.0)`) and clamped strictly against available margin slack so the shifted clock cluster and date caption NEVER clip outside the viewport boundaries.

### 3.4 Brightness Dimming & Built-In Split-Flap Skins
1. **Brightness Luminance Invariant (`Design System Section 3.2`):**
   - Every drawn color (canvas background, tile top/bottom fill, border, hinge, primary digits, secondary `AM`/`PM` & date text, and subtle card elevation shadow) is dimmed via `RgbColor::dimmed(config.brightness_factor())`.
   - For `Classic Dark`, canvas `#000000` and hinge `#000000` remain strictly `#000000` at every brightness setting (`20%`–`100%`).
   - Reducing brightness monotonically decreases pixel luminance without shifting hue ratios (within 8-bit quantization rounding).
2. **Built-In Split-Flap Skin Visual Fidelity:**
   - **`Classic Dark` (`SkinId::ClassicDark`):**
     - Canvas `#000000`, top half `#18181B`, bottom half `#121214`, subtle `#1F1F23` hairline border (`1px` proportional), crisp `#000000` center horizontal hinge seam (`~1.4%` of tile height, min `1px`), bold condensed `#D4D4D8` numerals, `#B4B4BC` `AM`/`PM` badge and date caption.
   - **`Light Edition` (`SkinId::LightEdition`):**
     - Canvas `#F4F4F5`, top half `#FFFFFF`, bottom half `#FAFAFA`, soft crisp `#E4E4E7` hairline border & hinge seam (with subtle ambient drop shadow scaled by brightness so white cards separate crisply from `#F4F4F5`), `#18181B` numerals, `#52525B` `AM`/`PM` badge and date caption.
   - **`Warm Paper` (`SkinId::WarmPaper`):**
     - Canvas `#F6F1E7`, top half `#F2ECE0`, bottom half `#EBE3D3`, subtle `#DFD5C3` card border and `#D4C8B4` hinge seam, `#26211B` editorial ink numerals, `#6B5E4F` `AM`/`PM` badge and date caption.

### 3.5 Animation Rendering (`Flip`, `Fade`, `Instant`)
1. **Per-Tile Selective Updates:**
   - Only changed tiles animate during a transition (`hours || meridiem` → hour tile, `minutes` → minute tile, `seconds` → second tile). Unchanged tiles render identically to their static `current` state.
2. **2.5D Split-Flap (`TransitionMode::Flip`, `0..280ms`):**
   - Each animated tile composes from two offscreen tile-sized `Pixmap` renders (`old_tile` for `previous` text/meridiem and `new_tile` for `current` text/meridiem) for exact clipping of rounded corners and numerals:
     - **Phase 1 — `FlipTopFolding { eased, .. }` (`0..140ms`):**
       - Static background: top half of `new_tile` + bottom half of `old_tile`.
       - Falling top flap: top half of `old_tile` vertically scaled around the horizontal center hinge by `scale_y = (1.0 - eased).max(0.0)`, tinted with progressive hinge shadow darkening (`darken = 1.0 - 0.35 * eased`), plus a subtle darkening overlay band just beneath the hinge on the static bottom half proportional to `eased`.
       - Center hinge seam drawn cleanly along the pivot line.
     - **Phase 2 — `FlipBottomUnfolding { eased, .. }` (`140..280ms`):**
       - Static background: top half of `new_tile` + bottom half of `old_tile`.
       - Unfolding bottom flap: bottom half of `new_tile` vertically scaled downward from the horizontal center hinge by `scale_y = eased.clamp(0.0, 1.0)`, transitioning smoothly from shaded near the hinge (`0.72 + 0.28 * eased`) to full rest luminance at `eased = 1.0`.
       - Center hinge seam drawn cleanly along the pivot line.
     - **Settled (`elapsed_ms >= 280` → `TransitionPhase::Idle`):**
       - Renders identically to `RenderFrame::static_frame(current, config)` (bit-for-bit identical pixels).
3. **Crossfade (`TransitionMode::Fade`, `0..180ms`):**
   - For changed tiles, composites `old_tile` at full opacity followed by `new_tile` blended with `opacity` (`0.0..1.0`) directly onto the surface. Settles bit-for-bit identically to static `current` at `>= 180ms`.
4. **Instant (`TransitionMode::Instant`, `0ms`):**
   - Immediately renders static `current` frame with zero intermediate state.

## 4. Data & Interface Contracts

### Crate Dependencies (`crates/plokplok-render/Cargo.toml`)
- `plokplok-core.workspace = true`
- `tiny-skia.workspace = true` (already configured at `"0.11"`)
- `ttf-parser = "0.25"` (added to `[workspace.dependencies]` and `crates/plokplok-render/Cargo.toml`; pure Rust, zero transitive dependencies, `#![forbid(unsafe_code)]`)

### Module Layout (`crates/plokplok-render/src/`)
- `lib.rs` — Exports `brand`, `color`, `engine`, `fonts`, `layout`, `skins`, `surface` plus clean top-level re-exports (`ClockRenderer`, `Orientation`, `RectF`, `RenderError`, `RenderFrame`, `RenderSurface`, `RenderableClockSkin`, `SplitFlapLayout`, `ClassicDarkSkin`, `LightEditionSkin`, `WarmPaperSkin`).
- `surface.rs` — `RenderError`, `RenderSurface` (`new`, `resize`, `width`, `height`, `pixmap`, `pixmap_mut`, `copy_xrgb_u32`, `copy_rgba8`, `copy_bgra8`, `encode_png`).
- `color.rs` — Runtime `RgbColor` → `tiny_skia::Color` conversion, luminance dimming, hinge-flap shading helpers.
- `fonts.rs` — Embedded SIL OFL font faces (`FontRole::DisplayCondensed`, `FontRole::UiSans`), `ttf-parser` → `tiny_skia::Path` builder, tabular digit cell layout, optical vertical centering, proportional text layout.
- `layout.rs` — `Orientation`, `RectF`, `SplitFlapLayout`, `compute_split_flap_layout(width, height, snapshot, config)`.
- `skins/mod.rs` — `RenderableClockSkin: ClockSkin` trait and skin lookup for `P2-S1` built-in split-flap skins.
- `skins/split_flap.rs` — Shared split-flap card, hinge, meridiem, date, and 2.5D flip/crossfade renderer + `ClassicDarkSkin`, `LightEditionSkin`, `WarmPaperSkin`.
- `engine.rs` — `RenderFrame`, `ClockRenderer::render(...)`.
- `examples/render_preview.rs` — Local preview generator writing sample PNGs into `target/previews/` for visual verification.

### Bundled Font Assets (`assets/fonts/`)
- `assets/fonts/Oswald-Bold.ttf` — SIL OFL 1.1 condensed geometric bold numerals.
- `assets/fonts/Inter-SemiBold.ttf` — SIL OFL 1.1 geometric sans for `AM`/`PM` and date captions.
- `assets/fonts/OFL.txt` — SIL Open Font License 1.1 attribution notice covering both bundled typefaces.

## 5. Edge Cases, Error Handling & Security
- **Zero `unsafe` Code:** All rendering, font outline parsing, and framebuffer conversion code in `crates/plokplok-render` MUST remain 100% safe Rust (zero `unsafe` blocks, zero Clippy warnings under `-D warnings`).
- **Degenerate & Extreme Viewport Dimensions:**
  - `width == 0` or `height == 0` returns `Err(RenderError::InvalidDimensions { width, height })` without panicking.
  - Ultra-wide (`3440×1440`, `5120×1440`), portrait (`1080×1920`, `1440×2560`), square (`1000×1000`), and compact preview/swatch sizes (`400×225`, `160×90`, `64×36`) MUST render cleanly with finite coordinates, positive radii, and zero out-of-bounds clipping.
- **Buffer Slice Mismatch Safety:** `copy_xrgb_u32`, `copy_rgba8`, and `copy_bgra8` return `Result<(), RenderError>` (or gracefully validate exact buffer length) rather than panicking on undersized caller slices.
- **Extreme Scale & OLED Shift Combinations:** Even at `scale = 125%`, `show_seconds = true`, `show_date = true`, and maximum `oled_pixel_shift = true` (`±16px`), layout clamping MUST keep every tile and date caption completely inside the viewport.
- **Font Licensing Compliance:** Bundled fonts MUST be verified SIL OFL 1.1 with license text preserved in `assets/fonts/OFL.txt` and zero proprietary/non-distributable system fonts referenced or bundled.
- **Determinism:** Rendering the same `(RenderFrame, width, height)` twice MUST yield bit-for-bit identical pixel buffers across invocations.

## 6. Acceptance Criteria
- [ ] `crates/plokplok-render` builds a CPU-first `tiny-skia` `RenderSurface` & `ClockRenderer` pipeline with zero GPU dependencies and zero `unsafe` code, providing verified `copy_xrgb_u32`, `copy_rgba8`, `copy_bgra8`, and `encode_png` exports.
- [ ] Bundled SIL OFL fonts (`Oswald-Bold.ttf`, `Inter-SemiBold.ttf`, plus `OFL.txt`) are embedded via `include_bytes!`, rasterized via pure-Rust `ttf-parser` → `tiny_skia::Path`, and tested to guarantee identical tabular cell widths across digits `'0'`–`'9'`.
- [ ] `Classic Dark`, `Light Edition`, and `Warm Paper` render cleanly without clipping at landscape (`1920×1080`), portrait (`1080×1920`), and compact preview (`400×225`) resolutions across `12h`/`24h`, `show_seconds` (`true`/`false`), `show_date` (`true`/`false`), and `scale` (`50%`–`125%`).
- [ ] Responsive layout tests verify side-by-side tile coordinates in landscape (`width >= height`), vertically stacked tile coordinates in portrait (`width < height`), `~8%` corner radius ratio, and strict containment within viewport safe margins even with `oled_pixel_shift = true`.
- [ ] 2.5D split-flap animation tests verify distinct mid-flip frames across `0..280ms` (top-folding `< 140ms` and bottom-unfolding `>= 140ms`), selective per-tile animation (unchanged hour tile stays identical when only minutes change), smooth `180ms` crossfade frames, and bit-for-bit equivalence between settled frames (`>= 280ms` / `>= 180ms` / `Instant`) and static `current` frames.
- [ ] Brightness dimming tests verify uniform luminance reduction toward `#000000` across `brightness = 100%, 60%, 20%` while confirming `Classic Dark` pure-black canvas pixels remain strictly `#000000` at every brightness level.
- [ ] `cargo run -p plokplok-render --example render_preview` generates visually inspected PNG previews of `Classic Dark`, `Light Edition`, and `Warm Paper` (landscape, portrait, preview, and mid-flip frames) under `target/previews/`.
- [ ] `atool verify P2-S1 --json` passes all configured checks (`cargo test --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace --all-targets`, `cargo build --workspace`) with zero warnings and zero errors.

## 7. Open Questions & Ambiguities
None — all ambiguities resolved.
