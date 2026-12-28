# Implementation Plan: P1-S3 — Core Configuration (`config.toml`), Clock State & `ClockSkin` Contract

## 1. Technical Approach

### Architectural Design & Crate Boundaries
- Keep `crates/plokplok-core` **100% safe, pure Rust with zero graphics, windowing, or UI dependencies** so `plokplok-render`, `plokplok-screensaver`, `plokplok-gui`, and `plokplok-macos-saver` can all depend on it cheaply and consistently.
- Add four lean workspace dependencies to root `Cargo.toml` (`[workspace.dependencies]`) and inherit them in `crates/plokplok-core/Cargo.toml`:
  - `serde = { version = "1", features = ["derive"] }`
  - `toml = "0.8"`
  - `directories = "6"`
  - `chrono = { version = "0.4", default-features = false, features = ["clock", "std"] }` (isolated to the thin `ClockDateTime::now_local()` adapter so all core clock/formatting/transition logic stays pure and deterministic).
- Partition `plokplok-core` into four cohesive modules re-exported cleanly from `lib.rs`:
  1. **`skin.rs` — `ClockSkin` Contract & Canonical 6-Skin Palettes:**
     - Define `RgbColor` (`const fn new`, `const fn from_hex`, `to_hex_string`, uniform `dimmed(factor)` preserving pure `#000000` OLED black), `SkinId`, `SkinKind`, `SkinPalette`, `SkinMetadata`, `ALL_SKIN_IDS`, `ALL_SKINS`, and `pub trait ClockSkin: Send + Sync` (with default `palette()` and `effective_transition()` degrading `Flip` → `Fade` for non-flip skins).
     - Implement `ClockSkin` on `SkinId` directly so metadata-only callers do not need `plokplok-render`; `P2-S1`/`P2-S2` renderers will extend `ClockSkin` cleanly.
  2. **`config.rs` — `AppConfig` Schema, Clamping & Resilient TOML Codec:**
     - Define `AppConfig` (`Debug, Clone, PartialEq, Eq`), `TimeFormat` (`Hour12`/`Hour24`), `TransitionMode` (`Flip`/`Fade`/`Instant`), `MonitorMode` (`AllDisplays`/`PrimaryOnly`), range constants (`SCALE_MIN = 50`, `SCALE_MAX = 125`, `SCALE_DEFAULT = 100`, `BRIGHTNESS_MIN = 20`, `BRIGHTNESS_MAX = 100`, `BRIGHTNESS_DEFAULT = 100`), `sanitize`/`sanitized`, `scale_factor`, and `brightness_factor`.
     - Implement `serialize_config` via `serde::Serialize` + `toml::to_string_pretty` (after sanitizing a copy) with a `# PlokPlok configuration\n` header.
     - Implement `deserialize_config` by parsing into `toml::Table` first: syntactically invalid TOML returns a corrupted-syntax signal and `AppConfig::default()`, while syntactically valid TOML evaluates each of the 9 fields independently—ignoring unknown future keys, clamping any `i64` integer for `scale`/`brightness` into documented bounds with a warning, and falling back per-field to defaults with a warning on unrecognized enum strings or wrong value types without losing valid sibling settings.
  3. **`persistence.rs` — Atomic OS-Standard `config.toml` I/O:**
     - Resolve OS-standard directories via `directories::BaseDirs::new()` (`config_dir().join("PlokPlok")` on Windows/macOS → `%APPDATA%\PlokPlok\config.toml` and `~/Library/Application Support/PlokPlok/config.toml`; `config_dir().join("plokplok")` on Linux/Unix → `$XDG_CONFIG_HOME/plokplok/config.toml`).
     - Implement non-panicking `load_config` / `load_config_from_path` returning `ConfigLoadOutcome { config, path, status, warnings }` without mutating files on disk.
     - Implement atomic `save_config` / `save_config_to_path` creating parent directories, opening a unique sibling temp file (`.config.toml.<pid>.<atomic_seq>.tmp` with `create_new(true)`), writing + `sync_all()`, closing, and atomically renaming into place via `std::fs::rename` (removing the temp file best-effort on any error).
     - Implement `reset_config` / `reset_config_at_path` saving `AppConfig::default()` atomically.
  4. **`clock.rs` — Deterministic Clock State, Transitions & OLED Pixel Shift:**
     - Define pure `Weekday`, `Meridiem`, `ClockDateTime` (with clamped `new(...)` + thin `now_local()`), `ClockSnapshot::from_datetime(&dt, &config)` (`12h` unpadded hours matching `fliqlo-reference.jpg`, `24h` zero-padded hours, `hour_padded` accessor, zero-padded minutes/seconds, optional `"Sun, Dec 27"` date, analog hand angles in degrees, and `PixelOffset`).
     - Implement `ClockTransition::evaluate(previous, current, mode, elapsed_ms)` using `FLIP_TOTAL_MS = 280`, `FLIP_HALF_MS = 140`, `CROSSFADE_MS = 180`, `INSTANT_MS = 0`, deterministic 1D cubic-bezier evaluation (Newton-Raphson + bisection fallback) for Design System Section 8 curves `(0.55, 0.055, 0.675, 0.19)` and `(0.215, 0.61, 0.355, 1.0)`, `ChangedFields` honoring `seconds_visible`, and `is_active()` / `remaining_ms()` helpers.
     - Implement `PixelOffset`, `oled_pixel_shift_for_minute(minute_index, max_offset_px)`, and `oled_pixel_shift_offset(dt, enabled)` using a smooth periodic Lissajous orbit (coprime periods `47` and `59` minutes, clamped to `[-max_px, +max_px]` with `OLED_SHIFT_DEFAULT_MAX_PX = 16`, `OLED_SHIFT_HARD_LIMIT_PX = 24`, returning `(0, 0)` when disabled and changing strictly once per minute with subtle steps `<= 4px`).

## 2. Planned File Changes

### Create
- `crates/plokplok-core/src/skin.rs` — `RgbColor`, `SkinId`, `SkinKind`, `SkinPalette`, `SkinMetadata`, `ALL_SKIN_IDS`, `ALL_SKINS`, `ClockSkin` trait, and unit tests.
- `crates/plokplok-core/src/config.rs` — `AppConfig`, config enums, bounds/clamping, resilient TOML codec (`serialize_config`, `deserialize_config`), and unit tests.
- `crates/plokplok-core/src/persistence.rs` — `ConfigError`, `ConfigLoadStatus`, `ConfigLoadOutcome`, OS config path helpers, atomic save/load/reset helpers, and unit tests.
- `crates/plokplok-core/src/clock.rs` — `ClockDateTime`, `Weekday`, `Meridiem`, `ClockSnapshot`, `ChangedFields`, `TransitionPhase`, `ClockTransition`, cubic-bezier easing, OLED pixel-shift math, and unit tests.
- `crates/plokplok-core/tests/tokens_parity.rs` — Integration test asserting 1:1 parity between `plokplok-core` skin IDs, display names, hex palettes, and motion durations against `docs/design/tokens.json`, plus end-to-end atomic filesystem persistence verification.

### Modify
- `Cargo.toml` — Add `serde`, `toml`, `directories`, and `chrono` (minimal features) to `[workspace.dependencies]`.
- `crates/plokplok-core/Cargo.toml` — Inherit `serde`, `toml`, `directories`, and `chrono` from workspace dependencies.
- `crates/plokplok-core/src/lib.rs` — Declare `pub mod clock; pub mod config; pub mod persistence; pub mod skin;` and re-export core public APIs alongside `APP_NAME`, `APP_VERSION`, and `app_identity()`.

## 3. Data & Migration Plan
- Database disabled (`workflow.database.enabled: false`).
- Persisted user configuration format is human-readable TOML (`config.toml`) with forward-compatible unknown-key tolerance and per-field fallback defaults; no schema migrations required.

## 4. Verification & Test Strategy

| Acceptance Criterion (`spec.md` §6) | Automated Test Coverage |
|---|---|
| `AppConfig` 9 settings, defaults, `PartialEq`/`Eq`, clamping (`50..=125`, `20..=100`) | Unit tests in `config.rs`: `default_config_matches_documented_defaults`, `sanitize_clamps_scale_and_brightness`, `scale_and_brightness_factors_respect_bounds` |
| Round-trip TOML & resilient/atomic load/save/reset without panics or temp-file leaks | Unit tests in `config.rs` & `persistence.rs` + integration tests in `tokens_parity.rs`: round-trip default/custom configs, partial TOML, unknown keys, negative/oversized integers, invalid enums, wrong field types, empty file, malformed syntax, non-UTF8 bytes, missing file fallback, atomic overwrite preserving content, zero leftover `.tmp` files, `reset_config_at_path` |
| OS-standard config path resolution (`%APPDATA%\PlokPlok`, `~/Library/Application Support/PlokPlok`, `$XDG_CONFIG_HOME/plokplok`) | Unit tests in `persistence.rs`: `default_config_path_uses_platform_directory_and_filename` verifying directory name (`PlokPlok` on Windows/macOS, `plokplok` on Linux) and `config.toml` leaf |
| Deterministic `12h`/`24h`, AM/PM, optional seconds/date, and analog hand angles | Unit tests in `clock.rs`: midnight (`00:00`), morning (`09:05`), noon (`12:00`), afternoon (`13:45`), end-of-day (`23:59`), `12h` unpadded vs `24h` padded, `hour_padded`, `show_date` formatting, `show_seconds` visibility, and exact analog angles (`00:00:00`, `03:30:30`, `09:15:45`) |
| Transition math (`280ms`/`140ms` flip easing, `180ms` fade, `0ms` instant, hidden-second no-op) | Unit tests in `clock.rs`: `flip_transition_phases_and_monotonic_easing`, `fade_transition_linear_opacity`, `instant_transition_is_immediately_idle`, `hidden_seconds_change_does_not_animate`, `meridiem_change_detected_at_noon_and_midnight` |
| OLED pixel shift (`(0, 0)` disabled, bounded `<= ±24px`, intra-minute stability, `<= 4px` step over 24h) | Unit tests in `clock.rs`: `oled_shift_disabled_is_zero`, `oled_shift_stable_within_same_minute`, `oled_shift_bounded_and_smooth_over_24_hours`, `oled_shift_clamps_hard_limit_to_24px` |
| Shared `ClockSkin` trait, 6-skin catalog, 1:1 `tokens.json` parity, `#000000` dimming invariant | Unit tests in `skin.rs` (`all_six_skins_in_canonical_order`, `dimmed_preserves_pure_black_oled_invariant`, `non_flip_skins_degrade_flip_to_fade`) + integration test `crates/plokplok-core/tests/tokens_parity.rs` reading `docs/design/tokens.json` directly |
| Zero warnings & full workspace quality gate | `atool verify P1-S3 --json` (`cargo test --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace --all-targets`, `cargo build --workspace`) |
