# Verification Report: P1-S3 — Core Configuration (`config.toml`), Clock State & `ClockSkin` Contract

## 1. Acceptance Criteria Audit
- [x] `AppConfig` covers all 9 documented settings (`skin_id`, `time_format`, `show_seconds`, `show_date`, `scale`, `brightness`, `transition_mode`, `monitor_mode`, `oled_pixel_shift`) with documented defaults, `PartialEq`/`Eq` support, and safe clamping (`scale: 50..=125`, `brightness: 20..=100`).
  - *Evidence:* `crates/plokplok-core/src/config.rs` (`AppConfig` L151, `Default`, `sanitize`/`sanitized`, `scale_factor`/`brightness_factor`); unit tests `config::tests::default_config_matches_documented_defaults`, `config::tests::sanitize_clamps_scale_and_brightness`, and `config::tests::scale_and_brightness_factors_respect_bounds` passed.
- [x] Round-trip TOML serialization/deserialization and atomic file writes (`save_config_to_path`, `load_config_from_path`, `reset_config_at_path`) pass unit tests across default, custom, partial, unknown-key, out-of-range, invalid-enum, empty, and syntactically malformed TOML inputs without panicking or leaving orphaned temporary files.
  - *Evidence:* `crates/plokplok-core/src/config.rs` (`serialize_config` L215, `deserialize_config` L229) & `crates/plokplok-core/src/persistence.rs` (`load_config_from_path` L125, `save_config_to_path` L192, `reset_config_at_path` L250); unit tests `config::tests::{round_trip_default_and_custom_configs, partial_and_unknown_key_toml_loads_cleanly, out_of_range_and_invalid_fields_clamp_and_preserve_siblings, malformed_toml_falls_back_to_default_without_panicking, empty_toml_returns_clean_default}`, `persistence::tests::{load_missing_file_returns_default_without_creating_file, atomic_save_load_overwrite_and_reset_leave_no_temp_files, corrupted_syntax_and_invalid_utf8_fallback_without_overwriting, loaded_with_warnings_status_reported_for_clamped_file}`, and integration test `end_to_end_atomic_config_round_trip_and_reset` all passed.
- [x] OS-standard configuration path resolution (`default_config_dir`, `default_config_path`) resolves `%APPDATA%\PlokPlok\config.toml` (Windows), `~/Library/Application Support/PlokPlok/config.toml` (macOS), and `$XDG_CONFIG_HOME/plokplok/config.toml` (Linux).
  - *Evidence:* `crates/plokplok-core/src/persistence.rs` (`PLATFORM_CONFIG_DIR_NAME`, `default_config_dir` L99, `default_config_path` L105 using `directories::BaseDirs::config_dir()`); verified by `persistence::tests::default_config_path_uses_platform_directory_and_filename`.
- [x] Deterministic clock snapshot tests verify `12h` (unpadded hours + `AM`/`PM`) and `24h` (zero-padded hours, no meridiem) formatting across midnight (`00:00`), single-digit morning (`09:05`), noon (`12:00`), afternoon (`13:45`), and end-of-day (`23:59`), optional seconds/date formatting, and analog hand angles.
  - *Evidence:* `crates/plokplok-core/src/clock.rs` (`ClockDateTime` L85, `ClockSnapshot` L225); verified by `clock::tests::{formatting_12h_and_24h_across_key_boundaries, analog_hand_angles_are_accurate, invalid_datetime_fields_clamp_without_panicking}`.
- [x] Deterministic transition tests verify `Flip` (`280ms` / `140ms` top-fold & bottom-unfold cubic-bezier phases), `Fade` (`180ms` linear crossfade), `Instant` (`0ms` immediate idle), and no-op behavior when `show_seconds` is `false` and only seconds change.
  - *Evidence:* `crates/plokplok-core/src/clock.rs` (`ChangedFields` L320, `TransitionPhase` L349, `ClockTransition` L362, `ease_flip_top_fold` L437, `ease_flip_bottom_unfold` L442); verified by `clock::tests::{flip_transition_phases_and_monotonic_easing, fade_and_instant_transitions_and_hidden_seconds_noop, meridiem_change_detected_at_noon_and_midnight}`.
- [x] Deterministic OLED pixel-shift tests verify `(0, 0)` when disabled, strict `[-max, +max]` bounding (`<= ±24px`), intra-minute stability across all 60 seconds, and subtle minute-to-minute step size (`<= 4px` at default `16px` bound) over a full 24-hour cycle (`1440` minutes).
  - *Evidence:* `crates/plokplok-core/src/clock.rs` (`PixelOffset` L182, `oled_pixel_shift_for_minute` L197, `oled_pixel_shift_offset` L216); verified by `clock::tests::{oled_shift_disabled_is_zero_and_stable_within_same_minute, oled_shift_bounded_and_smooth_over_24_hours, minute_index_increments_smoothly_across_midnight_and_leap_day}`.
- [x] Shared `ClockSkin` trait and `ALL_SKINS` catalog expose all 6 curated skins in canonical order with an automated parity test verifying every skin ID, display name, hex color token, and motion constant matches `docs/design/tokens.json` verbatim, plus unit tests verifying `RgbColor::dimmed` preserves `#000000` pure black.
  - *Evidence:* `crates/plokplok-core/src/skin.rs` (`RgbColor` L13, `SkinId` L81, `SkinPalette` L164, `SkinMetadata` L189, `ALL_SKINS` L204, `ClockSkin` L337) & `crates/plokplok-core/tests/tokens_parity.rs`; verified by `skin::tests::{all_six_skins_in_canonical_order, dimmed_preserves_pure_black_oled_invariant, non_flip_skins_degrade_flip_to_fade, rgb_hex_formatting_and_rgba_bytes}` and integration tests `skin_catalog_matches_design_tokens_json_verbatim` + `motion_constants_match_design_tokens_json`.
- [x] `atool verify P1-S3 --json` passes all configured checks with zero warnings, zero errors, and zero `unsafe` blocks in `crates/plokplok-core`.
  - *Evidence:* `atool verify P1-S3 --json` exited `0` (all 4 checks passed); `Select-String "unsafe"` across `crates/plokplok-core/{src,tests}` returned `0` matches.

## 2. Design Compliance Audit *(Token & Contract Parity)*
- [x] All 6 built-in skin IDs, display names, hex palettes (`canvas`, `tileTop`, `tileBottom`, `tileFlat`/`dial`, `hinge`, `border`, `digit`/`hands`, `secondary`, `glow`/`secondHand`, `ghostSegment`), and motion durations (`280ms`, `140ms`, `180ms`) match `docs/design/tokens.json` and `docs/design/design-system.md` Sections 3.2, 5.2, and 8 verbatim (enforced automatically by `crates/plokplok-core/tests/tokens_parity.rs`).
- [x] `12h` unpadded single-digit hour formatting (`"9"` + `"AM"`) matches `docs/design/references/fliqlo-reference.jpg`, and `RgbColor::dimmed` enforces the Design System Section 3.2 pure-black `#000000` OLED dimming invariant.
- *UI layout / interactive accessibility:* N/A — non-UI core domain crate (UI rendering & GUI covered in `PHASE-2` and `PHASE-4`).

## 3. Automated Check Results (`atool verify P1-S3`)
| Check | Command | Status | Notes |
|---|---|---|---|
| Test | `cargo test --workspace` | Passed | 42/42 tests passed (27 unit + 3 integration in `plokplok-core`, 9 in `plokplok-render`, 1 each in `gui`, `macos-saver`, `screensaver`) |
| Lint | `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings` | Passed | Zero formatting diffs, zero Clippy warnings |
| Typecheck | `cargo check --workspace --all-targets` | Passed | All 5 workspace crates + tests + examples compile cleanly |
| Build | `cargo build --workspace` | Passed | Workspace builds cleanly with zero warnings |

## 4. Developer Sign-Off
- **Confirmed by Developer:** Yes (explicit sign-off provided with `/agentic-verify P1-S3, then sign off`)
- **Date:** 2026-12-27
