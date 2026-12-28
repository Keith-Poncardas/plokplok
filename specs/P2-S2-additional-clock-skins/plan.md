# Implementation Plan: P2-S2 — Additional Clock Skins (`Midnight OLED`, `Retro Amber`, `Swiss Analog`) & Unified `SkinRegistry`

## 1. Technical Approach
Complete the 6-skin CPU-first 2D clock rendering engine in `crates/plokplok-render` with zero new crate dependencies and zero `unsafe` code, reusing the `RenderSurface`, `color`, `shapes`, `fonts`, and `layout` foundation built in `P2-S1`:

1. **Shared Primitives & Non-Flip Crossfade Plumbing (`shapes.rs`, `layout.rs`, `skins/mod.rs`):**
   - Extract `clamp_oled_shift(viewport, safe_bounds, cluster_w, cluster_h, pixel_shift)` in `layout.rs` so all 6 skins share identical safe-margin OLED pixel-shift clamping across desktop and compact preview viewports.
   - Add `fill_circle_solid`, `stroke_circle_solid`, `stroke_line_solid`, and rotated polygon/baton path helpers in `shapes.rs` for crisp colon dots, analog ticks, tapered hands, and the Swiss railway lollipop disc.
   - Provide a shared `render_with_crossfade` helper in `skins/mod.rs`: draws directly onto the destination surface when `TransitionPhase::Idle` (zero extra allocation, bit-for-bit static equivalence) and blends an offscreen `current` pass over `previous` via `PixmapPaint { opacity, .. }` during `TransitionPhase::Crossfade { opacity }` (handling both `Fade` and `Flip`-degraded-to-`Fade` smoothly).

2. **`Midnight OLED Minimal` (`skins/midnight_oled.rs`):**
   - Pure `#000000` canvas background (`[0, 0, 0, 255]` across all brightness levels) with zero cards, borders, or shadows.
   - Reuses bundled `FontRole::UiSans` (`Inter-SemiBold.ttf`) with strict tabular numeral cells (`draw_tabular_digits_centered`) and crisp circular colon dots.
   - Automatically switches between Landscape (`HH : MM` / `HH : MM : SS` horizontal row with top-right `AM`/`PM` badge and optional centered date caption) and Portrait (stacked `HH` / `MM` / optional `SS` rows), clamped strictly inside `6%` safe margins across `scale = 50%..=125%`.

3. **`Retro Amber Digital` (`skins/retro_amber.rs`):**
   - Pure-Rust custom vector 7-segment engine (`segment_mask_for_digit` + chamfered hexagonal `tiny_skia::Path` segments `A`–`G`) with zero extra font dependencies.
   - Renders a rounded matte dark-glass bezel (`#14100A` fill, `#231B0E` hairline rim) on `#0A0805` canvas; every digit slot renders all 7 dim ghost segments (`#2A1E0A`), a restrained 2-pass translucent amber halo (`#F59E0B`) behind active segments, and crisp lit `#FFB000` segments.
   - In `12h` single-digit hours (`"1"`–`"9"`), leaves the leading tens digit slot as unlit ghost segments (`" 9"`); in `24h`, lights both hour slots (`"00"`–`"23"`). Supports both landscape horizontal and portrait stacked layouts, optional seconds, `AM`/`PM`, date caption, uniform brightness dimming, and clamped OLED pixel shift.

4. **`Swiss Analog` (`skins/swiss_analog.rs`):**
   - Centered circular matte dial (`#161619` on `#0E0E10` canvas, `#2C2C32` outer rim), sized to `min(W, H) * 0.72 * scale_factor` and strictly clamped inside `6%` safe margins + clamped OLED pixel shift.
   - Renders 60 radial minute ticks (`#2C2C32`), 12 crisp `#F4F4F5` baton hour markers (bolder cardinal 12/3/6/9), optional recessed lower-dial date window (`#0E0E10` aperture, `#2C2C32` border, `#A1A1AA` text when `show_date == true`), optional subtle upper-dial `AM`/`PM` mark on large dials (`R >= 64px`), `#F4F4F5` horological hour & minute baton hands, and the iconic `#E11D48` Swiss railway red lollipop second hand (strictly when `snapshot.seconds_visible == true`) driven by `ClockSnapshot` hand angles.

5. **Unified `SkinRegistry` & Compact Swatch Renderer (`skins/mod.rs`, `engine.rs`, `lib.rs`):**
   - Introduce `SkinRegistry` exposing all 6 built-in skins in canonical `ALL_SKIN_IDS` order (`all()`, `ids()`, `get(SkinId)`, `by_slug(&str)`).
   - Route `ClockRenderer::skin` and `ClockRenderer::render` through `SkinRegistry::get` so all 6 `SkinId` variants render cleanly.
   - Add `render_skin_swatch(skin_id, width, height)` and `render_skin_swatch_into(surface, skin_id)` rendering a deterministic iconic `10:10` showcase (`10:10:35` for `SwissAnalog` so its signature red second hand is prominently visible in `3×2` GUI cards).

6. **Visual Preview Generator & Integration Tests (`examples/render_preview.rs`, `tests/renderer_integration.rs`):**
   - Extend `examples/render_preview.rs` to export landscape (`1920×1080`), portrait (`1080×1920`), seconds+date, and compact `160×90` thumbnail swatches for all 6 skins into `target/previews/`.
   - Expand integration and unit tests to cover all 6 skins, `SkinRegistry` ordering/parity, `Midnight OLED` strict `#000000` background pixels across brightness levels, `Retro Amber` 7-segment masks & rendering, `Swiss Analog` dial/hands/seconds/date rendering, transitions, OLED shift, and swatches.

## 2. Planned File Changes

### Create
- `crates/plokplok-render/src/skins/midnight_oled.rs` — `MidnightOledSkin` frameless pure-black OLED skin with landscape/portrait responsive layout and unit tests.
- `crates/plokplok-render/src/skins/retro_amber.rs` — `RetroAmberSkin` custom vector chamfered 7-segment display skin with ghost segments, amber halo, glass bezel, and unit tests.
- `crates/plokplok-render/src/skins/swiss_analog.rs` — `SwissAnalogSkin` matte dial, 60 ticks, 12 batons, date window, hour/minute hands, Swiss red lollipop second hand, and unit tests.

### Modify
- `crates/plokplok-render/src/shapes.rs` — Add `fill_circle_solid`, `stroke_circle_solid`, `stroke_line_solid`, and rotated baton polygon helpers.
- `crates/plokplok-render/src/layout.rs` — Expose reusable `clamp_oled_shift` helper shared across all 6 skins.
- `crates/plokplok-render/src/skins/mod.rs` — Declare `midnight_oled`, `retro_amber`, `swiss_analog`; add `render_with_crossfade` helper and unified 6-skin `SkinRegistry`.
- `crates/plokplok-render/src/engine.rs` — Wire `ClockRenderer` through `SkinRegistry::get` and add `render_skin_swatch` / `render_skin_swatch_into`.
- `crates/plokplok-render/src/lib.rs` — Re-export `MidnightOledSkin`, `RetroAmberSkin`, `SwissAnalogSkin`, `SkinRegistry`, `render_skin_swatch`, and `render_skin_swatch_into`.
- `crates/plokplok-render/examples/render_preview.rs` — Export landscape, portrait, seconds+date, and `160×90` swatch PNGs for all 6 skins into `target/previews/`.
- `crates/plokplok-render/tests/renderer_integration.rs` — Replace the temporary `P2-S1` unsupported-skin test with full 6-skin coverage (`SkinRegistry` ordering, `Midnight OLED` pure-black verification, `Retro Amber`, `Swiss Analog`, crossfade/instant transitions, dimming luminance, OLED shift, and compact swatches).

## 3. Data & Migration Plan
None — stateless CPU rendering additions within `plokplok-render` using existing `plokplok-core` contracts and bundled SIL OFL fonts.

## 4. Verification & Test Strategy
Each acceptance criterion in `specs/P2-S2-additional-clock-skins/spec.md` maps directly to automated checks:

| Acceptance Criterion | Automated Verification |
|---|---|
| `SkinRegistry` exposes all 6 skins in canonical `tokens.json` order and `ClockRenderer::render` succeeds for all 6 | Unit + integration tests checking `SkinRegistry::all()` length/order against `plokplok_core::ALL_SKIN_IDS`, `by_slug`, `get`, and rendering every `SkinId`. |
| `Midnight OLED Minimal` frameless landscape/portrait/preview + strict `#000000` pure-black background at `100%, 60%, 20%` | Integration tests rendering `1920×1080`, `1080×1920`, `400×225` with/without seconds & date, asserting margin/background pixels are strictly `[0, 0, 0, 255]` and non-black pixels are solely glyph ink. |
| `Retro Amber Digital` vector 7-segment (`0`–`9`), ghost segments, amber halo, matte bezel across landscape/portrait/preview | Unit tests verifying all 10 digit segment bitmasks (`0`–`9`) produce distinct valid paths + integration tests verifying glass bezel, warm amber luminance, and non-clipping across resolutions & options. |
| `Swiss Analog` dial, ticks/batons, hands, conditional red second hand (`show_seconds`), conditional date window (`show_date`) | Integration tests verifying red second-hand pixels appear strictly when `show_seconds = true` and disappear when `false`, date window alters lower-dial pixels when `show_date = true`, and hands move across timestamps (`00:00`, `03:30`, `10:10`). |
| Crossfade (`Flip`→`Fade` & `Fade`), `Instant`, uniform brightness dimming & clamped OLED shift across all 3 new skins | Integration tests sampling `0ms, 90ms, 180ms` transitions (distinct mid-fade + bit-for-bit settled equality), monotonic luminance reduction at `100%, 60%, 20%`, and OLED shift without border clipping. |
| Compact thumbnail swatches (`160×90`, `120×68`) for all 6 skins | Integration test rendering all 6 skins via `render_skin_swatch` and `render_skin_swatch_into`, verifying non-blank, pairwise-distinct swatches with zero errors. |
| Visual PNG previews & inspection | Run `cargo run -p plokplok-render --example render_preview` and visually inspect landscape, portrait, and swatch PNGs for the 3 new skins + 6 swatches under `target/previews/`. |
| Full workspace gate | Run `atool verify P2-S2 --json` (`test`, `lint`, `typecheck`, `build`) with zero warnings and zero errors. |
