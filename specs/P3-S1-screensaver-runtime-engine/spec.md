---
artifact: spec
status: approved
version: 2
updated_at: '2026-12-28T04:11:11Z'
upstream_hashes:
  project_context: 705b3c337820bd253650c309d12f93022b0499e3d272978c94fe56841cea9f7c
  design: 34f4b2cfdb63e3fa9758247347aa5909a238792d65da98c13c007830defadd1b
---

# Specification: P3-S1 — Cross-Platform `winit` + `softbuffer` Screensaver Engine & Smart Sleep Loop

## 1. Traceability
- **Roadmap Phase:** `PHASE-3` (Cross-Platform Screensaver Runtime & Native OS Integration)
- **Specification ID:** `P3-S1` (`screensaver-runtime-engine`)
- **Depends On:** `P2-S2` (`IMPLEMENTED` — all 6 skins, `ClockRenderer`, `RenderSurface`, `RenderFrame`)
- **Project Context References:**
  - Section 4.2 (End-to-End User Workflow & Screensaver Runtime Behavior)
  - Section 5 (Technology Stack & Architectural Constraints — `winit` + `softbuffer` CPU-first runtime, zero GPU/WebView requirement)
  - Section 7 (Non-Functional Requirements — minimal RAM, near-zero idle CPU, older-hardware compatibility)
- **Design System References:**
  - Section 2 (Official PlokPlok window/taskbar icon consistency)
  - Section 8 (Motion & Micro-Interactions — 280ms split-flap, 180ms crossfade, 0ms instant, 0% idle render CPU rule)
  - Section 9 (Explicit Anti-Patterns — no 60fps idle busy-loop, no watermarks/FPS counters/"Press ESC" overlays)

## 2. Objective & Scope

Build the ultra-lightweight, pure-Rust cross-platform screensaver runtime engine in `crates/plokplok-screensaver` using `winit` and `softbuffer` backed by the shared `plokplok-render` CPU renderer (`tiny-skia`), featuring multi-monitor fullscreen hosting, an idle-first sleep scheduler, a jitter-tolerant input dismissal controller, and a reusable fullscreen preview mode.

### In Scope
- Add `winit` (`0.30`) and `softbuffer` (`0.4`) to `[workspace.dependencies]` and `crates/plokplok-screensaver/Cargo.toml` (100% safe Rust, zero GPU shader/WebGL/WebView dependencies).
- **Smart Tick & Animation Scheduler (`scheduler.rs`):** Deterministic, wall-clock-aware wake-time calculator and frame-emission state machine:
  - Sleeps completely between whole-minute ticks when `show_seconds == false` (0% active render CPU while static).
  - Sleeps cleanly between whole-second ticks when `show_seconds == true`.
  - Wakes at `~60fps` (`16ms` cadence, clamped to remaining transition time) strictly during active `280ms` split-flap or `180ms` crossfade transitions, then emits the settled static frame and returns immediately to idle sleep.
  - Handles clock jumps (system sleep/resume, NTP/DST adjustment), midnight date rollovers, and minute-boundary OLED pixel-shift updates cleanly.
- **Jitter-Tolerant Input Dismissal Controller (`dismissal.rs`):** Pure, per-window-anchored dismissal state machine:
  - Ignores optical mouse micro-jitter at or below `10.0` physical pixels Euclidean distance from each window's initial cursor anchor.
  - Dismisses cleanly on mouse movement exceeding the threshold, any mouse button press, mouse wheel scroll, touch start, or key press.
  - Applies a brief configurable startup grace window (`250ms` default) to absorb launch click/cursor settle without immediate false dismissal, while always honoring `Escape` immediately.
  - Hides the OS cursor on all active screensaver windows and restores cursor visibility on clean exit.
- **Multi-Monitor Borderless Fullscreen Host (`runtime.rs`):**
  - Enumerates all connected monitors and assigns `MonitorRole::Clock` vs. `MonitorRole::Blank` via a deterministic, unit-testable `plan_monitors` planner.
  - Supports `MonitorMode::AllDisplays` (clock rendered independently on every monitor, adapting naturally to mixed resolutions and landscape/portrait orientations) and `MonitorMode::PrimaryOnly` (clock on primary display; secondary displays filled once with solid `#000000` and never periodically redrawn).
  - Creates borderless fullscreen, undecorated, always-on-top windows displaying the official PlokPlok window icon (from `plokplok_render::brand::render_icon_pixmap`) with zero overlay text, watermarks, or nag banners.
  - Presents CPU-rendered `RenderSurface` frames through `softbuffer::Surface<Arc<Window>, Arc<Window>>` via `RenderSurface::copy_xrgb_u32` (reusing per-window `RenderSurface` with zero reallocation unless resized).
- **Reusable Fullscreen Preview API & Lean CLI (`lib.rs`, `cli.rs`, `main.rs`):**
  - Public library entrypoints `run_screensaver(options)` and `run_fullscreen_preview(config)` returning `Result<ScreensaverExitReason, RuntimeError>` without modifying `config.toml` or OS screensaver settings.
  - Zero-dependency CLI parser in `crates/plokplok-screensaver` supporting default launch (loads `config.toml`), `--preview`, `--config <path>` (read-only preview config override for `plokplok-gui`), and live flag overrides (`--skin`, `--12h`/`--24h`, `--seconds`/`--no-seconds`, `--date`/`--no-date`, `--scale`, `--brightness`, `--transition`, `--monitors`, `--oled-shift`/`--no-oled-shift`, `--help`, `--version`).

### Out of Scope
- Windows `.scr` CLI flags (`/s`, `/c`, `/p <HWND>`), child-HWND preview embedding, Win32 PE icon `build.rs`, and Windows Screen Saver Registry/SPI registration (covered in `P3-S2`).
- macOS `objc2` `ScreenSaverView` `.saver` bundle and Linux idle-daemon (`xscreensaver`/`swayidle`/`hypridle`/`.desktop`) integration helpers (covered in `P3-S3`).
- Compact `iced` management GUI (covered in `P4-S1` and `P4-S2`).
- OS power-management sleep-inhibition or lock-screen authentication overrides (delegated to the OS).

## 3. Functional Requirements

1. **Idle-First Smart Tick & Animation Scheduler (`scheduler.rs`):**
   - Must expose pure deterministic helpers decoupled from `std::time::Instant` / `Local::now()` so all timing boundaries are verified by unit tests:
     - `ANIMATION_FRAME_INTERVAL_MS: u32 = 16` (`~60fps`).
     - `duration_until_next_second(dt: ClockDateTime) -> Duration` returning `(1000 - dt.millisecond.min(999))` ms (`1..=1000` ms).
     - `duration_until_next_minute(dt: ClockDateTime) -> Duration` returning `((60 - dt.second.min(59)) * 1000 - dt.millisecond.min(999))` ms (`1..=60_000` ms).
   - Must manage a `TickScheduler` initialized with an `AppConfig`:
     - On first `poll(dt, now_ms)`: emits `Some(RenderFrame::static_frame(...))`, `needs_redraw = true`, and computes `next_wake` to the next second (`show_seconds == true`) or next minute (`show_seconds == false`).
     - On subsequent `poll(dt, now_ms)`:
       - Detects visible changes whenever `ChangedFields::between(&current, &next).any()`, `current.date_text != next.date_text`, or `current.pixel_shift != next.pixel_shift`.
       - When a visible change occurs: rotates `previous = current`, `current = next`, records `transition_started_at = now_ms`, evaluates `ClockTransition::evaluate(&previous, &current, effective_mode, 0)`, and returns `needs_redraw = true`.
       - While an animation transition is active (`transition.is_active()`): emits `RenderFrame::animated(...)` at each poll, with `next_wake = Duration::from_millis(min(16, transition.remaining_ms()).max(1))`.
       - Once `elapsed_ms >= duration_ms`: settles `previous = current`, clears the active transition, emits one final static `RenderFrame` (`needs_redraw = true`) guaranteeing bit-for-bit settled visuals, and schedules `next_wake` to the next whole second or minute boundary.
       - When idle and no visible clock field, date, or OLED shift has changed (e.g., spurious OS wakeup or early timer return): returns `needs_redraw = false` (performing zero rendering) and the exact remaining `next_wake` duration.
     - Automatically honors `config.skin_id.effective_transition(config.transition_mode)` (e.g., `MidnightOled` degrades `Flip` to `180ms` `Fade`; `Instant` settles immediately in `0ms` with zero animation frames).

2. **Jitter-Tolerant Input Dismissal Controller (`dismissal.rs`):**
   - Must expose `DEFAULT_JITTER_THRESHOLD_PX: f64 = 10.0` and `DEFAULT_STARTUP_GRACE: Duration = Duration::from_millis(250)`.
   - Must track initial cursor anchor `(f64, f64)` independently per window key (`u64`) so multi-monitor window coordinate spaces never produce spurious cross-monitor jumps.
   - Behavior rules:
     - First `on_cursor_moved(window_key, x, y, elapsed_since_start)` for a window records the anchor and returns `DismissalDecision::StayActive`.
     - During `elapsed_since_start < startup_grace`, `on_cursor_moved` updates the anchor and returns `StayActive`; mouse clicks/scrolls/non-Escape keys during `startup_grace` are ignored to avoid instant dismissal from launch gestures, while `on_key_press(is_escape: true, ...)` ALWAYS returns `Dismiss(DismissalReason::KeyPress)` immediately.
     - After `startup_grace`, `on_cursor_moved` computes Euclidean distance `hypot(x - anchor_x, y - anchor_y)`:
       - `<= jitter_threshold_px` → `StayActive`.
       - `> jitter_threshold_px` → `Dismiss(DismissalReason::MouseMoved)`.
     - After `startup_grace`, any `on_mouse_button_press`, non-zero `on_mouse_wheel`, `on_touch_start`, or `on_key_press` returns `Dismiss(...)` with the corresponding `DismissalReason`.
     - Key releases and mouse button releases never trigger dismissal.

3. **Multi-Monitor Planning & Fullscreen Window Hosting (`runtime.rs`):**
   - Pure `plan_monitors(monitor_count: usize, primary_index: Option<usize>, mode: MonitorMode) -> Vec<MonitorRole>`:
     - `MonitorMode::AllDisplays` → all monitors assigned `MonitorRole::Clock`.
     - `MonitorMode::PrimaryOnly` → `primary_index.filter(|&i| i < monitor_count).unwrap_or(0)` assigned `MonitorRole::Clock`; all other monitors assigned `MonitorRole::Blank`.
     - When `monitor_count == 0` → returns empty `Vec` (host falls back to a single `Fullscreen::Borderless(None)` window with `MonitorRole::Clock`).
   - Fullscreen window lifecycle:
     - Uses `winit::event_loop::ControlFlow::WaitUntil(next_wake_instant)` driven directly by `TickScheduler::poll` — never `ControlFlow::Poll`.
     - Creates undecorated, always-on-top, borderless fullscreen windows with cursor hidden (`set_cursor_visible(false)`) and official 64×64 PlokPlok icon attached.
     - Allocates `softbuffer::Context` + `softbuffer::Surface<Arc<Window>, Arc<Window>>` in 100% safe Rust.
     - `MonitorRole::Clock` windows maintain a reusable `RenderSurface` resized only on physical dimension changes, render the active `RenderFrame` via `ClockRenderer::render`, copy packed `0x00RRGGBB` pixels via `copy_xrgb_u32`, and present.
     - `MonitorRole::Blank` windows fill the `softbuffer` buffer with `0x0000_0000` (`#000000`) strictly on initial draw and resize (zero `RenderSurface` allocation, zero tick redraws).
     - Handles zero-sized (`0x0`) minimized/occluded resize events gracefully without panicking or allocating.
     - Displays zero overlay banners, watermarks, or instructional text over the running clock.
     - On dismissal, close request, or optional `max_duration` expiry: restores cursor visibility on all windows, clears/drops surfaces cleanly, exits the event loop, and returns `Ok(ScreensaverExitReason)`.

4. **Reusable Preview API & CLI (`lib.rs`, `cli.rs`, `main.rs`):**
   - `run_screensaver(options: ScreensaverOptions) -> Result<ScreensaverExitReason, RuntimeError>` executes the fullscreen runtime using `options.config.sanitized()` without mutating persisted `config.toml` or OS screensaver settings.
   - `run_fullscreen_preview(config: AppConfig) -> Result<ScreensaverExitReason, RuntimeError>` launches immediately in `ScreensaverMode::Preview` with default jitter threshold and startup grace, returning cleanly to the caller upon dismissal.
   - CLI parser `parse_cli_args<I, S>(args: I) -> Result<CliAction, CliError>` supports:
     - `--preview`
     - `--config <path>` (loads TOML from explicit path without mutating user config)
     - `--skin <slug>` (`classic_dark`, `light_edition`, `midnight_oled`, `warm_paper`, `retro_amber`, `swiss_analog`)
     - `--12h`, `--24h`
     - `--seconds`, `--no-seconds`
     - `--date`, `--no-date`
     - `--scale <u8>` (clamped to `50..=125` via `AppConfig::sanitized()`)
     - `--brightness <u8>` (clamped to `20..=100` via `AppConfig::sanitized()`)
     - `--transition <flip|fade|instant>`
     - `--monitors <all|primary>`
     - `--oled-shift`, `--no-oled-shift`
     - `-h` / `--help` and `-V` / `--version`
   - Invalid flags or values return structured `CliError` and exit with non-zero status + concise message (no panic).

## 4. Data & Interface Contracts

### Workspace Dependency Additions (`Cargo.toml` & `crates/plokplok-screensaver/Cargo.toml`)
- `winit = "0.30"` (standard cross-platform native event loop & fullscreen windowing)
- `softbuffer = "0.4"` (CPU software framebuffer presentation matching `RenderSurface::copy_xrgb_u32`)

### Public Types Exported by `plokplok-screensaver` (`src/lib.rs`)
- `scheduler`:
  - `ANIMATION_FRAME_INTERVAL_MS: u32` (`16`)
  - `duration_until_next_second(dt: ClockDateTime) -> Duration`
  - `duration_until_next_minute(dt: ClockDateTime) -> Duration`
  - `ScheduleStep { pub frame: Option<RenderFrame>, pub next_wake: Duration, pub needs_redraw: bool, pub is_animating: bool }`
  - `TickScheduler` (`new(config: AppConfig)`, `poll(&mut self, dt: ClockDateTime, now_ms: u64) -> ScheduleStep`, `current_frame(&self) -> Option<&RenderFrame>`, `config(&self) -> &AppConfig`)
- `dismissal`:
  - `DEFAULT_JITTER_THRESHOLD_PX: f64` (`10.0`)
  - `DEFAULT_STARTUP_GRACE: Duration` (`250ms`)
  - `DismissalConfig { pub jitter_threshold_px: f64, pub startup_grace: Duration }`
  - `DismissalReason` (`KeyPress`, `MouseClick`, `MouseMoved`, `MouseWheel`, `Touch`)
  - `DismissalDecision` (`StayActive`, `Dismiss(DismissalReason)`)
  - `DismissalController` (`new(config: DismissalConfig)`, `on_cursor_moved(...)`, `on_mouse_button_press(...)`, `on_mouse_wheel(...)`, `on_touch_start(...)`, `on_key_press(...)`)
- `runtime`:
  - `MonitorRole` (`Clock`, `Blank`)
  - `ScreensaverMode` (`Normal`, `Preview`)
  - `ScreensaverOptions { pub config: AppConfig, pub mode: ScreensaverMode, pub dismissal: DismissalConfig, pub max_duration: Option<Duration> }`
  - `ScreensaverExitReason` (`Dismissed(DismissalReason)`, `WindowClosed`, `TimeoutReached`)
  - `RuntimeError` (`EventLoopCreation(String)`, `EventLoopRun(String)`, `WindowCreation(String)`, `SurfaceCreation(String)`, `Render(RenderError)`)
  - `plan_monitors(monitor_count: usize, primary_index: Option<usize>, mode: MonitorMode) -> Vec<MonitorRole>`
  - `run_screensaver(options: ScreensaverOptions) -> Result<ScreensaverExitReason, RuntimeError>`
  - `run_fullscreen_preview(config: AppConfig) -> Result<ScreensaverExitReason, RuntimeError>`
- `cli`:
  - `CliOverrides`, `CliRunOptions`, `CliAction` (`Run(CliRunOptions)`, `ShowHelp`, `ShowVersion`), `CliError`
  - `parse_cli_args`, `resolve_run_config`, `help_text`

## 5. Edge Cases, Error Handling & Security

- **Zero-Size Window / Surface Resize:** Ignore `0`-width or `0`-height `Resized` / `RedrawRequested` events cleanly without invoking `NonZeroU32::new(...).unwrap()` or `RenderSurface::resize(0, _)`.
- **Single-Monitor & Headless Monitor Enumeration:** If `available_monitors()` yields 0 entries, fall back to a single `Fullscreen::Borderless(None)` clock window. If `primary_monitor()` is `None` in `PrimaryOnly` mode, promote monitor index `0` to `MonitorRole::Clock`.
- **Early / Spurious OS Timer Wakeups:** If `winit`'s `WaitUntil` wakes slightly before the wall-clock boundary, `TickScheduler::poll` sees no visible change, sets `needs_redraw = false`, avoids re-rendering, and returns the exact remaining delay.
- **System Sleep/Resume & Clock Rollback:** If wall clock jumps forward or backward across hours/days, `ChangedFields::between` detects the delta cleanly; monotonic `Instant` drives transition elapsed time so negative wall-clock jumps never freeze or panic animation math.
- **Multi-Monitor Mixed DPI & Orientation:** Every `Clock` window renders using its own physical `inner_size()` dimensions so landscape + vertical monitors each receive native resolution-matched layouts simultaneously.
- **No Unintended State Mutation:** Neither `run_screensaver`, `run_fullscreen_preview`, nor CLI preview flags ever write to `config.toml` or alter OS screensaver registration.
- **Memory & Safety Hygiene:** 100% safe Rust (`unsafe_hits == 0`), zero `unwrap()` on fallible OS/windowing/surface calls, explicit `RuntimeError` propagation, and clean dropping of `softbuffer::Surface` and `winit::window::Window` before returning.

## 6. Acceptance Criteria

- [ ] `winit` (`0.30`) and `softbuffer` (`0.4`) are configured cleanly in the Cargo workspace and `crates/plokplok-screensaver`, compiling with zero warnings and zero `unsafe` blocks.
- [ ] Smart scheduler unit tests verify exact next-wake durations for minute-idle (`show_seconds == false`), second-idle (`show_seconds == true`), active `280ms` flip / `180ms` fade animation windows (`<= 16ms` clamped to `remaining_ms`), instant mode (`0ms`), spurious wakeup no-redraw behavior, midnight date changes, OLED pixel-shift minute updates, and wall-clock jumps.
- [ ] Dismissal controller unit tests verify per-window cursor anchoring, startup grace behavior (with immediate `Escape` bypass), ignoring sub-threshold (`<= 10px`) optical mouse jitter, and triggering clean dismissal on `> 10px` movement, mouse click, scroll wheel, touch, or keypress (ignoring releases).
- [ ] Multi-monitor planner unit tests verify `MonitorMode::AllDisplays`, `MonitorMode::PrimaryOnly` (primary clock + secondary blank), missing primary fallback, and zero-monitor fallback.
- [ ] CLI parser unit tests verify default launch, `--preview`, `--config <path>`, all override flags (`--skin`, `--12h`/`--24h`, `--seconds`, `--date`, `--scale`, `--brightness`, `--transition`, `--monitors`, `--oled-shift`), `--help`/`--version`, and structured error handling for invalid inputs.
- [ ] Reusable `run_screensaver` and `run_fullscreen_preview` APIs and the `plokplok-screensaver` binary launch fullscreen borderless windows with hidden cursor, official PlokPlok window icon, zero overlay clutter, and exit cleanly without panics, leaked windows, or mutations to `config.toml`.
- [ ] `atool verify P3-S1 --json` (`cargo test --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace`, `cargo build --workspace`) passes with zero errors and zero warnings.

## 7. Open Questions & Ambiguities

None — all ambiguities resolved.
