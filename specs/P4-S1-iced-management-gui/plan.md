# Implementation Plan: P4-S1 — Compact iced Management Window, Embedded Live Preview & Skin Picker

## 1. Technical Approach

### Pure-Rust CPU-First `iced 0.13` Architecture
- **Crate & Feature Selection:** Add `iced = { version = "0.13", default-features = false, features = ["tiny-skia", "image-without-codecs", "fira-sans", "smol"] }` to `[workspace.dependencies]` and consume it in `crates/plokplok-gui`.
  - **MSRV Compliance:** `iced 0.13.1` requires Rust `1.80`, cleanly honoring our workspace `rust-version = "1.85"` (whereas `iced 0.14` requires `1.88`).
  - **Zero GPU / WebView Overhead:** Disabling default features omits `wgpu` completely, keeping the GUI purely CPU-rendered on `tiny-skia` for older hardware compatibility and fast builds. `image-without-codecs` enables `iced::widget::image::Handle::from_rgba` without pulling image decoder crates; `smol` provides lightweight timer and async task execution; `fira-sans` guarantees crisp fallback UI typography even on minimal Linux desktops.
  - **100% Safe Rust:** Enforce `#![forbid(unsafe_code)]` in `crates/plokplok-gui/src/lib.rs`.

### Clean Headless-Testable Separation of Concerns
- **`theme.rs` (Horological Minimalism Tokens & Widget Styles):**
  - Encodes exact Dark (`ui.dark`) and Light (`ui.light`) RGB palettes from `docs/design/tokens.json` in `UiPalette`.
  - Provides cohesive `iced` styling helpers matching Design System Sections 3.1, 5.1, 5.3, and 6: `8px` control radii, `12px` card/preview radii, `1px` subtle borders, `2px` warm amber (`accent.primary`) active skin rings, pill segmented tracks (`3px` inner padding, zero height jump), uniform `36px` button heights, and crisp Dark/Light parity.
- **`preview.rs` (Live Embedded Preview & Cached Swatches):**
  - Wraps `plokplok_screensaver::TickScheduler` + a single reusable `RenderSurface` (`480 × 270 px`, 16:9) + a single pre-allocated straight-RGBA8 `Vec<u8>` buffer (`480 * 270 * 4` bytes) so steady-state ticking performs zero per-frame allocations.
  - Exposes `update_config(config, now, now_ms)` for immediate synchronous re-rendering when any skin or customization control changes, and `poll(now, now_ms) -> Option<PreviewTick>` which only re-renders pixels when `TickScheduler` reports `needs_redraw` (idle between ticks, `~60fps` strictly inside active `280ms` flip / `180ms` fade windows).
  - Pre-renders all 6 skin swatches once at startup via `plokplok_render::render_skin_swatch(skin_id, 160, 90)`.
- **`launcher.rs` (Non-Destructive Fullscreen Preview Child Process):**
  - Launching fullscreen preview spawns the sibling/installed `plokplok-screensaver` binary as a child process with `--preview` and explicit CLI overrides (`--skin`, `--12h`/`--24h`, `--seconds`/`--no-seconds`, `--date`/`--no-date`, `--scale`, `--brightness`, `--transition`, `--monitors`, `--oled-shift`/`--no-oled-shift`).
  - Avoids creating a second `winit::EventLoop` inside the `iced` process (which would panic), uses direct `std::process::Command` without shell interpolation, and never writes to `config.toml`.
  - Monitors child exit on a background blocking worker task (`iced::Task::perform` / `std::thread::spawn` channel or `smol::unblock`) so the GUI remains responsive, blocks duplicate concurrent preview launches, and resets cleanly when the user dismisses the fullscreen screensaver.
- **`state.rs` (Pure Reducer, Dirty Tracking & Shortcuts):**
  - Centralizes `AppState`, `Message`, `StateEffect`, `OsScreensaverBadge`, `InlineNotice`, `SkinNavDirection`, and `map_keyboard_shortcut` with zero dependency on a live windowing backend.
  - Loads initial `AppConfig` read-only via `plokplok_core::load_config().config` into both `saved_config` and `draft_config`.
  - Exposes `is_dirty(&self) -> bool`, in-memory `ResetChanges`, `3 × 2` skin arrow-key traversal, global shortcuts (`Ctrl/Cmd+S`, `P`/`Space`/`F11`, `Esc`), and clean `StateEffect::SaveAndApply` / `StateEffect::OpenOsSettings` seams for `P4-S2`.
- **`app.rs` (Compact `700 × 470 px` 3-Zone `iced::application` View):**
  - Window settings: `size: (700.0, 470.0)`, `min_size: (620.0, 440.0)`, `max_size: (920.0, 620.0)`, `resizable: true`, title `"PlokPlok"`, official icon via `iced::window::icon::from_rgba(render_app_icon_rgba8(64), 64, 64)`.
  - **Zone 1 — Header (`44px`):** `24 × 24` PlokPlok tile mark + `"PlokPlok"` title left; status pill (`Active` / `Not Set`) + Light/Dark theme toggle right.
  - **Zone 2 — Main 2-Column Workspace (`16px` padding, `16px` gap, `FillPortion(58)` Left Stage / `FillPortion(42)` Right Controls Rail):**
    - Left Stage: 16:9 live embedded preview card with integrated bottom bar / `Fullscreen Preview` action button + `3 × 2` skin swatch card grid (`Classic Dark`, `Light Edition`, `Midnight OLED`, `Warm Paper`, `Retro Amber`, `Swiss Analog` with full accessible names).
    - Right Controls Rail: Compact, non-scrolling vertical stack for all 8 controls in 3 clear groups (`Time & Display`, `Appearance`, `Displays & Screen Care`).
  - **Zone 3 — Anchored Footer (`52px`, top hairline border):** Unsaved dot + `Reset` left; `Open OS Settings` + `Save & Apply` right (uniform `36px` button heights; disabled when `!is_dirty()`).

### Plain Business Language Guardrail
- Every visible label, button, status pill, and error notice uses clear non-technical wording (`"Time Format"`, `"12-Hour"`, `"24-Hour"`, `"Show Seconds"`, `"Show Date"`, `"Clock Size"`, `"Brightness"`, `"Transition"`, `"Flip"`, `"Fade"`, `"Instant"`, `"Monitors"`, `"All Displays"`, `"Primary Only"`, `"OLED Pixel Shift"`, `"Fullscreen Preview"`, `"Reset"`, `"Open OS Settings"`, `"Save & Apply"`, `"Active"`, `"Not Set"`). Internal implementation terms (`tiny-skia`, `TOML`, `winit`, `HWND`, `objc2`, `softbuffer`) are strictly prohibited in UI copy.

## 2. Planned File Changes

### Create
- `crates/plokplok-gui/src/theme.rs` — `UiThemeMode`, `UiPalette` (15 tokens × Dark/Light), `iced::Theme` construction, and widget style helpers.
- `crates/plokplok-gui/src/preview.rs` — `EmbeddedPreview` (reusable `RenderSurface` + RGBA8 buffer + `TickScheduler`), `build_skin_swatches()`, and `local_clock_datetime()`.
- `crates/plokplok-gui/src/launcher.rs` — `build_preview_cli_args`, `resolve_screensaver_executable_candidates`, `spawn_fullscreen_preview`, and `PreviewLaunchError`.
- `crates/plokplok-gui/src/state.rs` — Pure `AppState`, `Message`, `StateEffect`, `OsScreensaverBadge`, `InlineNotice`, `SkinNavDirection`, and `map_keyboard_shortcut`.
- `crates/plokplok-gui/src/app.rs` — `iced::application` runner (`run_gui`), 3-zone view tree, adaptive timer + keyboard subscriptions, and async fullscreen preview child waiter.
- `crates/plokplok-gui/tests/gui_contract.rs` — Headless integration test suite validating all acceptance criteria without requiring a display server.

### Modify
- `Cargo.toml` — Add `iced = { version = "0.13", default-features = false, features = ["tiny-skia", "image-without-codecs", "fira-sans", "smol"] }` to `[workspace.dependencies]`.
- `crates/plokplok-gui/Cargo.toml` — Add `chrono.workspace = true` and `iced.workspace = true` dependencies.
- `crates/plokplok-gui/src/lib.rs` — Enforce `#![forbid(unsafe_code)]`, declare/export modules and public APIs, retain `gui_info()`.
- `crates/plokplok-gui/src/main.rs` — Add Windows GUI subsystem attribute for release builds and launch `plokplok_gui::run_gui()`.

## 3. Data & Migration Plan
- None (`workflow.database.enabled: false`; `P4-S1` reads existing `config.toml` read-only via `plokplok_core::load_config()` and defers persistence writes to `P4-S2`).

## 4. Verification & Test Strategy

| Acceptance Criterion | Verification Method |
|---|---|
| `iced 0.13` CPU-first (`tiny-skia`, no `wgpu`), MSRV 1.85, zero `unsafe`, zero warnings | Inspect `Cargo.toml` / `Cargo.lock` (no `wgpu`), `#![forbid(unsafe_code)]`, and run `atool verify P4-S1 --json` (`test`, `fmt --check`, `clippy -D warnings`, `check`, `build`). |
| Compact `700 × 470 px` window (`620×440`–`920×620`), `"PlokPlok"` title, official `64×64` icon, 3-zone layout without primary scrolling | Constants & window-settings unit tests verifying exact dimensions and valid `64×64` RGBA8 icon construction; layout height budget verified mathematically against `470px` (`44px` header + `52px` footer = `96px`, leaving `374px` for padded 2-column workspace). |
| Dark & Light `UiPalette` 1:1 parity with `docs/design/tokens.json` | Automated integration test in `tests/gui_contract.rs` parsing `docs/design/tokens.json` and asserting every Dark and Light RGB hex value plus window defaults match exactly. |
| Embedded live 16:9 preview + `3 × 2` skin swatch grid for all 6 skins | Unit/integration tests verifying `build_skin_swatches()` returns 6 distinct non-empty `160 × 90` RGBA8 buffers in canonical `SkinRegistry::ids()` order, and `EmbeddedPreview` produces valid `480 × 270` frames, distinct mid-flip frames during `280ms` transitions, and skips redundant redraws while idle. |
| All 8 customization controls update `draft_config` & preview immediately | Headless state & preview tests exercising `SelectSkin`, `SetTimeFormat`, `ToggleSeconds`, `ToggleDate`, `SetScale` (including clamping), `SetBrightness` (including clamping), `SetTransitionMode`, `SetMonitorMode`, and `ToggleOledPixelShift`, asserting immediate preview pixel updates and `is_dirty()` accuracy. |
| Non-destructive `Fullscreen Preview` child-process launch + concurrent launch guard | Round-trip test passing `build_preview_cli_args(&config)` into `plokplok_screensaver::parse_cli_args` across multiple config combinations, verifying `ScreensaverMode::Preview` and exact sanitized `AppConfig` equality, candidate path prioritization tests, and `preview_running` guard tests. |
| Keyboard shortcuts (`Ctrl/Cmd+S`, `P`/`Space`/`F11`, `Esc`), `3 × 2` arrow navigation, zero technical jargon | Deterministic shortcut-mapper & grid-navigation unit tests plus plain-language copy audit test checking all UI labels and error notices against a forbidden-jargon list. |
| Footer unsaved cue, `Reset`, `Open OS Settings`, `Save & Apply` seams | Headless state tests confirming `is_dirty()` is `false` initially, turns `true` on real edit, reverts to `false` on `ResetChanges` (restoring `saved_config`), and emits typed `StateEffect`s on `SaveAndApply` and `OpenOsSettings`. |
