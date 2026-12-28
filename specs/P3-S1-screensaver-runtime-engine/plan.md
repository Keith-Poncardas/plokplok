# Implementation Plan: P3-S1 — Cross-Platform `winit` + `softbuffer` Screensaver Engine & Smart Sleep Loop

## 1. Technical Approach

`P3-S1` implements the cross-platform pure-Rust screensaver runtime inside `crates/plokplok-screensaver` with clean separation between **deterministic, headless-testable domain controllers** and the **thin `winit` + `softbuffer` OS windowing host**:

1. **Zero-GPU, 100% Safe Rust Presentation Pipeline:**
   - Add `winit = "0.30"` and `softbuffer = "0.4"` to `[workspace.dependencies]` and `crates/plokplok-screensaver/Cargo.toml`.
   - Use `softbuffer::Context::new(Arc<Window>)` and `softbuffer::Surface::new(&context, Arc<Window>)` (100% safe Rust via `Arc<Window>` ownership implementing `HasDisplayHandle` + `HasWindowHandle` — zero `unsafe` blocks anywhere in `P3-S1`).
   - Add a tiny shared helper `plokplok_render::brand::render_app_icon_rgba8(size: u32) -> Vec<u8>` (returning unpremultiplied straight RGBA8 bytes for `winit::window::Icon::from_rgba` now and `iced::window::icon::from_rgba` in `P4-S1`) so `plokplok-screensaver` needs zero direct `tiny-skia` dependency.

2. **Idle-First Smart Tick & Animation Scheduler (`crates/plokplok-screensaver/src/scheduler.rs`):**
   - Pure state machine decoupled from `Local::now()` and `std::time::Instant` (accepting `dt: ClockDateTime` and monotonic `now_ms: u64`).
   - Exact boundary math:
     - `duration_until_next_second(dt)`: `(1000 - dt.millisecond.min(999))` ms (`1..=1000` ms).
     - `duration_until_next_minute(dt)`: `((60 - dt.second.min(59)) * 1000 - dt.millisecond.min(999))` ms (`1..=60_000` ms).
   - Transition lifecycle:
     - First `poll` produces `RenderFrame::static_frame` with `needs_redraw = true`.
     - Subsequent `poll` compares `current` vs. `ClockSnapshot::from_datetime(dt, &config)` on `ChangedFields::between`, `date_text`, and `pixel_shift`.
     - On change: shifts `previous = current`, `current = next`, records `transition_started_at = now_ms`, evaluates `ClockTransition` using `skin_id.effective_transition(config.transition_mode)`.
     - While `transition.is_active()`: returns `RenderFrame::animated(...)`, `needs_redraw = true`, and `next_wake = Duration::from_millis(min(16, transition.remaining_ms()).max(1))`.
     - Once `elapsed_ms >= duration_ms`: clears active transition, snaps `previous = current`, emits one final settled static `RenderFrame`, and returns `next_wake` for the next minute or second boundary.
     - On spurious/early wakeup while idle and unchanged: returns `needs_redraw = false` with exact remaining `next_wake` (0% active render work).
   - Wall-clock jumps (sleep/resume, NTP/DST) trigger clean snapshot updates via `ChangedFields` while monotonic `now_ms` guarantees non-negative elapsed animation time.

3. **Per-Window Jitter-Tolerant Dismissal Controller (`crates/plokplok-screensaver/src/dismissal.rs`):**
   - Pure state machine tracking cursor anchors `(f64, f64)` in a `HashMap<u64, (f64, f64)>` keyed by window ID so multi-monitor local coordinates never cross-contaminate.
   - `DEFAULT_JITTER_THRESHOLD_PX = 10.0` (Euclidean `hypot(dx, dy)`) and `DEFAULT_STARTUP_GRACE = Duration::from_millis(250)`.
   - Startup grace absorbs initial launch cursor settle and non-Escape transient input while ALWAYS honoring `Escape` immediately.
   - Only press/start events dismiss (`KeyPress`, `MouseClick`, non-zero `MouseWheel`, `Touch`, or `MouseMoved` > threshold); release events never dismiss.

4. **Multi-Monitor Borderless Fullscreen Host (`crates/plokplok-screensaver/src/runtime.rs`):**
   - Pure `plan_monitors(monitor_count, primary_index, mode)` assigns `MonitorRole::Clock` vs. `MonitorRole::Blank` (with graceful fallback to index `0` if `primary_monitor()` is `None`, or a single `Fullscreen::Borderless(None)` clock window if `available_monitors()` is empty).
   - Implements `winit::application::ApplicationHandler`:
     - `resumed`: creates borderless fullscreen, undecorated, always-on-top windows with `set_cursor_visible(false)` and official 64×64 PlokPlok icon; initializes `softbuffer::Surface` per window and a reusable `RenderSurface` only for `Clock` windows (`Blank` windows allocate no `RenderSurface`); runs initial `scheduler.poll(...)` and schedules `ControlFlow::WaitUntil`.
     - `about_to_wait`: checks optional `max_duration` expiry, polls `TickScheduler`, requests redraws **only** for `Clock` windows when `step.needs_redraw` is `true`, and updates `ControlFlow::WaitUntil(now + next_wake)`.
     - `window_event`: routes `RedrawRequested` (presenting rendered `0x00RRGGBB` clock frame or one-time `#000000` blank fill, skipping `0x0` sizes), `Resized` (marking that window dirty for redraw), `CloseRequested`, and input events (`CursorMoved`, `MouseInput`, `MouseWheel`, `KeyboardInput`, `Touch`) to `DismissalController`.
     - Clean exit helper restores `set_cursor_visible(true)` on every window, drops surfaces/windows, and calls `event_loop.exit()`.
   - Exposes reusable `run_screensaver(options)` and `run_fullscreen_preview(config)` (never touching `config.toml` or OS screensaver registration).

5. **Zero-Dependency Preview & Runtime CLI (`crates/plokplok-screensaver/src/cli.rs`, `src/main.rs`):**
   - Parses `--preview`, `--config <path>`, `--skin <slug>`, `--12h`/`--24h`, `--seconds`/`--no-seconds`, `--date`/`--no-date`, `--scale <u8>`, `--brightness <u8>`, `--transition <flip|fade|instant>`, `--monitors <all|primary>`, `--oled-shift`/`--no-oled-shift`, `-h`/`--help`, `-V`/`--version`.
   - `resolve_run_config` loads from `--config <path>` (if provided) or `plokplok_core::load_config()`, applies CLI overrides in memory only, and returns sanitized `AppConfig` without writing to disk.

## 2. Planned File Changes

### Create
- `crates/plokplok-screensaver/src/scheduler.rs` — Pure idle-first tick & animation scheduler + unit tests.
- `crates/plokplok-screensaver/src/dismissal.rs` — Pure per-window jitter-tolerant dismissal controller + unit tests.
- `crates/plokplok-screensaver/src/runtime.rs` — Multi-monitor planner, `winit` + `softbuffer` fullscreen host, `run_screensaver`, `run_fullscreen_preview` + unit tests.
- `crates/plokplok-screensaver/src/cli.rs` — Zero-dependency preview/runtime CLI parser and read-only config resolver + unit tests.
- `crates/plokplok-screensaver/tests/runtime_contracts.rs` — End-to-end integration tests verifying scheduler → `ClockRenderer` → `RenderSurface::copy_xrgb_u32` pipeline across all 6 skins, transition settling, dismissal workflows, multi-monitor plans, and CLI config isolation.

### Modify
- `Cargo.toml` — Add `winit = "0.30"` and `softbuffer = "0.4"` to `[workspace.dependencies]`.
- `crates/plokplok-render/src/brand/mod.rs` — Add `render_app_icon_rgba8(size: u32) -> Vec<u8>` (reusing `surface::unpremultiply_rgba`) for zero-dep window icon creation in `plokplok-screensaver` and `plokplok-gui`.
- `crates/plokplok-screensaver/Cargo.toml` — Depend on `winit.workspace = true` and `softbuffer.workspace = true`.
- `crates/plokplok-screensaver/src/lib.rs` — Declare and re-export `cli`, `dismissal`, `runtime`, and `scheduler` public APIs.
- `crates/plokplok-screensaver/src/main.rs` — Wire `cli::parse_cli_args` + `cli::resolve_run_config` + `runtime::run_screensaver` with clean error reporting and exit codes.

## 3. Data & Migration Plan

None — PlokPlok is database-free (`workflow.database.enabled: false`), and `P3-S1` is strictly read-only with respect to `config.toml`.

## 4. Verification & Test Strategy

| Acceptance Criterion | Verification Method |
|---|---|
| `winit` (`0.30`) + `softbuffer` (`0.4`) compile warning-free with zero `unsafe` | `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --workspace`, and `unsafe` grep audit across `crates/plokplok-screensaver/src/` |
| Exact next-wake durations (minute-idle, second-idle, 280ms flip / 180ms fade `<= 16ms`, instant `0ms`, spurious wakeup, midnight date change, OLED shift, wall-clock jump) | Unit tests in `crates/plokplok-screensaver/src/scheduler.rs` + integration test in `tests/runtime_contracts.rs` |
| Per-window anchoring, startup grace + immediate `Escape`, `<= 10px` jitter suppression, `> 10px` / click / scroll / touch / keypress dismissal | Unit tests in `crates/plokplok-screensaver/src/dismissal.rs` |
| Multi-monitor `AllDisplays`, `PrimaryOnly`, missing primary fallback, zero-monitor fallback | Unit tests in `crates/plokplok-screensaver/src/runtime.rs` |
| CLI flags, `--preview`, `--config <path>`, overrides, `--help`/`--version`, invalid flag errors, zero mutation of `config.toml` | Unit tests in `crates/plokplok-screensaver/src/cli.rs` + temp-dir integration test in `tests/runtime_contracts.rs` |
| Reusable `run_screensaver` / `run_fullscreen_preview` & binary live smoke test | Integration pipeline tests (`TickScheduler` → `ClockRenderer` → `copy_xrgb_u32` across all 6 skins) + CLI `--help` / `--version` check + full `atool verify P3-S1 --json` |
