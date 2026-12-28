# Implementation Plan: P4-S2 — Dirty-State Persistence, OS Screensaver Apply Flow & Status Feedback

## 1. Technical Approach

### Architectural Design & Module Boundaries
- **Zero Unsafe Code & Zero New Dependencies:** `crates/plokplok-gui` preserves `#![forbid(unsafe_code)]` and adds zero external crates. All atomic `config.toml` operations flow through `plokplok_core::{load_config, save_config, ConfigError, ConfigLoadOutcome, ConfigLoadStatus}` and all native OS screensaver operations flow through `plokplok_screensaver::{windows_os, macos_os, linux_os}` — keeping platform FFI cleanly encapsulated in `plokplok-screensaver`.
- **Testable System Bridge (`crates/plokplok-gui/src/os_bridge.rs`):**
  - Introduces `SystemBridge` trait (`load_config`, `save_config`, `query_os_status`, `apply_os_screensaver`, `open_os_settings`), `OsApplyOutcome`, `SaveAndApplyOutcome`, and `OpenOsSettingsOutcome`.
  - Extracts pure, deterministic orchestration (`execute_save_and_apply(&dyn SystemBridge, &AppConfig)`) and pure platform outcome classifiers (`classify_windows_apply`, `classify_macos_apply`, `classify_linux_apply`, `format_config_save_error`, `all_static_feedback_messages`) so every persistence, activation, partial-success, and error branch is tested cross-platform on every host OS without touching the live registry or home directory.
  - Implements `NativeSystemBridge` with clean `#[cfg(windows)]`, `#[cfg(target_os = "macos")]`, and `#[cfg(target_os = "linux")]` branches (plus a safe fallback for any other target) and non-shell `Command::new` launches for Linux desktop screen-lock/screensaver settings utilities.
- **Pure State Reducer Extensions (`crates/plokplok-gui/src/state.rs`):**
  - Adds `NoticeKind::Success`, `AppState::is_saving: bool`, `AppState::can_save()`, `AppState::can_reset()`, `AppState::from_load_outcome(...)`, and `AppState::load_with_bridge(...)`.
  - Extends `Message` with `SaveAndApplyFinished(SaveAndApplyOutcome)`, `OpenOsSettingsFinished(OpenOsSettingsOutcome)`, `RefreshOsStatus`, and `OsStatusRefreshed(OsScreensaverBadge)`, and `StateEffect` with `RefreshOsStatus`.
  - Enforces strict two-stage semantics:
    - `SaveAndApply` only fires when `can_save()` (`is_dirty() && !is_saving`); duplicate clicks or `Ctrl/Cmd+S` while saving are no-ops.
    - `ResetChanges` only fires when `can_reset()` (`is_dirty() && !is_saving`); restores `saved_config`, clears notices, and emits `StateEffect::RefreshPreview`.
    - On `SaveAndApplyOutcome::SaveFailed`, preserves `draft_config` and `saved_config` (`is_dirty()` remains `true`) and sets `NoticeKind::Error`.
    - On `SaveAndApplyOutcome::Saved { applied_config, os_outcome }`, updates `saved_config = applied_config` **without overwriting `draft_config`** (so any concurrent edit made during the worker run stays dirty), updates `os_status`, and sets the corresponding `NoticeKind::{Success, Info, Warning}` notice.
- **Non-Blocking `iced` Shell & Semantic Feedback Banner (`crates/plokplok-gui/src/theme.rs`, `app.rs`):**
  - Updates `theme::notice_container` to style `NoticeKind::Success` with `palette.status_success` (`#22C55E` dark / `#16A34A` light) matching `docs/design/tokens.json` (`ui.dark.status.success` & `ui.light.status.success`).
  - Wires `PlokPlokGui::new` to `AppState::load_with_bridge(&NativeSystemBridge)` so startup reflects persisted `config.toml` and live OS `Active` / `Not Set` status immediately.
  - Offloads `SaveAndApplyRequested`, `OpenOsSettingsRequested`, and `RefreshOsStatus` onto worker threads using `iced::Task::perform` + `iced::futures::channel::oneshot` (matching `P4-S1`'s fullscreen preview pattern so the UI thread never blocks).
  - Subscribes to `iced::event::listen_with` for `window::Event::Focused` to dispatch `Message::RefreshOsStatus` automatically when the user switches back from OS Screen Saver Settings.
  - Renders active notices in a compact, full-width, dismissible semantic banner directly above the footer hairline (with a crisp `"Dismiss"` button and `Esc` dismissal) so the `52px` footer bar (`Reset`, unsaved dot + `"Unsaved changes"`, `Open OS Settings`, `Save & Apply` / `"Saving..."`) maintains uniform `36px` button heights with zero clipping or overflow down to `620 × 440 px`.

### UI Component & Design System Alignment
- Follows `docs/design/design-system.md` Sections 3.1, 5.3, 6, 7, and 9 (`Horological Minimalism`, no external preferred design skill configured).
- Strict plain-language copy across all static labels and dynamic feedback strings (audited automatically against the expanded forbidden technical jargon list).

## 2. Planned File Changes

### Create
- `crates/plokplok-gui/src/os_bridge.rs` — `SystemBridge` trait, `OsApplyOutcome`, `SaveAndApplyOutcome`, `OpenOsSettingsOutcome`, `execute_save_and_apply`, `format_config_save_error`, pure cross-platform outcome classifiers, `NativeSystemBridge`, and focused unit tests.

### Modify
- `crates/plokplok-gui/src/state.rs` — Add `NoticeKind::Success`, `is_saving`, `can_save()`, `can_reset()`, `from_load_outcome`, `load_with_bridge`, new `Message` / `StateEffect` variants, `copy::SAVING` / `copy::DISMISS`, and reducer unit tests covering dirty gating, concurrency guard, save failure preservation, and concurrent edits during save.
- `crates/plokplok-gui/src/theme.rs` — Add `NoticeKind::Success` styling (`palette.status_success`) and crisp `notice_dismiss_button` helper matching Horological Minimalism Dark and Light tokens.
- `crates/plokplok-gui/src/app.rs` — Initialize via `AppState::load_with_bridge(&NativeSystemBridge)`, execute `SaveAndApplyRequested` / `OpenOsSettingsRequested` / `RefreshOsStatus` via non-blocking worker threads, listen for `window::Event::Focused` status refresh, display `"Saving..."` when `is_saving`, and render the dismissible semantic inline feedback banner above the footer hairline.
- `crates/plokplok-gui/src/lib.rs` — Declare `pub mod os_bridge;` and re-export the new bridge/outcome types cleanly.
- `crates/plokplok-gui/tests/gui_contract.rs` — Add headless integration tests covering atomic temp-dir `config.toml` persistence & simulated relaunch, full `SystemBridge` mock matrix (Windows/macOS/Linux apply/status/error/open-settings), `NoticeKind::Success` theme parity, and expanded zero-jargon copy audit covering every new static and dynamic feedback message.

## 3. Data & Migration Plan
- **None.** `P4-S2` uses the existing `AppConfig` schema and atomic `config.toml` persistence API established in `P1-S3` (`plokplok-core`) with zero schema modifications.

## 4. Verification & Test Strategy

| Acceptance Criterion (`spec.md` §6) | Automated Verification |
|---|---|
| Dirty-state gating (`Save & Apply` / `Reset` disabled when clean, enabled on edit, re-disabled on revert, `Reset` restores + refreshes preview) | Unit tests in `crates/plokplok-gui/src/state.rs` + contract test in `crates/plokplok-gui/tests/gui_contract.rs` |
| `is_saving` concurrency guard & concurrent draft edit preservation | Unit tests in `crates/plokplok-gui/src/state.rs` verifying duplicate `SaveAndApply` no-op and newer `draft_config` retention |
| Atomic `config.toml` write (zero leftover temp files) & relaunch persistence | Temp-dir RAII integration test in `crates/plokplok-gui/tests/gui_contract.rs` using `save_config_to_path` + `load_config_from_path` via a `FileBackedMockOsBridge` |
| Stage 1 failure preserves `draft_config`, keeps `is_dirty() == true`, skips Stage 2, surfaces `NoticeKind::Error` | Unit tests in `os_bridge.rs` + integration test in `gui_contract.rs` verifying `apply_os_screensaver` call count == 0 on save failure |
| Cross-platform Windows/macOS/Linux apply, status, and `Open OS Settings` outcomes without mutating host OS | Pure classifier tests in `os_bridge.rs` + mock `SystemBridge` integration tests in `gui_contract.rs` |
| `NoticeKind::Success` uses `status.success` in Dark/Light & clean inline banner layout | Token/style test in `gui_contract.rs` verifying `theme::notice_container` colors for `Success`/`Info`/`Warning`/`Error` in both themes |
| Zero technical jargon in all static + dynamic GUI feedback messages | Expanded jargon audit test in `gui_contract.rs` covering `copy::ALL_STATIC_LABELS`, startup warnings, `format_config_save_error`, all platform apply outcomes, and `Open OS Settings` feedback |
| `#![forbid(unsafe_code)]`, zero new crates / zero `wgpu`, clean workspace checks | `cargo tree -p plokplok-gui -i wgpu` + `atool verify P4-S2 --json` (`test`, `fmt --check`, `clippy -D warnings`, `check`, `build`) |
