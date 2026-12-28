---
artifact: spec
status: approved
version: 2
updated_at: '2026-12-28T03:43:15Z'
upstream_hashes:
  project_context: 705b3c337820bd253650c309d12f93022b0499e3d272978c94fe56841cea9f7c
  design: 34f4b2cfdb63e3fa9758247347aa5909a238792d65da98c13c007830defadd1b
---

# Specification: P2-S2 — Additional Clock Skins (`Midnight OLED`, `Retro Amber`, `Swiss Analog`) & Unified `SkinRegistry`

## 1. Traceability
- **Roadmap Phase:** `PHASE-2` — CPU-First 2D Clock Rendering Engine & Six Curated Skins
- **Specification ID:** `P2-S2`
- **Depends On:** `P2-S1` (`IMPLEMENTED`)
- **Project Context References:**
  - Section 4.1 (Clock Screensaver & Variants — Midnight OLED Minimal, Retro Amber Digital, Swiss Analog; Shared `ClockSkin` Trait; Per-Clock Customization Controls)
  - Section 4.3 (Compact Management Interface — 3×2 Skin Picker Swatch Previews)
  - Section 5 (Technology Stack & Architectural Constraints — Pure-Rust CPU-First `tiny-skia` Core, Zero GPU Dependencies)
- **Design System References:**
  - `docs/design/design-system.md` Section 3.2 (Six Built-In Clock Skin Palettes & Brightness Dimming Invariant)
  - `docs/design/design-system.md` Section 4.1 (Bundled Geometric Sans for Midnight OLED & Custom Vector 7-Segment Numerals for Retro Amber)
  - `docs/design/design-system.md` Section 5.2 & 5.3 (Responsive Landscape/Portrait Layout, Safe Margins, OLED Pixel Shift & Compact 3×2 Skin Swatch Cards)
  - `docs/design/design-system.md` Section 8 (Crossfade `180ms` & Instant `0ms` Transitions for Non-Flip Skins)
  - `docs/design/tokens.json` (Canonical Palette Hexes for `midnight_oled`, `retro_amber`, and `swiss_analog`)
- **ADR References:**
  - `ADR-001` (Pure-Rust Dual-Surface Architecture — Shared `tiny-skia` Core)
  - `ADR-004` (v1 6-Skin Roster & Dual Preview)
  - `ADR-006` (Horological Minimalism Design System Tokens & Zero System-Font Drift)

## 2. Objective & Scope
Complete Phase 2 of the CPU-first `tiny-skia` rendering engine in `crates/plokplok-render` by implementing the remaining three curated built-in clock skins — **Midnight OLED Minimal**, **Retro Amber Digital**, and **Swiss Analog** — together with a unified 6-skin `SkinRegistry` and a compact thumbnail swatch renderer for the `iced` management GUI's `3×2` skin picker (`P4-S1`).

### In Scope
- **`MidnightOledSkin` (`SkinId::MidnightOled`, `midnight_oled`):**
  - Frameless ultra-minimal typographic clock rendered on a strictly pure-black OLED canvas (`#000000`) using the already-bundled SIL OFL geometric sans typeface (`FontRole::UiSans` / `Inter-SemiBold.ttf`) with strict tabular numeral widths.
  - Zero cards, zero tile borders, zero drop shadows, and zero background glow so every background pixel remains strictly `#000000` (`[0, 0, 0, 255]`) at every brightness level (`20%`–`100%`).
  - Responsive landscape (horizontal `HH:MM` or `HH:MM:SS` with clean geometric colon dots) and portrait (stacked `HH` over `MM`, optional `SS` below) layouts clamped strictly inside `6%` safe margins across `scale = 50%..=125%`, optional `AM`/`PM` badge and centered date caption in `secondary` (`#71717A`), and clamped OLED pixel shift.
- **`RetroAmberSkin` (`SkinId::RetroAmber`, `retro_amber`):**
  - Custom pure-Rust vector-drawn chamfered 7-segment display rendered directly via `tiny_skia::Path` (zero extra font assets, razor-sharp at 4K/5K).
  - Recessed matte dark-glass bezel (`#14100A` fill, `#231B0E` hairline border) on `#0A0805` canvas, dim unlit ghost segments (`#2A1E0A`) behind every digit cell, restrained translucent amber halo (`#F59E0B`), bright active amber segments (`#FFB000`), geometric colon separators, and `secondary` (`#C27803`) `AM`/`PM` + optional date caption.
  - Responsive landscape (horizontal `HH:MM` / `HH:MM:SS` inside a unified glass bezel) and portrait (stacked rows inside the bezel) layouts clamped strictly inside `6%` safe margins with OLED pixel shift and uniform brightness dimming.
- **`SwissAnalogSkin` (`SkinId::SwissAnalog`, `swiss_analog`):**
  - Minimalist Swiss railway-inspired matte circular dial (`#161619` dial on `#0E0E10` canvas, `#2C2C32` outer rim & minute ticks, crisp `#F4F4F5` 12-hour baton markers with heavier cardinal 12/3/6/9 batons).
  - Precision tapered/baton `#F4F4F5` hour and minute hands plus iconic `#E11D48` Swiss red second hand with circular lollipop tip and rear counterweight (drawn only when `snapshot.seconds_visible == true`), driven directly by `ClockSnapshot`'s `hour_angle_deg`, `minute_angle_deg`, and `second_angle_deg`.
  - Recessed horological date window (`#0E0E10` aperture, `#2C2C32` rim, `#A1A1AA` text) displayed inside the lower dial when `show_date == true`, staying cleanly clear of cardinal batons and centered across both landscape and portrait viewports.
- **Unified `SkinRegistry` & Swatch Rendering (`skins/mod.rs` / `registry.rs`):**
  - Canonical ordered 6-skin registry (`SkinRegistry::all()`, `SkinRegistry::get(SkinId)`, `SkinRegistry::by_slug(&str)`, `SkinRegistry::ids()`) aligned 1:1 with `plokplok_core::ALL_SKIN_IDS` and `docs/design/tokens.json`.
  - Wire all 6 skins into `ClockRenderer::render` so every `SkinId` renders cleanly without `UnsupportedSkin`.
  - Compact thumbnail swatch helper (`render_skin_swatch` and `render_skin_swatch_into`) producing crisp, iconic `16:9` miniature previews (e.g., `160×90`, `120×68`) for all 6 skins for direct use by `plokplok-gui` (`P4-S1`).
- **Transition Handling for Non-Flip Skins:**
  - All 3 new skins honor `ClockSkin::effective_transition` (`Flip` gracefully degrades to `180ms` `Fade`; `Fade` renders smooth `180ms` crossfade; `Instant` swaps at `0ms`; settled frames at `>= 180ms` match static `current` bit-for-bit).
- **Updated Visual Preview Generator & Automated Test Suite:**
  - Extend `examples/render_preview.rs` to export landscape, portrait, seconds+date, and `160×90` thumbnail swatches for all 6 skins under `target/previews/`.
  - Add thorough unit and integration tests covering all 6 skins, `SkinRegistry` completeness/ordering, `Midnight OLED` strict `#000000` background pixel assertions, `Retro Amber` 7-segment digit geometry (`0`–`9`), `Swiss Analog` dial/hand rendering with & without seconds/date, crossfade/instant transitions, brightness dimming luminance invariants, and swatch rendering.

### Out of Scope
- `winit` + `softbuffer` screensaver windowing runtime and smart sleep loop — covered in `P3-S1`.
- Native OS screensaver packaging (`.scr`, `.saver`, Linux idle helpers) — covered in `P3-S2` and `P3-S3`.
- `iced` management GUI layout and `3×2` interactive picker widget — covered in `P4-S1` and `P4-S2`.
- Committed `docs/media/` documentation screenshots and `README.md` — covered in `P5-S2`.

## 3. Functional Requirements

### 3.1 `Midnight OLED Minimal` (`SkinId::MidnightOled`)
1. **Palette (`docs/design/tokens.json`):**
   - Canvas: `#000000` (pure OLED black, preserved strictly at every brightness level `20%`–`100%`).
   - Primary numerals & colon separators: `#E4E4E7` dimmed by `config.brightness_factor()`.
   - Secondary (`AM`/`PM` indicator & optional date caption): `#71717A` dimmed by `config.brightness_factor()`.
   - Zero card fills, borders, hinges, or ambient shadows — every non-glyph pixel MUST be strictly `[0, 0, 0, 255]`.
2. **Typography & Responsive Layout:**
   - Renders numerals via bundled `FontRole::UiSans` (`Inter-SemiBold.ttf`) using strict tabular digit cells so digits never jitter horizontally.
   - **Landscape (`width >= height`):** Single horizontal cluster `HH : MM` (or `HH : MM : SS` when `show_seconds == true`), centered vertically and horizontally, with crisp circular geometric colon dots separating groups. When `meridiem` is `Some(AM/PM)`, renders a compact uppercase badge neatly aligned to the upper-right (or upper-left) of the time cluster without overlapping digits. Optional date caption (`snapshot.date_text`) centered cleanly below the time cluster.
   - **Portrait (`width < height`):** Vertically stacked frameless rows (`HH` over `MM`, optional `SS` below) centered horizontally, with compact `AM`/`PM` indicator cleanly placed above/beside the hour row and optional centered date caption below.
   - Base scale (`100%`) occupies `~72%` of the limiting viewport dimension; `scale` (`50%`–`125%`) and `snapshot.pixel_shift` clamp strictly inside `6%` safe margins so no glyph or date caption clips at any resolution (`1920×1080`, `1080×1920`, `400×225`, `160×90`).
3. **Transitions:**
   - `Flip` degrades via `effective_transition` to `Fade` (`180ms` linear crossfade between `previous` and `current` renders); `Instant` swaps immediately (`0ms`). Settled frames (`>= 180ms`) are bit-for-bit identical to static `current`.

### 3.2 `Retro Amber Digital` (`SkinId::RetroAmber`)
1. **Palette (`docs/design/tokens.json`):**
   - Canvas: `#0A0805`
   - Glass display bezel fill (`tileFlat`): `#14100A`, bezel border: `#231B0E`
   - Ghost unlit segments (`ghostSegment`): `#2A1E0A`
   - Active lit segments (`digit`): `#FFB000`
   - Subtle phosphor halo (`glow`): `#F59E0B`
   - Secondary (`AM`/`PM` & optional date caption): `#C27803`
   - All colors scale luminance uniformly toward `#000000` via `RgbColor::dimmed(config.brightness_factor())`.
2. **Custom Pure-Rust Vector 7-Segment Geometry:**
   - Each digit cell renders 7 chamfered hexagonal segments (`A` top, `B` upper-right, `C` lower-right, `D` bottom, `E` lower-left, `F` upper-left, `G` middle) with crisp mitered/chamfered ends and clean inter-segment gaps directly via `tiny_skia::Path` (subtle rightward italic slant of `~4°`–`6°` optional or clean upright horological geometry — upright/crisp chamfered geometry keeps exact vertical symmetry and ultra-clean legibility even at `160×90` thumbnails!).
   - Canonical 7-segment bitmasks for ASCII `'0'..='9'`:
     - `'0'`: `A B C D E F`
     - `'1'`: `B C`
     - `'2'`: `A B G E D`
     - `'3'`: `A B G C D`
     - `'4'`: `F G B C`
     - `'5'`: `A F G C D`
     - `'6'`: `A F G E D C`
     - `'7'`: `A B C`
     - `'8'`: `A B C D E F G`
     - `'9'`: `A B C D F G`
   - Every digit slot first draws all 7 segments in `ghostSegment` (`#2A1E0A`), then draws a restrained 2-layer low-alpha `#F59E0B` glow halo behind active segments (bounded strictly inside the glass bezel clip mask), then fills active segments crisply in `#FFB000`.
   - In `12h` single-digit hours (`"1"`–`"9"`), the leading tens digit slot displays all 7 unlit ghost segments (`" 9"`) while the ones digit lights up, faithfully evoking a vintage hardware digital desk clock; in `24h` mode (`"00"`–`"23"`), both hour digits light up (`snapshot.hour_padded`).
3. **Responsive Layout & Transitions:**
   - **Landscape (`width >= height`):** Unified rounded matte-glass bezel (`8%` height radius, max capped proportionally) enclosing `HH : MM` (or `HH : MM : SS` when `show_seconds == true`) with chamfered/circular colon pips (ghost + lit amber) and compact `AM`/`PM` label inside the top-left/top-right bezel interior. Optional date caption centered below the bezel.
   - **Portrait (`width < height`):** Rounded matte-glass bezel arranged vertically (`HH` over `MM`, optional `SS` below) with subtle horizontal separator pips between rows, `AM`/`PM` indicator inside the top bezel, and optional date caption below.
   - Respects `scale` (`50%`–`125%`), `6%` safe margins, and clamped OLED pixel shift.
   - `Flip` degrades to `180ms` `Fade` (crossfading active segments cleanly over the static bezel/ghost layer); `Instant` swaps immediately.

### 3.3 `Swiss Analog` (`SkinId::SwissAnalog`)
1. **Palette (`docs/design/tokens.json`):**
   - Canvas: `#0E0E10`
   - Matte circular dial face (`dial` / `tile_flat`): `#161619`
   - Outer rim & minute track ticks (`border`): `#2C2C32`
   - Hour baton markers, hour hand & minute hand (`hands` / `primary`): `#F4F4F5`
   - Signature Swiss railway second hand (`secondHand` / `accent`): `#E11D48`
   - Date window text (`secondary`): `#A1A1AA`
   - All colors scale luminance uniformly toward `#000000` via `RgbColor::dimmed(config.brightness_factor())`.
2. **Dial Geometry & Horological Precision:**
   - Centered circular dial with diameter derived from `min(viewport_width, viewport_height) * 0.72 * scale_factor`, clamped strictly inside `6%` viewport safe margins (`safe_bounds.width.min(safe_bounds.height)`), translated by clamped OLED `pixel_shift`.
   - Dial perimeter features:
     - Crisp outer bezel stroke (`#2C2C32`).
     - 60 radial minute tick marks (`#2C2C32` subtle hairlines at non-hour positions).
     - 12 crisp rectangular rounded-cap baton hour markers (`#F4F4F5`), with cardinal positions (`12, 3, 6, 9`) slightly longer/bolder for immediate glanceable orientation.
   - **Optional Date Window (`show_date == true`):**
     - Recessed rounded date aperture (`#0E0E10` fill, `#2C2C32` `1px` border) centered horizontally on the vertical midline in the lower dial (`y ≈ cy + 0.34 * radius`), displaying `snapshot.date_text` (`"Sun, Dec 27"`) in `#A1A1AA` (`FontRole::UiSans`) scaled cleanly to fit inside the aperture without touching the center pin or 6 o'clock baton.
   - **Precision Clock Hands (driven by `ClockSnapshot` angles, `0°` = 12 o'clock clockwise):**
     - **Hour hand:** Bold `#F4F4F5` horological baton (`length ≈ 0.50 * R`, counterweight `≈ 0.14 * R`, width `≈ 0.056 * R`).
     - **Minute hand:** Sleek longer `#F4F4F5` baton (`length ≈ 0.74 * R`, counterweight `≈ 0.16 * R`, width `≈ 0.038 * R`).
     - **Second hand (`snapshot.seconds_visible == true` only):** Iconic `#E11D48` Swiss railway slender shaft (`length ≈ 0.76 * R`, counterweight `≈ 0.22 * R`, width `≈ 0.014 * R`) terminating in a signature circular lollipop disc (`radius ≈ 0.044 * R` centered at `~0.68 * R` along the hand). Omitted completely when `show_seconds == false`.
     - **Center pivot cap:** Crisp concentric hub cap (`#F4F4F5` collar, `#E11D48` center pin when seconds visible or `#161619` dark center jewel when seconds hidden).
   - **Optional `AM`/`PM` indicator:** On an analog dial, `12h`/`24h` hands follow the 12-hour cycle naturally; when `time_format == Hour12` and viewport dial radius is large enough (`R >= 60px`), an ultra-subtle compact `AM`/`PM` caption may appear in the upper-middle dial (`y ≈ cy - 0.32 * R`, `#A1A1AA` at muted opacity) — or omitted at tiny swatch sizes so the dial stays uncluttered!
3. **Transitions:**
   - `Flip` degrades to `180ms` `Fade` (crossfading the hand layer between `previous` and `current` angles over the static dial); `Instant` swaps immediately.

### 3.4 Unified `SkinRegistry` & Compact Thumbnail Swatch Helper
1. **`SkinRegistry` (`crates/plokplok-render/src/skins/mod.rs`):**
   - Exposes all **6** skins in canonical `ALL_SKIN_IDS` order:
     1. `classic_dark` (`ClassicDarkSkin`)
     2. `light_edition` (`LightEditionSkin`)
     3. `midnight_oled` (`MidnightOledSkin`)
     4. `warm_paper` (`WarmPaperSkin`)
     5. `retro_amber` (`RetroAmberSkin`)
     6. `swiss_analog` (`SwissAnalogSkin`)
   - API:
     - `SkinRegistry::all() -> &'static [&'static dyn RenderableClockSkin]`
     - `SkinRegistry::ids() -> &'static [SkinId]` (`&ALL_SKIN_IDS`)
     - `SkinRegistry::get(id: SkinId) -> &'static dyn RenderableClockSkin` (total, infallible lookup)
     - `SkinRegistry::by_slug(slug: &str) -> Option<&'static dyn RenderableClockSkin>`
   - `ClockRenderer::skin(id)` returns `Some(SkinRegistry::get(id))` for all 6 `SkinId` variants, and `ClockRenderer::render(surface, frame)` succeeds for every `SkinId`.
2. **Thumbnail Swatch Helper (`swatch.rs` or `engine.rs`):**
   - `render_skin_swatch(skin_id: SkinId, width: u32, height: u32) -> Result<RenderSurface, RenderError>`
   - `render_skin_swatch_into(surface: &mut RenderSurface, skin_id: SkinId) -> Result<(), RenderError>`
   - Uses a deterministic horological showcase timestamp (`10:10:35 AM`, `Sun, Dec 27`) with clean swatch config (`scale = 115` for crisp readability inside compact `160×90` / `120×68` cards, `brightness = 100`, `show_date = false`, `show_seconds = true` strictly for `SwissAnalog` so its signature red second hand shines on its swatch card, and `show_seconds = false` for the 5 digital/flip skins so digits stay large and immediately recognizable!).

## 4. Data & Interface Contracts

### Crate Dependencies
- **Zero new external crates** required! Reuses `plokplok-core`, `tiny-skia`, and `ttf-parser` already configured in `P2-S1`.

### Public Module & Type Additions (`crates/plokplok-render/src/`)
- `skins/midnight_oled.rs` — `MidnightOledSkin` implementing `ClockSkin` + `RenderableClockSkin`.
- `skins/retro_amber.rs` — `RetroAmberSkin` implementing `ClockSkin` + `RenderableClockSkin` + pure-Rust vector 7-segment geometry helper (`segment_mask_for_digit`).
- `skins/swiss_analog.rs` — `SwissAnalogSkin` implementing `ClockSkin` + `RenderableClockSkin`.
- `skins/mod.rs` — Exports all 6 concrete skins + `SkinRegistry` (`all`, `ids`, `get`, `by_slug`) + updated `builtin_skin`.
- `engine.rs` — Wires `ClockRenderer` through `SkinRegistry::get` + adds `render_skin_swatch` and `render_skin_swatch_into`.
- `lib.rs` — Re-exports `MidnightOledSkin`, `RetroAmberSkin`, `SwissAnalogSkin`, `SkinRegistry`, `render_skin_swatch`, and `render_skin_swatch_into`.

## 5. Edge Cases, Error Handling & Security
- **Zero `unsafe` Code:** All 3 new skins, vector 7-segment geometry, analog dial trig, and `SkinRegistry` MUST compile with zero `unsafe` blocks and zero Clippy warnings (`-D warnings`).
- **Midnight OLED Pure-Black Guarantee:** Automated pixel tests MUST scan the rendered framebuffer for `MidnightOled` and assert that background pixels (outside the numeral/date bounding boxes and at all viewport corners/margins) are strictly `[0, 0, 0, 255]` across `brightness = 100%, 60%, 20%`.
- **Extreme Resolutions & Compact Swatches:** All 3 new skins MUST render cleanly without clipping, NaN coordinates, or panic across `1920×1080`, `1080×1920`, `3440×1440`, `400×225`, `160×90`, and `80×45` swatch sizes, across `scale = 50%..=125%`, `show_seconds = true/false`, `show_date = true/false`, and `oled_pixel_shift = true/false`.
- **Analog Hand Angle Wraparound:** Angles `0°`, `90°`, `180°`, `270°`, and `359.5°` (midnight, 3:00, 6:00, 9:00, 11:59:59) MUST render smoothly without quadrant sign flips.
- **Determinism:** Rendering any of the 6 skins or swatches twice with identical inputs yields bit-for-bit identical pixel buffers.

## 6. Acceptance Criteria
- [ ] `SkinRegistry` exposes all 6 curated built-in skins (`classic_dark`, `light_edition`, `midnight_oled`, `warm_paper`, `retro_amber`, `swiss_analog`) in canonical order matching `docs/design/tokens.json` and `plokplok_core::ALL_SKIN_IDS`, and `ClockRenderer::render` succeeds for every `SkinId`.
- [ ] `Midnight OLED Minimal` renders frameless tabular geometric typography in landscape (`1920×1080`), portrait (`1080×1920`), and compact preview (`400×225`) with/without seconds and date, and automated pixel tests confirm background/margin pixels remain strictly pure black (`#000000`, `[0, 0, 0, 255]`) at `brightness = 100%, 60%, 20%`.
- [ ] `Retro Amber Digital` renders custom pure-Rust vector chamfered 7-segment numerals (`0`–`9` verified by unit tests), dim ghost segments (`#2A1E0A`), subtle amber halo (`#F59E0B`), and matte glass bezel (`#14100A`) cleanly across landscape, portrait, and preview sizes with/without seconds and date.
- [ ] `Swiss Analog` renders its matte circular dial (`#161619`), 60 minute ticks + 12 baton hour markers, hour/minute hands (`#F4F4F5`), signature Swiss red lollipop second hand (`#E11D48`, shown only when `show_seconds = true`), and recessed date window (`#A1A1AA`, shown only when `show_date = true`) cleanly across landscape, portrait, and preview sizes.
- [ ] All 3 new skins support `180ms` crossfade (including graceful `Flip` → `Fade` degradation), `0ms` instant swap (settling bit-for-bit identically to static `current`), uniform luminance brightness dimming toward `#000000`, and clamped OLED pixel shift without clipping.
- [ ] `render_skin_swatch` / `render_skin_swatch_into` generates crisp, visually distinct, non-blank compact thumbnail swatches (`160×90` and `120×68`) for all 6 skins without clipping or errors.
- [ ] `cargo run -p plokplok-render --example render_preview` exports visually inspected PNG previews (landscape, portrait, and `160×90` swatches) covering all 6 skins under `target/previews/`.
- [ ] `atool verify P2-S2 --json` passes all configured checks (`cargo test --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace --all-targets`, `cargo build --workspace`) with zero warnings and zero errors.

## 7. Open Questions & Ambiguities
None — all ambiguities resolved.
