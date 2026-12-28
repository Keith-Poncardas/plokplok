---
artifact: spec
status: approved
version: 2
updated_at: '2026-12-27T15:32:02Z'
upstream_hashes:
  project_context: 705b3c337820bd253650c309d12f93022b0499e3d272978c94fe56841cea9f7c
  design: 34f4b2cfdb63e3fa9758247347aa5909a238792d65da98c13c007830defadd1b
---

# Specification: P1-S3 — Core Configuration (`config.toml`), Clock State & `ClockSkin` Contract

## 1. Traceability
- **Roadmap Phase:** `PHASE-1` — Workspace Foundation, Brand Assets & Configuration Core
- **Specification ID:** `P1-S3`
- **Depends On:** `P1-S1` (`IMPLEMENTED`)
- **Project Context References:**
  - Section 4.1 (Clock Screensaver & Variants — 6 Built-In Skins, Per-Clock Customization Controls, TOML Persistence)
  - Section 4.2 (Screensaver Runtime Rules — Transitions & Multi-Monitor Defaults)
  - Section 5 (Technology Stack & Architectural Constraints — Pure Rust, Database-Free TOML in OS-Standard Config Dirs, "Less Is More")
- **Design System References:**
  - `docs/design/design-system.md` Section 3.2 (Six Built-In Clock Skin Palettes & Brightness Dimming Invariant)
  - `docs/design/design-system.md` Section 5.2 (Screensaver Proportional Layout, Optional Date Display & OLED Burn-In Pixel Shift)
  - `docs/design/design-system.md` Section 8 (Motion & Micro-Interactions — `280ms` / `140ms` Split-Flap, `180ms` Crossfade, `0ms` Instant)
  - `docs/design/tokens.json` (Canonical Skin Color Hexes & Motion Timings)
- **ADR References:**
  - `ADR-003` (Screensaver Runtime Behavior Defaults)
  - `ADR-004` (v1 Skin Roster, TOML Config & Dual Preview)
  - `ADR-006` (Horological Minimalism Design System Tokens & `280ms` Split-Flap Timing)

## 2. Objective & Scope
Implement the database-free, graphics-dependency-free core domain layer in `crates/plokplok-core`: the persisted `AppConfig` schema with safe clamping and atomic OS-standard `config.toml` persistence, deterministic clock time/date formatting and transition-state math, bounded OLED burn-in pixel-shift offset calculation, and the shared `ClockSkin` metadata & color-palette contract aligned 1:1 with `docs/design/tokens.json`.

### In Scope
- `AppConfig` schema, enums (`SkinId`, `TimeFormat`, `TransitionMode`, `MonitorMode`), documented defaults, range constants, and deterministic sanitization/clamping (`scale: 50..=125`, `brightness: 20..=100`, graceful per-field fallback on unknown enum strings or out-of-range integers).
- Atomic `config.toml` serialization, deserialization, load, save, and reset helpers using standard OS configuration directories (`%APPDATA%\PlokPlok\config.toml`, `~/Library/Application Support/PlokPlok/config.toml`, `$XDG_CONFIG_HOME/plokplok/config.toml`) with non-panicking fallback diagnostics on missing, partially valid, or corrupted files.
- Pure, deterministic clock representation (`ClockDateTime`, `Weekday`, `Meridiem`, `ClockSnapshot`), thin local-wall-clock adapter (`ClockDateTime::now_local()`), `12h`/`24h` formatting (`12h` unpadded hours matching `fliqlo-reference.jpg`, `24h` zero-padded hours, always zero-padded minutes/seconds), optional human-readable date string, and analog hand angle calculations for `Swiss Analog`.
- Deterministic transition state calculator (`ClockTransition`, `TransitionPhase`, `ChangedFields`) honoring `docs/design/tokens.json` motion durations (`280ms` total / `140ms` half for `Flip`, `180ms` for `Fade`, `0ms` for `Instant`) with cubic-bezier easing curves matching Design System Section 8.
- Deterministic, once-per-minute bounded OLED burn-in pixel-shift offset calculator (`PixelOffset`, `oled_pixel_shift_offset`) strictly bounded within safe limits (`±16px` default, hard-capped at `±24px`), returning `(0, 0)` when disabled.
- Shared `ClockSkin` trait contract, `SkinId`, `SkinKind`, `RgbColor`, `SkinPalette`, `SkinMetadata`, and the canonical 6-skin catalog (`ALL_SKINS`) mapped 1:1 to `docs/design/tokens.json` (plus uniform brightness-dimming luminance math preserving true `#000000` OLED black).
- Comprehensive unit and integration tests inside `crates/plokplok-core` covering round-trip TOML persistence, atomic writes, clamping/fallback edge cases, 12h/24h & AM/PM midnight/noon transitions, transition easing curves, OLED pixel-shift bounds/smoothness, and 1:1 token parity against `docs/design/tokens.json`.

### Out of Scope
- `tiny-skia` pixel/vector rendering, font subsetting, and concrete graphical skin renderers — covered in `P2-S1` and `P2-S2`.
- `winit` + `softbuffer` event-loop wake scheduling, multi-monitor window creation, and mouse-jitter dismissal — covered in `P3-S1`.
- Native OS screensaver registration (`.scr`, `.saver`, Linux idle daemons) — covered in `P3-S2` and `P3-S3`.
- `iced` management GUI dirty-state UI wiring — covered in `P4-S1` and `P4-S2`.
- Runtime external/community TOML skin loading — intentionally deferred beyond v1 per `ADR-004`.

## 3. Functional Requirements

### 3.1 `AppConfig` Schema, Defaults & Clamping
1. `AppConfig` MUST derive `Debug, Clone, PartialEq, Eq` so downstream GUI dirty-state checks (`draft != saved`) are exact, allocation-free value comparisons.
2. Documented fields, TOML keys, types, valid ranges, and defaults:

| TOML Key | Rust Type | Valid Values / Range | Default |
|---|---|---|---|
| `skin_id` | `SkinId` | `"classic_dark"`, `"light_edition"`, `"midnight_oled"`, `"warm_paper"`, `"retro_amber"`, `"swiss_analog"` | `SkinId::ClassicDark` (`"classic_dark"`) |
| `time_format` | `TimeFormat` | `"12h"`, `"24h"` | `TimeFormat::Hour12` (`"12h"`) |
| `show_seconds` | `bool` | `true` / `false` | `false` |
| `show_date` | `bool` | `true` / `false` | `false` |
| `scale` | `u8` | `50..=125` (percent) | `100` |
| `brightness` | `u8` | `20..=100` (percent) | `100` |
| `transition_mode` | `TransitionMode` | `"flip"`, `"fade"`, `"instant"` | `TransitionMode::Flip` (`"flip"`) |
| `monitor_mode` | `MonitorMode` | `"all_displays"`, `"primary_only"` | `MonitorMode::AllDisplays` (`"all_displays"`) |
| `oled_pixel_shift` | `bool` | `true` / `false` | `false` |

3. **Sanitization & Safe Clamping:**
   - `AppConfig::sanitize(&mut self)` and `AppConfig::sanitized(self) -> Self` clamp `scale` to `50..=125` (`SCALE_MIN..=SCALE_MAX`) and `brightness` to `20..=100` (`BRIGHTNESS_MIN..=BRIGHTNESS_MAX`).
   - Convenience normalized scale helpers: `scale_factor(&self) -> f32` (`0.50..=1.25`) and `brightness_factor(&self) -> f32` (`0.20..=1.00`).
4. **Resilient TOML Deserialization (`deserialize_config`):**
   - **Partial files:** Any omitted key fills cleanly from `AppConfig::default()`.
   - **Forward compatibility:** Unknown TOML keys are ignored cleanly (never rejected) so older binaries can read newer config files safely.
   - **Out-of-range numeric values:** Signed or oversized integers (e.g., `scale = -10`, `scale = 500`, `brightness = 0`, `brightness = 255`) clamp safely to `[50, 125]` / `[20, 100]` and emit a human-readable diagnostic warning rather than failing the whole file or panicking.
   - **Invalid enum strings or wrong field types:** An unrecognized value on a single key (e.g., `skin_id = "neon_cyber"`, `time_format = "99h"`, `show_seconds = "yes"`) falls back to that field's default and emits a diagnostic warning while preserving all other valid settings in the file.
   - **Syntactically malformed TOML:** Unparseable TOML syntax falls back cleanly to `AppConfig::default()` with `ConfigLoadStatus::CorruptedFallback` and a diagnostic message without panicking.

### 3.2 Atomic OS-Standard `config.toml` Persistence
1. **Standard OS Config Directory Resolution (`default_config_dir` / `default_config_path`):**
   - **Windows:** `%APPDATA%\PlokPlok\config.toml` (via `directories::BaseDirs::config_dir().join("PlokPlok")`)
   - **macOS:** `~/Library/Application Support/PlokPlok/config.toml` (via `directories::BaseDirs::config_dir().join("PlokPlok")`)
   - **Linux & other Unix:** `$XDG_CONFIG_HOME/plokplok/config.toml` (falling back to `~/.config/plokplok/config.toml` via `directories::BaseDirs::config_dir().join("plokplok")`)
2. **Loading (`load_config`, `load_config_from_path`):**
   - Never panics and never modifies or overwrites the file on disk during load.
   - Returns `ConfigLoadOutcome` containing the sanitized `AppConfig`, resolved `Option<PathBuf>`, `ConfigLoadStatus` (`Loaded`, `LoadedWithWarnings`, `MissingUsingDefault`, `CorruptedFallback`, `IoFallback`), and `warnings: Vec<String>`.
3. **Atomic Saving (`save_config`, `save_config_to_path`):**
   - Sanitizes a copy of `config` before serializing to clean, human-readable TOML prefixed with a brief header comment (`# PlokPlok configuration`).
   - Creates parent directories automatically (`create_dir_all`) if they do not exist.
   - Writes serialized bytes to a unique sibling temporary file in the **same directory** (e.g., `.config.toml.<pid>.<seq>.tmp` via `create_new(true)`), flushes and calls `sync_all()` on the file handle, closes it, and atomically replaces the target `config.toml` via `std::fs::rename`.
   - On any write/sync/rename error, cleans up the temporary file best-effort before returning `Err(ConfigError)` so partial or orphaned temp files are never left behind and any previously valid `config.toml` remains intact.
4. **Resetting (`reset_config`, `reset_config_at_path`):**
   - Persists `AppConfig::default()` atomically to the target path and returns the default `AppConfig`.

### 3.3 Deterministic Clock State, Formatting & Transition Math
1. **Pure Time Value (`ClockDateTime`):**
   - Decoupled from system wall-clock calls for 100% deterministic unit testing:
     - `year: i32`, `month: u8` (`1..=12`), `day: u8` (`1..=31`), `weekday: Weekday` (`Mon`..`Sun`), `hour: u8` (`0..=23`), `minute: u8` (`0..=59`), `second: u8` (`0..=59`), `millisecond: u16` (`0..=999`).
   - Provides validated/clamped construction (`ClockDateTime::new(...)`) and a thin OS local-time adapter (`ClockDateTime::now_local()`).
2. **Deterministic Snapshot Formatting (`ClockSnapshot::from_datetime(dt, config)`):**
   - **`12h` Mode (`TimeFormat::Hour12`):**
     - `00:xx` → `hour_display = 12`, `hour_text = "12"`, `meridiem = Some(Meridiem::Am)`
     - `01:xx`–`11:xx` → `hour_display = 1..=11`, `hour_text = "1"`–`"11"` (unpadded, faithfully matching `fliqlo-reference.jpg`), `meridiem = Some(Meridiem::Am)`
     - `12:xx` → `hour_display = 12`, `hour_text = "12"`, `meridiem = Some(Meridiem::Pm)`
     - `13:xx`–`23:xx` → `hour_display = 1..=11`, `hour_text = "1"`–`"11"`, `meridiem = Some(Meridiem::Pm)`
   - **`24h` Mode (`TimeFormat::Hour24`):**
     - `00:xx`–`23:xx` → `hour_display = 0..=23`, `hour_text = "00"`–`"23"` (always 2-digit zero-padded), `meridiem = None`.
   - **Padded Hour Accessor:** Also exposes `hour_padded` (`"01"`–`"12"` in `12h`, `"00"`–`"23"` in `24h`) for fixed-cell skins such as `Retro Amber Digital`.
   - **Minutes & Seconds:** Always 2-digit zero-padded (`"00"`–`"59"`). `show_seconds` is reflected on the snapshot (`seconds_visible: bool`).
   - **Optional Date String:** When `config.show_date` is `true`, formats deterministically as `"<ShortWeekday>, <ShortMonth> <Day>"` (e.g., `"Sun, Dec 27"`, `"Wed, Jan 5"` — clean, locale-stable, zero system locale drift); `None` when `show_date` is `false`.
   - **Analog Hand Angles (Degrees, `0.0..360.0`, clockwise from 12 o'clock):**
     - `hour_angle_deg = (((hour % 12) as f32) + (minute as f32) / 60.0) * 30.0`
     - `minute_angle_deg = ((minute as f32) + (second as f32) / 60.0) * 6.0`
     - `second_angle_deg = (second as f32) * 6.0`
   - **OLED Pixel Shift:** Included on `ClockSnapshot` as `pixel_shift: PixelOffset`.
3. **Transition State Calculator (`ClockTransition::evaluate(previous, current, mode, elapsed_ms)`):**
   - Canonical duration constants aligned with `docs/design/tokens.json`:
     - `FLIP_TOTAL_MS = 280`
     - `FLIP_HALF_MS = 140`
     - `CROSSFADE_MS = 180`
     - `INSTANT_MS = 0`
   - Detects exactly which display fields changed (`ChangedFields { hours, minutes, seconds, meridiem }`), respecting `show_seconds` (if `show_seconds == false`, a second-only change does NOT trigger an animation!).
   - Returns `TransitionPhase`:
     - `Idle` when `mode == TransitionMode::Instant`, no visible field changed, or `elapsed_ms >= duration_ms`.
     - `FlipTopFolding { eased: f32, raw: f32 }` when `mode == TransitionMode::Flip` and `0 <= elapsed_ms < 140`, using ease-in cubic-bezier `(0.55, 0.055, 0.675, 0.19)` matching Design System Section 8 (`0.0` at start → `1.0` at hinge midpoint).
     - `FlipBottomUnfolding { eased: f32, raw: f32 }` when `mode == TransitionMode::Flip` and `140 <= elapsed_ms < 280`, using ease-out cubic-bezier `(0.215, 0.61, 0.355, 1.0)` matching Design System Section 8 (`0.0` at hinge midpoint → `1.0` at rest).
     - `Crossfade { opacity: f32 }` when `mode == TransitionMode::Fade` and `0 <= elapsed_ms < 180`, linear `elapsed_ms as f32 / 180.0`.
   - Exposes `is_active(&self) -> bool` and `remaining_ms(&self) -> u32` so the screensaver event loop in `P3-S1` can sleep cleanly with 0% CPU once settled.

### 3.4 Bounded Deterministic OLED Burn-In Pixel-Shift Generator
1. `PixelOffset { pub x: i16, pub y: i16 }` with `PixelOffset::ZERO = PixelOffset { x: 0, y: 0 }`.
2. Constants:
   - `OLED_SHIFT_DEFAULT_MAX_PX: i16 = 16` (centered cleanly inside Design System Section 5.2's documented `±12px` to `±24px` band).
   - `OLED_SHIFT_HARD_LIMIT_PX: i16 = 24`.
3. Behavior:
   - When `oled_pixel_shift == false`: MUST return `PixelOffset::ZERO` (`(0, 0)`).
   - When `oled_pixel_shift == true`:
     - Keyed exclusively on a deterministic minute counter derived from `(year, month, day, hour, minute)` — MUST remain completely constant across all seconds (`0..=59`) and milliseconds within the same minute.
     - Computes a smooth, low-frequency periodic Lissajous-style orbit (coprime periods, e.g., period `47` minutes on X and `59` minutes on Y) rounded to integer pixels and strictly clamped to `[-max_px, +max_px]` (where `max_px` is clamped to `0..=24`).
     - Consecutive minute-to-minute steps MUST remain subtle (`|dx| <= 4` and `|dy| <= 4` at default `16px` bound) so shifts are imperceptible to the viewer while visiting the full bounding area over time.

### 3.5 Shared `ClockSkin` Contract & Canonical 6-Skin Catalog
1. **Color Primitives:**
   - `RgbColor { pub r: u8, pub g: u8, pub b: u8 }` with `const fn new(r, g, b)`, `const fn from_hex(u32)`, `to_hex_string(&self) -> String` (uppercase `#RRGGBB`), and `dimmed(&self, brightness_factor: f32) -> RgbColor`.
   - **Brightness Dimming Invariant (Design System Section 3.2):** `dimmed(factor)` clamps `factor` to `0.0..=1.0` and scales each RGB channel uniformly toward pure black (`#000000`) via `(channel as f32 * factor).round() as u8`, guaranteeing `#000000` remains strictly `#000000` at every brightness level.
2. **Canonical 6 Skins (`ALL_SKINS: [SkinMetadata; 6]`) Mapped 1:1 to `docs/design/tokens.json`:**

| Order | `SkinId` | Slug | Display Name | `SkinKind` | Flip Support | Canvas | Tile / Dial | Hinge | Border | Primary | Secondary | Accent / Ghost |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | `ClassicDark` | `classic_dark` | Classic Dark | `SplitFlap` | Yes | `#000000` | flat `#141416` (`#18181B`→`#121214`) | `#000000` | `#1F1F23` | `#D4D4D8` | `#B4B4BC` | — |
| 2 | `LightEdition` | `light_edition` | Light Edition | `SplitFlap` | Yes | `#F4F4F5` | flat `#FFFFFF` (`#FFFFFF`→`#FAFAFA`) | `#E4E4E7` | `#E4E4E7` | `#18181B` | `#52525B` | — |
| 3 | `MidnightOled` | `midnight_oled` | Midnight OLED Minimal | `MinimalOled` | No | `#000000` | `None` (transparent) | `None` | `None` | `#E4E4E7` | `#71717A` | — |
| 4 | `WarmPaper` | `warm_paper` | Warm Paper | `SplitFlap` | Yes | `#F6F1E7` | flat `#EFE8DA` (`#F2ECE0`→`#EBE3D3`) | `#D4C8B4` | `#DFD5C3` | `#26211B` | `#6B5E4F` | — |
| 5 | `RetroAmber` | `retro_amber` | Retro Amber Digital | `RetroDigital` | No | `#0A0805` | flat `#14100A` | `None` | `#231B0E` | `#FFB000` | `#C27803` | accent `#F59E0B`, ghost `#2A1E0A` |
| 6 | `SwissAnalog` | `swiss_analog` | Swiss Analog | `Analog` | No | `#0E0E10` | flat `#161619` | `None` | `#2C2C32` | `#F4F4F5` | `#A1A1AA` | accent `#E11D48` |

3. **`ClockSkin` Trait Contract:**
   - Defined in `plokplok-core` with zero rendering-crate dependencies:
     - `pub trait ClockSkin: Send + Sync`
     - `fn id(&self) -> SkinId`
     - `fn metadata(&self) -> &'static SkinMetadata`
     - `fn palette(&self) -> &'static SkinPalette { &self.metadata().palette }`
     - `fn effective_transition(&self, requested: TransitionMode) -> TransitionMode` (returns `requested` when `supports_flip_animation` is `true` or `requested != TransitionMode::Flip`; degrades `TransitionMode::Flip` to `TransitionMode::Fade` for non-flip skins).
   - `SkinId` itself implements `ClockSkin`, so metadata-only callers (such as configuration validation or CLI inspection) can query `ClockSkin` without pulling in `plokplok-render`, while `P2-S1` / `P2-S2` renderer implementations extend `ClockSkin` directly.

## 4. Data & Interface Contracts

### Crate Dependencies (`crates/plokplok-core/Cargo.toml`)
Lean, pure-Rust dependencies (declared in `[workspace.dependencies]` and inherited by `plokplok-core`):
- `serde = { version = "1", features = ["derive"] }`
- `toml = "0.8"`
- `directories = "6"`
- `chrono = { version = "0.4", default-features = false, features = ["clock", "std"] }` (used strictly for the thin `ClockDateTime::now_local()` system-time adapter; zero heavy features)

### Public Module Layout (`crates/plokplok-core/src/`)
- `lib.rs` — Crate root re-exporting public types/functions alongside existing `APP_NAME`, `APP_VERSION`, and `app_identity()`.
- `config.rs` — `AppConfig`, `TimeFormat`, `TransitionMode`, `MonitorMode`, range constants (`SCALE_MIN`, `SCALE_MAX`, `SCALE_DEFAULT`, `BRIGHTNESS_MIN`, `BRIGHTNESS_MAX`, `BRIGHTNESS_DEFAULT`), `sanitize`/`sanitized`, `scale_factor`, `brightness_factor`, resilient TOML `serialize_config` / `deserialize_config`.
- `persistence.rs` — `ConfigError`, `ConfigLoadStatus`, `ConfigLoadOutcome`, `CONFIG_FILE_NAME` (`"config.toml"`), `default_config_dir`, `default_config_path`, `load_config`, `load_config_from_path`, `save_config`, `save_config_to_path`, `reset_config`, `reset_config_at_path`.
- `clock.rs` — `ClockDateTime`, `Weekday`, `Meridiem`, `ClockSnapshot`, `ChangedFields`, `TransitionPhase`, `ClockTransition`, `PixelOffset`, motion constants (`FLIP_TOTAL_MS`, `FLIP_HALF_MS`, `CROSSFADE_MS`, `INSTANT_MS`), OLED constants (`OLED_SHIFT_DEFAULT_MAX_PX`, `OLED_SHIFT_HARD_LIMIT_PX`), and `oled_pixel_shift_offset` / `oled_pixel_shift_for_minute`.
- `skin.rs` — `RgbColor`, `SkinId`, `SkinKind`, `SkinPalette`, `SkinMetadata`, `ClockSkin` trait, `ALL_SKIN_IDS`, `ALL_SKINS`, and lookup helpers (`SkinId::from_slug`, `SkinId::slug`, `SkinId::metadata`).

### Sample Persisted `config.toml`
```toml
# PlokPlok configuration
skin_id = "classic_dark"
time_format = "12h"
show_seconds = false
show_date = false
scale = 100
brightness = 100
transition_mode = "flip"
monitor_mode = "all_displays"
oled_pixel_shift = false
```

## 5. Edge Cases, Error Handling & Security
- **Zero `unsafe` Code:** `crates/plokplok-core` MUST compile with zero `unsafe` blocks and zero warnings under `[workspace.lints]` + `-D warnings`.
- **Midnight / Noon & Boundary Time Formatting:**
  - `00:00:00` in `12h` → `"12"`, `"00"`, `"00"`, `AM`; in `24h` → `"00"`, `"00"`, `"00"`, `None`.
  - `12:00:00` in `12h` → `"12"`, `"00"`, `"00"`, `PM`; in `24h` → `"12"`, `"00"`, `"00"`, `None`.
  - `11:59:59` → `12:00:00` marks `hours`, `minutes`, `seconds` (if visible), and `meridiem` as changed.
  - `23:59:59` → `00:00:00` wraps cleanly in both `12h` (`11:59 PM` → `12:00 AM`) and `24h` (`23:59` → `00:00`).
- **Invalid `ClockDateTime` Fields:** `ClockDateTime::new(...)` clamps out-of-range fields safely (`month: 1..=12`, `day: 1..=31`, `hour: 0..=23`, `minute: 0..=59`, `second: 0..=59`, `millisecond: 0..=999`) so formatting and angle math can never divide by zero, index out of bounds, or panic.
- **Corrupted / Truncated / Non-UTF8 `config.toml`:** `load_config_from_path` catches I/O, UTF-8, and TOML parse errors gracefully, returning `AppConfig::default()` with an appropriate `ConfigLoadStatus` and plain diagnostic string without deleting or corrupting the user's file.
- **Atomic Write Temp-File Safety:** Temporary files are created with `create_new(true)` using a process-ID + monotonic atomic counter suffix in the target directory (preventing symlink/collision hazards and guaranteeing same-filesystem atomic rename). Failed writes remove the temporary file before returning an error.
- **Concurrent / Repeated Saves:** Sequential or concurrent calls to `save_config_to_path` use distinct atomic counter suffixes so sibling temporary filenames never collide.
- **Token Drift Prevention:** An automated integration test in `crates/plokplok-core/tests/tokens_parity.rs` verifies that all 6 skin IDs, display names, color hex strings, and motion timing constants (`flipTotalMs`, `flipHalfMs`, `crossfadeMs`) match `docs/design/tokens.json` verbatim.

## 6. Acceptance Criteria
- [ ] `AppConfig` covers all 9 documented settings (`skin_id`, `time_format`, `show_seconds`, `show_date`, `scale`, `brightness`, `transition_mode`, `monitor_mode`, `oled_pixel_shift`) with documented defaults, `PartialEq`/`Eq` support, and safe clamping (`scale: 50..=125`, `brightness: 20..=100`).
- [ ] Round-trip TOML serialization/deserialization and atomic file writes (`save_config_to_path`, `load_config_from_path`, `reset_config_at_path`) pass unit tests across default, custom, partial, unknown-key, out-of-range, invalid-enum, empty, and syntactically malformed TOML inputs without panicking or leaving orphaned temporary files.
- [ ] OS-standard configuration path resolution (`default_config_dir`, `default_config_path`) resolves `%APPDATA%\PlokPlok\config.toml` (Windows), `~/Library/Application Support/PlokPlok/config.toml` (macOS), and `$XDG_CONFIG_HOME/plokplok/config.toml` (Linux).
- [ ] Deterministic clock snapshot tests verify `12h` (unpadded hours + `AM`/`PM`) and `24h` (zero-padded hours, no meridiem) formatting across midnight (`00:00`), single-digit morning (`09:05`), noon (`12:00`), afternoon (`13:45`), and end-of-day (`23:59`), optional seconds/date formatting, and analog hand angles.
- [ ] Deterministic transition tests verify `Flip` (`280ms` / `140ms` top-fold & bottom-unfold cubic-bezier phases), `Fade` (`180ms` linear crossfade), `Instant` (`0ms` immediate idle), and no-op behavior when `show_seconds` is `false` and only seconds change.
- [ ] Deterministic OLED pixel-shift tests verify `(0, 0)` when disabled, strict `[-max, +max]` bounding (`<= ±24px`), intra-minute stability across all 60 seconds, and subtle minute-to-minute step size (`<= 4px` at default `16px` bound) over a full 24-hour cycle (`1440` minutes).
- [ ] Shared `ClockSkin` trait and `ALL_SKINS` catalog expose all 6 curated skins in canonical order with an automated parity test verifying every skin ID, display name, hex color token, and motion constant matches `docs/design/tokens.json` verbatim, plus unit tests verifying `RgbColor::dimmed` preserves `#000000` pure black.
- [ ] `atool verify P1-S3 --json` passes all configured checks (`cargo test --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace --all-targets`, `cargo build --workspace`) with zero warnings and zero errors.

## 7. Open Questions & Ambiguities
None — all ambiguities resolved.
