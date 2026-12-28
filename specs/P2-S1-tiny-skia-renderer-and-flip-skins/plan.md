# Implementation Plan: P2-S1 — `tiny-skia` Core Renderer, Bundled Fonts & Split-Flap Skins

## 1. Technical Approach
Implement the pure-Rust, CPU-first 2D clock rendering engine in `crates/plokplok-render` on top of `tiny-skia` and `plokplok-core`, keeping zero GPU dependencies and zero `unsafe` code across the entire crate:

1. **Reusable CPU Framebuffer & Pixel Exporters (`surface.rs`, `color.rs`):**
   - Wrap `tiny_skia::Pixmap` in `RenderSurface` with `new(width, height)` and zero-reallocation `resize(width, height)` for steady-state rendering.
   - Provide safe, length-validated pixel export methods tailored to every downstream consumer:
     - `copy_xrgb_u32(&self, dst: &mut [u32])` (`0x00RRGGBB`) for `softbuffer` (`P3-S1`).
     - `copy_rgba8(&self, dst: &mut [u8])` (unpremultiplied straight RGBA8) for `iced` live previews (`P4-S1`).
     - `copy_bgra8(&self, dst: &mut [u8])` (unpremultiplied BGRA8) for Win32 DIB / macOS `CGImage` (`P3-S2`, `P3-S3`).
     - `encode_png(&self)` for visual previews, tests, and mockup automation (`P5-S2`).
   - Route every rendered color through `plokplok_core::RgbColor::dimmed(config.brightness_factor())` in `color.rs` so brightness dimming scales luminance uniformly toward `#000000` while preserving true `#000000` OLED black.

2. **Bundled SIL OFL Fonts & Vector Outline Rasterization (`assets/fonts/`, `fonts.rs`):**
   - Bundle two verified SIL OFL 1.1 static TrueType fonts under `assets/fonts/` alongside `assets/fonts/OFL.txt`:
     - `Oswald-Bold.ttf` — condensed bold geometric numerals matching [fliqlo-reference.jpg](file:///c:/Users/keith/OneDrive/Documents/GitHub/plokplok/docs/design/references/fliqlo-reference.jpg).
     - `Inter-SemiBold.ttf` — clean geometric sans for top-left `AM`/`PM` indicators and optional centered date captions (and reusable by `P2-S2`).
   - Embed both fonts via `include_bytes!` and parse glyph outlines with `ttf-parser = "0.25"` (pure Rust, zero transitive deps, `#![forbid(unsafe_code)]`), converting TrueType/OpenType contours directly into `tiny_skia::Path` via `ttf_parser::OutlineBuilder`.
   - Cache per-face metrics via `OnceLock` (`units_per_em`, uniform `tabular_digit_advance = max('0'..='9')`, and optical `'0'..='9'` vertical bounding box). Center every digit inside its uniform tabular cell so digits never jitter horizontally during flips and sit optically centered vertically across the center hinge.

3. **Resolution- & Orientation-Independent Layout Engine (`layout.rs`):**
   - Pure mathematical geometry solver (`compute_split_flap_layout`) decoupled from pixel allocation for fast, deterministic verification:
     - Switches automatically between `Orientation::Landscape` (`width >= height`, horizontal row of 2 or 3 tiles) and `Orientation::Portrait` (`width < height`, vertical column of 2 or 3 tiles).
     - Uses square-proportioned tiles (`width / height = 0.96`), `8%` corner radius (`tokens.json` `radii.tileRatio`), `4.5%` inter-tile gap, `72%` base viewport occupancy at `scale = 100%`, and strict `6%` safe-margin clamping across `scale = 50..=125%`, `show_seconds`, and `show_date`.
     - Places the compact `AM`/`PM` badge in the top-left of the hour card and centers the optional date caption below the tile cluster.
     - Scales and clamps `ClockSnapshot::pixel_shift` against available margin slack so OLED burn-in shifting never clips tiles or date captions at any viewport size.

4. **Shared Split-Flap Renderer, 2.5D Animation & Built-In Skins (`shapes.rs`, `skins/mod.rs`, `skins/split_flap.rs`, `engine.rs`):**
   - Define `RenderableClockSkin: ClockSkin` in `skins/mod.rs` and `RenderFrame` / `ClockRenderer` in `engine.rs`.
   - Implement `ClassicDarkSkin`, `LightEditionSkin`, and `WarmPaperSkin` backed by `SkinId::palette()` tokens and a shared, DRY `split_flap.rs` renderer with subtle per-skin chrome (e.g. soft ambient card elevation shadow on light surfaces, matte two-tone flap halves, hairline bezel border, crisp center horizontal hinge seam).
   - Animate **only** tiles whose value changed (`ChangedFields`):
     - `Idle` / `Instant` / unchanged tiles draw directly onto the target surface.
     - `FlipTopFolding` (`0..140ms`) and `FlipBottomUnfolding` (`140..280ms`) render old and new tile snapshots into local tile-sized pixmaps and composite foreshortened flap halves around the center hinge with dynamic hinge shading and subtle cast shadow, settling bit-for-bit identically to static `current` at `>= 280ms`.
     - `Crossfade` (`0..180ms`) alpha-blends `new_tile` over `old_tile` smoothly and settles bit-for-bit identically to static `current` at `>= 180ms`.
   - Leave existing `crates/plokplok-render/src/brand/` completely untouched so `P1-S2`'s byte-level deterministic asset tests stay untouched and green.

5. **Visual Preview Generator (`examples/render_preview.rs`):**
   - Add a local example (`cargo run -p plokplok-render --example render_preview`) writing rendered PNGs into gitignored `target/previews/` so the developer can visually inspect `Classic Dark`, `Light Edition`, and `Warm Paper` across landscape, portrait, compact preview, and mid-flip frames immediately.

## 2. Planned File Changes

### Create
- `assets/fonts/Oswald-Bold.ttf` — Official SIL OFL 1.1 condensed bold typeface for split-flap clock numerals.
- `assets/fonts/Inter-SemiBold.ttf` — Official SIL OFL 1.1 geometric sans typeface for `AM`/`PM` badges and date captions.
- `assets/fonts/OFL.txt` — SIL Open Font License 1.1 notice and copyright attribution for both bundled fonts.
- `crates/plokplok-render/src/surface.rs` — `RenderError` and `RenderSurface` (`tiny_skia::Pixmap` wrapper + `XRGB`/`RGBA8`/`BGRA8`/PNG exporters).
- `crates/plokplok-render/src/color.rs` — Runtime `RgbColor` → `tiny_skia::Color` conversion, uniform brightness dimming, and hinge shading utilities.
- `crates/plokplok-render/src/shapes.rs` — Shared rounded-rectangle, half-rounded-rectangle, and clip-mask `tiny-skia` vector primitives.
- `crates/plokplok-render/src/fonts.rs` — Embedded SIL OFL font faces, `ttf-parser` → `tiny_skia::Path` outline builder, strict tabular numeral renderer, and proportional text renderer.
- `crates/plokplok-render/src/layout.rs` — Responsive landscape/portrait `SplitFlapLayout` solver with `6%` safe-margin clamping, optional seconds/date geometry, and clamped OLED pixel shift.
- `crates/plokplok-render/src/skins/mod.rs` — `RenderableClockSkin` trait extending `ClockSkin` and built-in skin lookup (`ClassicDark`, `LightEdition`, `WarmPaper`).
- `crates/plokplok-render/src/skins/split_flap.rs` — Shared split-flap card renderer, 2.5D fold/unfold & crossfade compositor, and `ClassicDarkSkin`, `LightEditionSkin`, `WarmPaperSkin`.
- `crates/plokplok-render/src/engine.rs` — `RenderFrame` and `ClockRenderer` entrypoint.
- `crates/plokplok-render/examples/render_preview.rs` — Local preview PNG exporter writing to `target/previews/`.
- `crates/plokplok-render/tests/renderer_integration.rs` — End-to-end integration tests validating all 3 skins, resolutions, orientations, transitions, brightness dimming luminance, OLED shift, and pixel exports.

### Modify
- `Cargo.toml` — Add `ttf-parser = "0.25"` to `[workspace.dependencies]`.
- `crates/plokplok-render/Cargo.toml` — Depend on `ttf-parser.workspace = true`.
- `crates/plokplok-render/src/lib.rs` — Declare and re-export the new rendering modules and public API types while keeping `brand` and `renderer_info()` intact.

## 3. Data & Migration Plan
None — `plokplok-render` is a stateless CPU-first rendering library consuming `plokplok-core` snapshots and configuration structs (`workflow.database.enabled: false`).

## 4. Verification & Test Strategy
Each acceptance criterion in `specs/P2-S1-tiny-skia-renderer-and-flip-skins/spec.md` maps to automated verification:

| Acceptance Criterion | Automated Verification |
|---|---|
| CPU-first `RenderSurface` & `ClockRenderer`, zero `unsafe`, `XRGB`/`RGBA8`/`BGRA8`/PNG exports | Unit tests in `surface.rs` verifying zero-dimension rejection, resize reuse, exact byte/u32 channel mapping (including alpha unpremultiplication), buffer length validation, PNG header magic, and deterministic bit-for-bit repeated renders. |
| Bundled SIL OFL fonts + `ttf-parser` vectorization + strict tabular digit widths | Unit tests in `fonts.rs` verifying both embedded fonts load cleanly, glyphs `'0'`–`'9'`, `'A'`, `'M'`, `'P'`, and date letters produce non-empty `tiny_skia::Path`s, and every digit `'0'`–`'9'` reports identical tabular cell width. |
| 3 split-flap skins across `1920×1080`, `1080×1920`, `400×225`, `12h`/`24h`, seconds, date, scale `50–125%` | Integration tests in `tests/renderer_integration.rs` rendering `ClassicDark`, `LightEdition`, and `WarmPaper` across all resolutions/config combinations and verifying non-blank distinct outputs, correct canvas/tile/digit pixel sampling, and zero clipping. |
| Responsive layout & OLED shift containment | Unit tests in `layout.rs` asserting side-by-side tiles for `width >= height`, stacked tiles for `width < height`, `corner_radius / tile_width ≈ 0.08`, strict containment within viewport & safe margins across `scale = 50, 100, 125`, `show_seconds`, `show_date`, and extreme `PixelOffset`. |
| 2.5D split-flap animation, selective per-tile updates, crossfade & instant settling | Integration tests in `tests/renderer_integration.rs` sampling `0ms, 40ms, 70ms, 130ms, 150ms, 210ms, 280ms` for `Flip` and `0ms, 90ms, 180ms` for `Fade`: verifying distinct mid-transition frames, unchanged hour-tile pixel equality during minute-only ticks, and bit-for-bit equality between settled (`>= 280ms` / `>= 180ms` / `Instant`) and static `current` frames. |
| Uniform brightness dimming & pure `#000000` OLED invariant | Integration tests in `tests/renderer_integration.rs` comparing rendered luminance at `brightness = 100, 60, 20` across all 3 skins: verifying monotonic luminance reduction toward `#000000` and confirming `Classic Dark` outer canvas pixels remain strictly `[0, 0, 0, 255]` at every brightness level. |
| Visual preview PNG export & inspection | Run `cargo run -p plokplok-render --example render_preview` and visually inspect generated PNGs under `target/previews/` with `read_file`. |
| Full workspace verification gate | Run `atool verify P2-S1 --json` (`cargo test --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace --all-targets`, `cargo build --workspace`) with zero errors and zero warnings. |
