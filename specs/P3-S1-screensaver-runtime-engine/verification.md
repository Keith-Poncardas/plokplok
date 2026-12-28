# Verification Report: P3-S1 — Cross-Platform `winit` + `softbuffer` Screensaver Engine & Smart Sleep Loop

## 1. Acceptance Criteria Audit

- [x] `winit` (`0.30`) and `softbuffer` (`0.4`) are configured cleanly in the Cargo workspace and `crates/plokplok-screensaver`, compiling with zero warnings and zero `unsafe` blocks.
  - *Evidence:* `Cargo.toml` (`[workspace.dependencies]`: `softbuffer = "0.4"`, `winit = "0.30"`), `crates/plokplok-screensaver/Cargo.toml` (`softbuffer.workspace = true`, `winit.workspace = true`), `atool verify P3-S1 --json` (`lint`, `typecheck`, `build` all `exit_code: 0`), and `Select-String` audit across `crates/plokplok-screensaver/{src,tests}/*.rs` (`unsafe_hits=0`).
- [x] Smart scheduler unit tests verify exact next-wake durations for minute-idle (`show_seconds == false`), second-idle (`show_seconds == true`), active `280ms` flip / `180ms` fade animation windows (`<= 16ms` clamped to `remaining_ms`), instant mode (`0ms`), spurious wakeup no-redraw behavior, midnight date changes, OLED pixel-shift minute updates, and wall-clock jumps.
  - *Evidence:* `crates/plokplok-screensaver/src/scheduler.rs` (`ANIMATION_FRAME_INTERVAL_MS = 16`, `duration_until_next_second`, `duration_until_next_minute`, `TickScheduler::poll`) verified by 5 unit tests (`exact_second_and_minute_boundary_durations`, `minute_idle_mode_sleeps_without_redrawing_on_spurious_wakeups`, `flip_animation_wakes_at_60fps_then_settles_to_idle_sleep`, `non_flip_skin_uses_180ms_crossfade_and_instant_mode_skips_animation`, `detects_midnight_date_rollover_oled_shift_and_clock_jumps`) plus end-to-end 6-skin transition-to-idle test `scheduler_renders_every_skin_through_xrgb_pipeline_and_settles_to_idle` in `crates/plokplok-screensaver/tests/runtime_contracts.rs`.
- [x] Dismissal controller unit tests verify per-window cursor anchoring, startup grace behavior (with immediate `Escape` bypass), ignoring sub-threshold (`<= 10px`) optical mouse jitter, and triggering clean dismissal on `> 10px` movement, mouse click, scroll wheel, touch, or keypress (ignoring releases).
  - *Evidence:* `crates/plokplok-screensaver/src/dismissal.rs` (`DEFAULT_JITTER_THRESHOLD_PX = 10.0`, `DEFAULT_STARTUP_GRACE = 250ms`, `DismissalController`) verified by 5 unit tests (`ignores_micro_jitter_up_to_threshold_and_dismisses_beyond`, `tracks_anchors_independently_per_monitor_window`, `startup_grace_absorbs_launch_transients_while_honoring_escape_immediately`, `click_scroll_touch_and_keypress_dismiss_after_grace`, `handles_non_finite_coordinates_and_sanitizes_negative_threshold`) and `runtime.rs` routing strictly `ElementState::Pressed` / `TouchPhase::Started`.
- [x] Multi-monitor planner unit tests verify `MonitorMode::AllDisplays`, `MonitorMode::PrimaryOnly` (primary clock + secondary blank), missing primary fallback, and zero-monitor fallback.
  - *Evidence:* `crates/plokplok-screensaver/src/runtime.rs` (`plan_monitors`, `MonitorRole::Clock | Blank`) verified by `plan_monitors_handles_all_displays_and_primary_only`, `plan_monitors_handles_missing_or_out_of_bounds_primary_and_zero_monitors`, and `multi_monitor_primary_only_and_dismissal_flow_integrate_cleanly` in `tests/runtime_contracts.rs`.
- [x] CLI parser unit tests verify default launch, `--preview`, `--config <path>`, all override flags (`--skin`, `--12h`/`--24h`, `--seconds`, `--date`, `--scale`, `--brightness`, `--transition`, `--monitors`, `--oled-shift`), `--help`/`--version`, and structured error handling for invalid inputs.
  - *Evidence:* `crates/plokplok-screensaver/src/cli.rs` (`parse_cli_args`, `resolve_run_config`, `help_text`) verified by `parses_default_help_version_and_preview_overrides`, `rejects_unknown_flags_and_invalid_values`, `cli_preview_with_explicit_config_never_mutates_file_on_disk`, and live CLI smoke runs (`plokplok-screensaver.exe --help` and `--version`).
- [x] Reusable `run_screensaver` and `run_fullscreen_preview` APIs and the `plokplok-screensaver` binary launch fullscreen borderless windows with hidden cursor, official PlokPlok window icon, zero overlay clutter, and exit cleanly without panics, leaked windows, or mutations to `config.toml`.
  - *Evidence:* `crates/plokplok-screensaver/src/runtime.rs` (`run_screensaver`, `run_fullscreen_preview`, `MonitorWindow::create` setting `with_decorations(false)`, `Fullscreen::Borderless`, `WindowLevel::AlwaysOnTop`, `set_cursor_visible(false)`, official 64×64 icon via `plokplok_render::brand::render_app_icon_rgba8`, `cleanup_windows` restoring `set_cursor_visible(true)` and dropping surfaces/windows on exit), `crates/plokplok-screensaver/src/main.rs`, `runtime::tests::window_icon_builds_cleanly_from_brand_renderer`, and verified `--release` binary execution (`target/release/plokplok-screensaver.exe`).
- [x] `atool verify P3-S1 --json` (`cargo test --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace`, `cargo build --workspace`) passes with zero errors and zero warnings.
  - *Evidence:* Full `atool verify P3-S1 --json` run passed (`exit_code: 0`, `88/88` workspace tests passing across all 5 crates).

## 2. Design Compliance Audit
- [x] **Official Brand Icon Consistency (`Design System Section 2`):** Official 64×64 Horological Minimalism PlokPlok icon rendered via `plokplok_render::brand::render_app_icon_rgba8(64)` and attached to every screensaver window (`runtime.rs::ScreensaverHost::build_window_icon`).
- [x] **Motion & 0% Idle Render CPU Rule (`Design System Section 8`):** `winit` event loop strictly uses `ControlFlow::WaitUntil(next_wake)` driven by `TickScheduler::poll` (zero `ControlFlow::Poll`), waking at `<= 16ms` strictly during `280ms` flip / `180ms` crossfade transitions and sleeping completely between minute/second boundaries; blank secondary monitors in `PrimaryOnly` mode fill `#000000` once with zero periodic redraws.
- [x] **Explicit Anti-Patterns (`Design System Section 9`):** Zero WebView/GPU dependencies, zero continuous 60fps idle busy-loops, and zero watermarks, FPS counters, or "Press ESC to exit" overlay clutter over the running clock.

## 3. Automated Check Results (`atool verify P3-S1`)

| Check | Command | Status | Notes |
|---|---|---|---|
| Test | `cargo test --workspace` | Passed (`exit 0`) | 88/88 tests passed (`30` `plokplok-core`, `37` `plokplok-render`, `19` `plokplok-screensaver`, `1` `plokplok-gui`, `1` `plokplok-macos-saver`); 0 failed, 0 ignored |
| Lint | `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings` | Passed (`exit 0`) | Zero formatting diffs, zero Clippy warnings |
| Typecheck | `cargo check --workspace --all-targets` | Passed (`exit 0`) | Clean across all workspace crates and targets |
| Build | `cargo build --workspace` | Passed (`exit 0`) | Clean build; `target/release/plokplok-screensaver.exe` also built cleanly; `unsafe_hits=0` |

## 4. Remaining Risks / Follow-Up Notes
- Release builds (`cargo build --release`) render fullscreen `1080p`+ frames in a few milliseconds so the `280ms` 2.5D split-flap animation runs smoothly at ~60 FPS; unoptimized debug builds (`opt-level = 0`) are slower per fullscreen software frame as expected in Rust debug mode.
- Native OS screensaver registration and platform entrypoints (`Windows .scr` `/s`, `/c`, `/p <HWND>`, macOS `objc2` `.saver`, Linux idle helpers) follow cleanly in `P3-S2` and `P3-S3`.

## 5. Developer Sign-Off
- **Confirmed by Developer:** Yes
- **Date:** 2026-12-28
