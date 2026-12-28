---
artifact: fix
status: approved
version: 2
updated_at: '2026-12-28T05:28:57Z'
upstream_hashes:
  project_context: 705b3c337820bd253650c309d12f93022b0499e3d272978c94fe56841cea9f7c
  design: 34f4b2cfdb63e3fa9758247347aa5909a238792d65da98c13c007830defadd1b
---

# Bug Fix: FIX-001 — Smooth Realistic Clock Animations and Eliminate Flicker/Trails

## 1. Traceability & Context Links
- **Fix ID:** `FIX-001`
- **Related Spec / Feature:** `P2-S1` (`tiny-skia-renderer-and-flip-skins`), `P2-S2` (`additional-clock-skins`), `P3-S1` (`screensaver-runtime-engine`), `P4-S1` (`iced-management-gui`)
- **Affected Invariants:**
  - `docs/context/project-context.md` §4.1 (Clock Screensaver & Variants), §4.2 (Smooth 2.5D split-flap animation), §4.3 (Live embedded & fullscreen preview), §7 (Performance & visual craft)
  - `docs/design/design-system.md` §5.2 (Screensaver Proportional Layout), §8 (Motion & Micro-Interactions — 280ms 2.5D split-flap, 180ms crossfade, 0% idle render CPU between ticks), §9 (Anti-Patterns)

## 2. Verbatim Raw Bug Report
> `smooth na ung GUI saa build version pero ung animation sa swiss clock saka dun sa ibang variants is hindi smooth may flickering sya tolerable naman pero hindi maganda dapat smooth and realistic talaga paki fix ito`
> *(Preceding context from user test session: `saka ung second arms sa swiss clock is nag bubug may naiiwan na trails`.)*

## 3. Symptom & Reproduction
- **Observed Behavior:**
  1. **Swiss Analog (`swiss_analog`):** With `Show Seconds` enabled in `Flip` (default) or `Fade` mode, every second tick shows a faint/ghosting duplicate red second hand trailing behind the new second hand for `180ms` instead of a single crisp mechanical hand sweep/step.
  2. **Split-Flap Skins (`classic_dark`, `light_edition`, `warm_paper`):** During each `280ms` flip, tiles exhibit a visible brightness pop/flicker right at the `140ms` midpoint, a subtle 1px alignment snap/jitter when entering and leaving animation, and stuttery frame pacing during fullscreen/embedded transitions.
  3. **Midnight OLED & Retro Amber (`midnight_oled`, `retro_amber`):** `180ms` transitions feel abrupt/choppy due to linear opacity stepping and per-frame full-surface heap allocations (`8.3 MB/frame` at 1080p, `33 MB/frame` at 4K).
  4. **Embedded GUI Preview (`plokplok-gui`):** Second ticks in the live preview start up to `250ms` late and stutter because the timer subscription tears down and recreates between `250ms` and `16ms` on every tick, plus renders a visually redundant `0ms` duplicate frame on rollover.
- **Expected Behavior:**
  1. **Swiss Analog:** A single razor-sharp red lollipop second hand sweeps/steps smoothly along the shortest clockwise arc (`354° → 0°` wraps `+6°` cleanly) with realistic mechanical ease-out and **zero** ghosting or double-hand trails.
  2. **Split-Flap Skins:** Realistic, fluid `280ms` 2.5D split-flap fold/unfold with continuous cast-shadow decay across the `140ms` midpoint (zero brightness pop), crisp integer-aligned tile bounds & even heights (zero 1px snap jitter or midline seam), clean single hinge rendering (no squashed double-hinge pulse), and cached/reused offscreen buffers for rock-solid 60 FPS even in 4K fullscreen.
  3. **Midnight OLED & Retro Amber:** Smoothly eased (`smoothstep`) `180ms` crossfade using a reusable scratch `Pixmap` on `RenderSurface` (zero per-frame full-screen heap allocation).
  4. **Embedded GUI Preview & Fullscreen Runtime:** Crisp, evenly paced ~60 FPS animations with near-zero tick-start latency and zero timer-stream teardown churn, while preserving **zero idle render CPU** when static (`show_seconds: false` or between ticks).
- **Reproduction Steps:**
  1. Run `cargo run --release -p plokplok-gui`.
  2. Enable **Show Seconds** and keep **Transition = Flip** (or **Fade**).
  3. Select **Swiss Analog** and observe the red second hand leaving ghost trails every second.
  4. Switch through **Classic Dark**, **Light Edition**, **Warm Paper**, **Midnight OLED**, and **Retro Amber** (and test **Fullscreen Preview**) and observe the midpoint brightness flicker, subtle 1px card snap, and uneven frame cadence.

## 4. Root Cause Analysis
1. **Swiss Analog Ghost Trails (`crates/plokplok-render/src/skins/swiss_analog.rs` lines 30–36, `crates/plokplok-render/src/skins/mod.rs` lines 96–127):**
   - `SwissAnalogSkin::render` calls `render_with_crossfade`, which draws the full dial with the old second hand onto `surface`, allocates a brand-new full-screen `Pixmap`, draws the full dial with the new second hand, and alpha-blends the two frames together for `180ms`. This literally double-exposes two red second hands on every tick and doubles rendering cost.
2. **Split-Flap Midpoint Brightness Flicker, Sub-Pixel Jitter & Per-Frame Allocations (`crates/plokplok-render/src/skins/split_flap.rs` lines 366–556, `crates/plokplok-render/src/layout.rs`):**
   - **Midpoint brightness pop:** `FlipTopFolding` darkens the lower half with `draw_hinge_cast_shadow` up to `fold_cast_shadow_alpha` at `139ms`, while `FlipBottomUnfolding` omits the cast shadow completely at `140ms`, causing an instantaneous bright flash on the lower half at the exact midpoint of every flip.
   - **1px start/end alignment snap & midline seam:** `draw_static_tile` draws directly at fractional `(rect.x, rect.y)` while `draw_animated_tile` draws into a local `Pixmap` at `(0.0, 0.0)` and blits onto `dst` using `PixmapPaint::default()` (`FilterQuality::Nearest`), snapping up to ±0.5px at animation start/end. Fractional `half_h` also creates a subtle sub-pixel midline gap, and drawing `draw_hinge_seam` inside both `old_tile`/`new_tile` and again on `composed` squashes a duplicate hinge band during folding.
   - **Allocation churn:** `draw_animated_tile` allocates up to 4 `Pixmap`s + 3 `Mask`s and re-rasterizes identical `old_tile`/`new_tile` faces from scratch on every single `16ms` frame during a `280ms` flip.
3. **Full-Screen Crossfade Allocation Churn & Linear Stepping (`crates/plokplok-render/src/skins/mod.rs` lines 96–127, `crates/plokplok-render/src/surface.rs`):**
   - `render_with_crossfade` calls `Pixmap::new(surface.width(), surface.height())` on every animation frame (allocating & zeroing `8.3 MB`–`33 MB` per frame at 1080p/4K) and applies un-eased linear `opacity`.
4. **GUI Preview Timer Teardown & `250ms` Tick Detection Latency (`crates/plokplok-gui/src/app.rs` lines 42–46, 219–245):**
   - `IDLE_POLL_MS = 250` delays detection of every second rollover by up to `250ms`.
   - Switching `iced::time::every(interval)` between `250ms` and `16ms` on every `is_animating` flip changes the subscription's hash identity in `iced 0.13`, tearing down and recreating the async timer stream twice per second and causing visible frame-pacing jitter.

## 5. Surgical Fix Plan & Scope Boundaries
### In Scope (Files & Changes)
- **`crates/plokplok-render/src/surface.rs`:**
  - Add reusable scratch buffer / tile-cache storage inside `RenderSurface` (allocated lazily only when animated frames render, resized only when dimensions change, zero allocations on static frames and zero per-frame allocations during active animations).
- **`crates/plokplok-render/src/skins/swiss_analog.rs`:**
  - Replace `render_with_crossfade` with true **shortest-clockwise angular hand interpolation** (`interpolate_clockwise_angle_deg(prev_deg, curr_deg, eased)`) driven by a crisp mechanical ease-out curve (snappy departure with clean settle, zero overshoot glitches) in a **single draw pass**.
  - Guarantee that at every mid-transition instant (`0 < opacity < 1`), only a single red lollipop second hand is rendered (zero ghost/double-hand trail) and zero intermediate full-screen `Pixmap` is allocated.
- **`crates/plokplok-render/src/layout.rs` & `crates/plokplok-render/src/skins/split_flap.rs`:**
  - Snap split-flap tile rectangles (`x`, `y`, `width`, even `height`) to crisp integer pixel coordinates so `half_h` lands on an exact integer pixel row and static (`Idle`) vs. animated frames align **pixel-for-pixel** with zero 1px snap jitter.
  - Omit the hinge seam from the pre-rendered folding flaps and draw the crisp hinge seam once cleanly on top of the composed tile (preventing squashed double-hinge flicker).
  - Continue and smoothly decay the lower-half cast shadow across the `140ms` midpoint into `FlipBottomUnfolding` (`(1.0 - eased)`) and add a subtle physical underside highlight/bevel rim along the leading flap edge so the 2.5D mechanical flip is smooth and realistic with zero midpoint brightness pop.
  - Reuse scratch `Pixmap`s / cached `old_tile` & `new_tile` faces on `RenderSurface` during a flip so animation frames perform zero per-frame `Pixmap` allocations.
- **`crates/plokplok-render/src/skins/mod.rs`:**
  - Update `render_with_crossfade` (used by `MidnightOled` and `RetroAmber`) to apply smooth ease-in-out (`smoothstep`: `t * t * (3.0 - 2.0 * t)`, preserving `0.5` at midpoint) and reuse `RenderSurface`'s scratch `Pixmap` instead of allocating a full-screen `Pixmap` per frame.
- **`crates/plokplok-gui/src/app.rs`:**
  - Eliminate timer-stream teardown jitter and `250ms` second-rollover lag: keep a single steady `16ms` (vsync/60fps) poll while `show_seconds` is enabled or `is_animating` is true (remember `EmbeddedPreview::poll` executes zero rendering work when unchanged!), and use a calm `50ms` idle poll only when `show_seconds == false` and static (preserving near-zero idle CPU while ensuring minute rollovers start within ≤50ms).

### Out of Scope
- No breaking changes to `plokplok-core` public structs, `config.toml` schema, `ClockTransition` linear `opacity` contract, or `docs/design/tokens.json` palette hex values.
- No changes to `plokplok-screensaver` OS integration (`windows_os`, `macos_os`, `linux_os`), `plokplok-macos-saver`, or `P4-S2` persistence bridge.
- No new external crate dependencies; `#![forbid(unsafe_code)]` preserved in `plokplok-render` and `plokplok-gui`.

## 6. Regression Test Plan & Verification Criteria
- [ ] **Swiss Analog Zero-Trail Regression Test (`crates/plokplok-render/src/skins/swiss_analog.rs` / `tests/renderer_integration.rs`):** Verify that at mid-transition (`elapsed = 45ms, 90ms, 135ms`), `SwissAnalogSkin` renders a single crisp red second hand at the smoothly interpolated clockwise angle (including `59s → 0s` wrap across `354° → 0°`), with **zero** red ghost pixels remaining at the previous second's angle (`~30°` separation check / exact previous-tip pixel check) and bit-for-bit static equivalence once settled.
- [ ] **Split-Flap Smoothness, Zero Midpoint Flash & Pixel Alignment Regression Test (`crates/plokplok-render/src/skins/split_flap.rs` / `tests/renderer_integration.rs`):** Verify that split-flap tile bounds are integer-aligned with even height, that the `139ms → 141ms` midpoint transition across `FlipTopFolding` → `FlipBottomUnfolding` has continuous lower-half luminance (no sudden brightness pop/flicker), and that `eased = 0.0` / settled frames align cleanly with static renders.
- [ ] **Crossfade Easing & Zero-Allocation Scratch Reuse Test (`crates/plokplok-render/src/surface.rs` & `tests/renderer_integration.rs`):** Verify `RenderSurface` reuses its scratch buffer across consecutive crossfade frames without reallocating and `MidnightOled` preserves pure `#000000` background throughout crossfade frames.
- [ ] **GUI Preview Cadence Subscription Test (`crates/plokplok-gui/src/app.rs` / `tests/gui_contract.rs`):** Verify the preview polling interval helper stays constant (`16ms`) throughout `show_seconds = true` (preventing timer teardown/recreation jitter on every second tick) and drops to calm idle polling when `show_seconds = false && !is_animating`.
- [ ] Existing workspace verification gate (`atool verify FIX-001 --json`: `cargo test --workspace`, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check`, `cargo build`) passes with zero warnings and zero regressions.

## 7. Open Questions & Ambiguities
None — all ambiguities resolved.
