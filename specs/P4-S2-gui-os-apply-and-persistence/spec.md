---
artifact: spec
status: approved
version: 2
updated_at: '2026-12-28T05:11:49Z'
upstream_hashes:
  project_context: 705b3c337820bd253650c309d12f93022b0499e3d272978c94fe56841cea9f7c
  design: 34f4b2cfdb63e3fa9758247347aa5909a238792d65da98c13c007830defadd1b
---

# Specification: P4-S2 — Dirty-State Persistence, OS Screensaver Apply Flow & Status Feedback

## 1. Traceability
- **Roadmap Phase:** `PHASE-4` (Compact Native Management GUI (`iced`))
- **Specification ID:** `P4-S2`
- **Depends On:** `P3-S2` (`IMPLEMENTED`), `P3-S3` (`IMPLEMENTED`), `P4-S1` (`IMPLEMENTED`)
- **Project Context References:** Section 4.1 (TOML Persisted Customization Controls), Section 4.2 (End-to-End User Workflow & Screensaver Runtime Behavior), Section 4.3 (Compact Management Interface & Preview Experience), Section 5 (Technology Stack & Architectural Constraints), Section 6 (External Integrations & Interfaces)
- **Design System References:** `docs/design/design-system.md` Sections 3.1, 5.3, 6, 7, 9; `docs/design/tokens.json`; `ADR-002`, `ADR-004`, `ADR-006`

## 2. Objective & Scope

Wire the anchored management GUI footer and header status pill built in `P4-S1` to atomic `config.toml` persistence (`plokplok-core`) and native OS screensaver integration (`plokplok-screensaver`), completing the end-to-end PlokPlok user journey from customizing and previewing a clock skin to persisting settings atomically and activating PlokPlok as the active desktop screensaver with clear, plain-language status feedback.

### In Scope
- **Dirty-State Persistence & Controls Guardrails (`crates/plokplok-gui/src/state.rs`, `app.rs`):**
  - Pure normalized comparison (`draft_config != saved_config`) keeping **`Save & Apply`** and **`Reset`** disabled whenever draft settings match persisted state (and while an active save/apply operation is in flight).
  - Enabling **`Save & Apply`**, **`Reset`**, and the footer unsaved-changes indicator (warm amber dot + `"Unsaved changes"`) as soon as any setting differs from `saved_config`; restoring `saved_config`, clearing dirty state, and immediately refreshing the embedded preview on **`Reset`**.
  - Preventing concurrent save/apply runs (`is_saving` guard ignoring duplicate clicks or `Ctrl/Cmd+S` shortcuts while saving, switching the primary CTA label to `"Saving..."`).
  - Startup config load diagnostics: when `plokplok_core::load_config()` falls back from a corrupted or unreadable file (`CorruptedFallback` / `IoFallback`), start safely with defaults and surface a calm, plain-language `Warning` notice without altering disk state until the user explicitly saves.
- **Testable Cross-Platform System Bridge (`crates/plokplok-gui/src/os_bridge.rs`):**
  - Introduce a 100% safe pure-Rust `SystemBridge` trait (preserving `#![forbid(unsafe_code)]` in `plokplok-gui`; all platform FFI remains encapsulated in `plokplok-screensaver`) covering:
    1. Loading persisted `AppConfig` (`ConfigLoadOutcome`),
    2. Atomically persisting `AppConfig`,
    3. Querying live OS screensaver activation status (`OsScreensaverBadge::Active` / `NotSet`),
    4. Applying/registering PlokPlok with the native OS screensaver subsystem (`OsApplyOutcome`), and
    5. Launching the native OS Screen Saver settings panel (`OpenOsSettingsOutcome`).
  - Production `NativeSystemBridge` wired to `plokplok-core` (`load_config`, `save_config`) and `plokplok-screensaver` (`windows_os`, `macos_os`, `linux_os`), plus pure deterministic `execute_save_and_apply(...)` orchestration so every persistence, activation, partial-success, and failure path is exhaustively unit- and integration-tested without mutating the developer's host registry or home directory.
- **Two-Stage `Save & Apply` Execution Pipeline:**
  - **Stage 1 (Atomic Persistence):** Persists sanitized `AppConfig` atomically via `plokplok_core::save_config` (temp file + `sync_all` + rename). If persistence fails, preserves `draft_config` intact (`is_dirty()` remains `true`), skips Stage 2, and surfaces an actionable plain-language `Error` notice.
  - **Stage 2 (Native OS Activation):** Runs immediately after Stage 1 succeeds. Updates `saved_config` to the persisted config (`is_dirty()` becomes `false`), applies platform activation, refreshes the live header `OsScreensaverBadge`, and surfaces the appropriate semantic inline feedback banner (`Success`, `Warning`, or `Info`).
  - Offloaded onto a lightweight worker thread via `iced::Task::perform` + `oneshot` channel so the `iced` UI thread never stalls during disk sync or OS calls.
- **Live OS Status Pill & `Open OS Settings` Shortcut:**
  - Queries live read-only OS screensaver status on GUI launch, after `Save & Apply`, after `Open OS Settings`, and whenever the management window regains focus (`window::Event::Focused`) so external changes made in Windows/macOS/Linux system settings reflect accurately in the header pill (`Active` green dot vs. `Not Set` neutral dot).
  - Wires the footer **`Open OS Settings`** button across Windows (`open_windows_screensaver_settings`), macOS (`open_macos_screensaver_settings`), and Linux (safe non-shell launch of installed desktop screen-lock/screensaver settings utilities with a calm plain-language guidance fallback when none is installed).
- **Semantic Inline Feedback Banner (`theme.rs`, `state.rs`, `app.rs`):**
  - Add `NoticeKind::Success` styled with `palette.status_success` (`#22C55E` dark / `#16A34A` light) in `theme::notice_container` alongside `Info`, `Warning`, and `Error`.
  - Render active notices in a compact, dismissible full-width semantic inline banner directly above the footer hairline (with a crisp dismiss button and `Esc` dismissal) so messages remain fully legible at the minimum `620 × 440 px` window size without crowding or shifting the `52px` footer action buttons.
- **Automated Verification Suite (`crates/plokplok-gui/tests/`):**
  - Headless unit and integration tests covering dirty-state gating, `Reset` restoration, atomic temp-dir `config.toml` write + simulated relaunch persistence, all Windows/macOS/Linux apply/status/error outcomes via mock/temp bridges, `is_saving` concurrency guard, and zero technical jargon across every new static and dynamic user-facing feedback message.

### Out of Scope
- Adding a database, background daemon, or system tray icon.
- Adding Windows/macOS/Linux installer packaging scripts or CI/CD workflows (deferred to `P5-S1`).
- Adding screenshots/mockups, `README.md` rewrite, or the download website (deferred to `P5-S2` / `P5-S3`).
- Requiring administrator/root privileges for any GUI persistence or OS screensaver activation step.
- Exposing an unsaved-changes blocking modal popup on window close (v1 keeps the single-screen utility calm and compact; the footer unsaved-changes dot + `Reset` / `Save & Apply` remain the explicit dirty-state affordance).

## 3. Functional Requirements

### 3.1 Dirty-State Tracking, Reset & Startup Load
1. On startup, the GUI loads the persisted `AppConfig` via `SystemBridge::load_config()` (which calls `plokplok_core::load_config()` in production) and initializes both `saved_config` and `draft_config` to the sanitized result, guaranteeing `is_dirty() == false` on clean launch.
2. When startup load status is `ConfigLoadStatus::CorruptedFallback` or `ConfigLoadStatus::IoFallback`, `AppState` initializes with safe defaults and sets a `NoticeKind::Warning` inline notice in plain language (`"Saved settings could not be read, so default settings are shown."`). `MissingUsingDefault` (first-time launch) and `Loaded` produce no startup warning.
3. On startup, the GUI queries `SystemBridge::query_os_status()` (read-only) to initialize `os_status` (`OsScreensaverBadge::Active` or `OsScreensaverBadge::NotSet`).
4. `AppState::is_dirty()` returns `true` if and only if `self.draft_config != self.saved_config` (exact normalized field equality across all 9 `AppConfig` fields; editing a value and changing it back to its saved value automatically returns `is_dirty()` to `false`).
5. **`Save & Apply` Gating:**
   - The `Save & Apply` footer button is disabled whenever `!self.is_dirty() || self.is_saving`.
   - Triggering `Message::SaveAndApply` (via click or `Ctrl/Cmd+S`) while `!self.is_dirty() || self.is_saving` MUST be a pure no-op (`StateEffect::None`).
   - While `is_saving == true`, the button displays `"Saving..."` (`copy::SAVING`) with uniform `36px` height.
6. **`Reset` Gating:**
   - The `Reset` footer button is disabled whenever `!self.is_dirty() || self.is_saving`.
   - Clicking `Reset` restores `self.draft_config = self.saved_config.clone()`, clears `self.notice`, returns `is_dirty()` to `false`, and emits `StateEffect::RefreshPreview` so the embedded clock immediately reverts to the persisted configuration.
7. **Footer Unsaved Indicator:** When `is_dirty() && !is_saving`, the footer displays the warm amber indicator dot (`status.warning`) + `"Unsaved changes"` beside `Reset`. Once saved or reset, the indicator disappears cleanly.

### 3.2 Two-Stage `Save & Apply` Pipeline
8. When `Message::SaveAndApply` runs while `is_dirty() && !is_saving`:
   - `AppState` sets `is_saving = true`, clears any stale notice, and emits `StateEffect::SaveAndApplyRequested(self.draft_config.clone().sanitized())`.
   - The GUI runtime executes `execute_save_and_apply(&NativeSystemBridge, &config)` on a worker thread and delivers `Message::SaveAndApplyFinished(outcome)` back to `AppState::apply`.
9. **Stage 1 — Atomic Config Save:**
   - `SystemBridge::save_config(&config)` writes `config` atomically to the OS standard config path (`%APPDATA%\PlokPlok\config.toml`, `~/Library/Application Support/PlokPlok/config.toml`, or `$XDG_CONFIG_HOME/plokplok/config.toml`) via `plokplok_core::save_config`.
   - On failure (`SaveAndApplyOutcome::SaveFailed { message }`):
     - `is_saving` resets to `false`.
     - `saved_config` is **not** modified and `draft_config` is **preserved** (`is_dirty()` remains `true` so the user loses zero edits and can retry).
     - `notice` is set to `InlineNotice { kind: NoticeKind::Error, text: message }`.
     - Stage 2 is **not** executed.
10. **Stage 2 — Native OS Activation (only after Stage 1 succeeds):**
    - Because settings are now atomically persisted on disk, `saved_config` updates to `applied_config` (sanitized), `is_saving` resets to `false`, and `os_status` updates to the freshly queried `OsScreensaverBadge`.
    - Note: if the user edited another control while `is_saving` was in flight, `draft_config` is **not** overwritten by `applied_config`; only `saved_config` updates, so `is_dirty()` accurately remains `true` for the newer edit.
    - Platform behavior in `NativeSystemBridge::apply_os_screensaver`:
      - **Windows (`#[cfg(windows)]`):**
        - Resolves installed `PlokPlok.scr` via `plokplok_screensaver::resolve_installed_scr_path()`.
        - If found: calls `register_windows_screensaver(&scr_path)` (per-user `HKCU\Control Panel\Desktop` + `SystemParametersInfoW`, zero admin elevation), re-queries `query_windows_screensaver_status()`, and returns:
          - `Applied { badge: Active, message: "Saved and applied to Windows Screen Saver." }` when `status.is_plokplok_active == true`.
          - `SavedNeedsOsAction { badge, message: "Settings saved. Open OS Settings to confirm PlokPlok as your screensaver." }` if registration succeeded but status could not confirm active.
          - `OsApplyFailed { badge, message: "Settings saved, but Windows Screen Saver could not be updated. Open OS Settings to choose PlokPlok." }` if registration returned an error.
        - If `PlokPlok.scr` is not found on disk (e.g., running unpacked from a dev build): re-queries status and returns `SavedNeedsOsAction { badge, message: "Settings saved. Install PlokPlok to activate it in Windows Screen Saver." }`.
      - **macOS (`#[cfg(target_os = "macos")]`):**
        - Queries `query_macos_screensaver_status()`.
        - If not installed yet, scans `resolve_macos_saver_source_candidates(&current_exe)` for a valid staged bundle and installs it per-user via `install_macos_saver_bundle(&candidate)` into `~/Library/Screen Savers/PlokPlok.saver` (zero root privileges).
        - Re-queries `query_macos_screensaver_status()`.
        - If `status.is_active == Some(true)` → `Applied { badge: Active, message: "Saved and active in macOS Screen Saver." }`.
        - Else if `status.is_installed` → `SavedNeedsOsAction { badge: NotSet, message: "Settings saved. Open OS Settings to choose PlokPlok as your screensaver." }`.
        - Else → `OsApplyFailed { badge: NotSet, message: "Settings saved, but the macOS screensaver bundle was not found. Reinstall PlokPlok to enable it." }`.
      - **Linux (`#[cfg(target_os = "linux")]`):**
        - Resolves user-scoped XDG paths via `resolve_linux_xdg_paths` (`$HOME`, `$XDG_CONFIG_HOME`, `$XDG_DATA_HOME`), queries `query_linux_integration_status()`, installs/updates the user-scoped application entry (`install_desktop_entry_in`) and idle autostart entry (`install_autostart_idle_in` with `DEFAULT_LINUX_IDLE_TIMEOUT_SECS` and `status.recommended_backend`) using resolved `plokplok` / `plokplok-screensaver` executable paths (zero root privileges), and re-queries `query_linux_integration_status()`.
        - If both desktop and autostart entries are installed → `Applied { badge: Active, message: "Saved and configured to start when idle." }`.
        - If installing XDG files fails → `OsApplyFailed { badge, message: "Settings saved, but automatic idle setup could not be updated." }`.
    - `AppState` maps `OsApplyOutcome` to semantic inline notices:
      - `Applied` → `NoticeKind::Success`
      - `SavedNeedsOsAction` → `NoticeKind::Info` (when installed/waiting for user choice in OS Settings) or `NoticeKind::Warning` (when screensaver binary/bundle is missing) — represented explicitly via `OsApplyOutcome` variants so UI tone is deterministic.
      - `OsApplyFailed` → `NoticeKind::Warning` (because settings *were* saved cleanly on disk while OS activation needs user attention).

### 3.3 Live OS Status Pill & `Open OS Settings`
11. **`NativeSystemBridge::query_os_status()` (read-only, never panics, never mutates OS state):**
    - **Windows:** `Active` iff `query_windows_screensaver_status()` returns `Ok(s)` with `s.is_plokplok_active == true`; otherwise `NotSet`.
    - **macOS:** `Active` iff `query_macos_screensaver_status()` returns `Ok(s)` with `s.is_active == Some(true)`; otherwise `NotSet`.
    - **Linux:** `Active` iff `query_linux_integration_status()` returns `Ok(s)` with `s.desktop_entry_installed && s.autostart_entry_installed`; otherwise `NotSet`.
12. **Window-Focus Status Refresh:** When the management window regains focus (`window::Event::Focused`), the GUI triggers a lightweight read-only status refresh (`Message::OsStatusRefreshed(badge)`) so changes made externally in Windows Screen Saver Settings, macOS System Settings, or Linux desktop settings immediately update the header status pill.
13. **`Open OS Settings` Footer Button:**
    - Always enabled (independent of dirty state) so users can inspect or adjust OS idle timeout at any time.
    - Runs off the UI thread and dispatches `Message::OpenOsSettingsFinished { result, refreshed_status }`.
    - **Windows:** calls `open_windows_screensaver_settings()`.
    - **macOS:** calls `open_macos_screensaver_settings()`.
    - **Linux:** checks known desktop screen-lock/screensaver settings executables directly via `Command::new` (zero shell invocation): `gnome-control-center` (`["screen"]`), `systemsettings` (`["kcm_screenlocker"]`), `xfce4-screensaver-preferences` (`[]`), `xscreensaver-settings` (`[]`). If one launches cleanly, succeeds quietly; if none is available on the user's desktop environment, returns a calm informational guidance message (`"Adjust idle timing in your desktop Power or Screen Lock settings."`) rendered as `NoticeKind::Info`.
    - On launch failure on Windows/macOS: surfaces `NoticeKind::Error` with plain-language feedback (`"Could not open your system screensaver settings."`).

### 3.4 Semantic Inline Notice Banner & Zero-Jargon Copy
14. `NoticeKind` includes `Success`, `Info`, `Warning`, and `Error`, styled via `theme::notice_container`:
    - `Success` → `palette.status_success` (`#22C55E` dark / `#16A34A` light)
    - `Info` → `palette.text_secondary` / neutral elevated tint with readable primary/secondary contrast
    - `Warning` → `palette.status_warning` (`#F59E0B` dark / `#D97706` light)
    - `Error` → `palette.status_danger` (`#EF4444` dark / `#DC2626` light)
15. Whenever `state.notice` is `Some(notice)`, render a compact, full-width dismissible banner directly above the footer hairline (with text on the left and a compact `"Dismiss"` / `"×"` button on the right, also dismissible via `Escape`) so the `52px` footer action bar (`Reset`, unsaved dot, `Open OS Settings`, `Save & Apply`) never wraps, clips, or shifts at `620 × 440 px` minimum window bounds.
16. Every static label and dynamic notice string in `plokplok-gui` MUST use clear, plain everyday language with **zero** technical jargon (forbidden terms include `toml`, `config.toml`, `registry`, `hkcu`, `win32`, `spi_`, `.scr`, `.saver`, `xdg`, `hwnd`, `objc2`, `tiny-skia`, `winit`, `softbuffer`, `wgpu`, `stderr`, `rgba`, `cli`, `syscall`).

## 4. Data & Interface Contracts

### 4.1 New Module: `crates/plokplok-gui/src/os_bridge.rs`
```rust
/// Outcome of applying PlokPlok to the host operating system's screensaver subsystem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OsApplyOutcome {
    /// Settings saved and OS screensaver confirmed active.
    Applied {
        badge: OsScreensaverBadge,
        message: String,
    },
    /// Settings saved cleanly, but a user step or installation is needed in OS settings.
    NeedsUserAction {
        badge: OsScreensaverBadge,
        kind: NoticeKind, // Info or Warning
        message: String,
    },
    /// Settings saved cleanly, but automated OS registration returned an error.
    Failed {
        badge: OsScreensaverBadge,
        message: String,
    },
}

/// Complete outcome of the two-stage `Save & Apply` pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveAndApplyOutcome {
    /// Stage 1 failed; disk config unchanged, draft preserved.
    SaveFailed { message: String },
    /// Stage 1 succeeded atomically; Stage 2 produced `os_outcome`.
    Saved {
        applied_config: AppConfig,
        os_outcome: OsApplyOutcome,
    },
}

/// Result of clicking `Open OS Settings`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenOsSettingsOutcome {
    /// `Ok(None)` = settings opened silently; `Ok(Some(msg))` = informational guidance;
    /// `Err(msg)` = plain-language error notice.
    pub result: Result<Option<String>, String>,
    pub refreshed_status: OsScreensaverBadge,
}

/// Pure-Rust injectable bridge isolating persistence and OS screensaver actions for testing.
pub trait SystemBridge {
    fn load_config(&self) -> ConfigLoadOutcome;
    fn save_config(&self, config: &AppConfig) -> Result<(), String>;
    fn query_os_status(&self) -> OsScreensaverBadge;
    fn apply_os_screensaver(&self, config: &AppConfig) -> OsApplyOutcome;
    fn open_os_settings(&self) -> OpenOsSettingsOutcome;
}
```
- `pub fn execute_save_and_apply(bridge: &dyn SystemBridge, config: &AppConfig) -> SaveAndApplyOutcome`
- `pub fn format_config_save_error(err: &ConfigError) -> String` (strictly plain-language, zero raw OS paths or TOML terminology)
- `pub struct NativeSystemBridge;` implementing `SystemBridge` cleanly across `windows`, `macos`, and `linux`.
- Pure helper functions for cross-platform classification (testable on every host OS without running platform FFI):
  - `pub fn classify_windows_apply(scr_found: bool, register_ok: bool, status_active: bool) -> OsApplyOutcome`
  - `pub fn classify_macos_apply(installed: bool, is_active: Option<bool>, install_attempted_ok: bool) -> OsApplyOutcome`
  - `pub fn classify_linux_apply(desktop_ok: bool, autostart_ok: bool) -> OsApplyOutcome`

### 4.2 Extensions to `crates/plokplok-gui/src/state.rs`
- Extend `NoticeKind`: add `Success`.
- Extend `AppState`:
  - Add `pub is_saving: bool` (defaults `false`).
  - Add `pub fn from_load_outcome(outcome: ConfigLoadOutcome, os_status: OsScreensaverBadge) -> Self` (surfaces warning notice on `CorruptedFallback` / `IoFallback` while keeping `is_dirty() == false`).
  - Add `pub fn load_with_bridge(bridge: &dyn SystemBridge) -> Self` (and keep `AppState::load_initial()` delegating to `NativeSystemBridge`).
  - Add `pub fn can_save(&self) -> bool` (`self.is_dirty() && !self.is_saving`) and `pub fn can_reset(&self) -> bool` (`self.is_dirty() && !self.is_saving`).
- Extend `Message`:
  - `SaveAndApplyFinished(SaveAndApplyOutcome)`
  - `OpenOsSettingsFinished(OpenOsSettingsOutcome)`
  - `RefreshOsStatus`
  - `OsStatusRefreshed(OsScreensaverBadge)`
- Extend `StateEffect`:
  - `RefreshOsStatus` (when window regains focus)
- Extend `copy`:
  - `SAVING: &str = "Saving..."`
  - `DISMISS: &str = "Dismiss"`
  - Include all new static labels in `copy::ALL_STATIC_LABELS` for automated jargon audits.

### 4.3 No New External Dependencies
- Zero new crates added to root `Cargo.toml` or `crates/plokplok-gui/Cargo.toml` — `P4-S2` builds strictly on existing `plokplok-core`, `plokplok-screensaver`, and `iced` workspace dependencies.

## 5. Edge Cases, Error Handling & Security
- **Preserving User Edits on Disk Save Failure:** If `save_config` returns an error (e.g., read-only directory or unavailable config folder), `saved_config` stays unchanged, `draft_config` stays intact, `is_dirty()` remains `true`, and `Save & Apply` remains enabled for retry.
- **Edits Made While Saving:** If a user changes a control during an async `Save & Apply`, `SaveAndApplyFinished` updates only `saved_config` to `applied_config` and never overwrites `draft_config`; thus `is_dirty()` naturally remains `true` for the newer unsaved edit.
- **Duplicate Save Protection:** Rapidly clicking `Save & Apply` or pressing `Ctrl/Cmd+S` twice while `is_saving == true` is ignored until the in-flight operation settles.
- **Partial Success Clarity:** If atomic config persistence succeeds but OS screensaver registration cannot complete (e.g., Windows dev run without `PlokPlok.scr`, or macOS Sonoma requiring explicit selection in System Settings), the UI honestly marks settings as saved (`is_dirty() == false`) while surfacing a clear plain-language `Info` or `Warning` notice guiding the user to `Open OS Settings` — never falsely claiming `"Active"` when the OS reports `Not Set`.
- **Zero Privilege Escalation & Zero Shell Injection:** All OS registration, XDG file installation, and settings launches remain strictly per-user (zero UAC/sudo/root prompts) and invoke binaries directly via `Command::new` without shell interpolation (`cmd /C` or `sh -c` forbidden).
- **Zero Unsafe Code in `plokplok-gui`:** `#![forbid(unsafe_code)]` remains strictly enforced in `crates/plokplok-gui/src/lib.rs`.
- **Host-Safe Testing:** Automated tests MUST NEVER mutate the developer's live `%APPDATA%\PlokPlok\config.toml`, Windows Registry (`HKCU\Control Panel\Desktop`), `~/Library/Screen Savers`, or `~/.config/autostart`. All persistence tests write strictly into unique per-test temporary directories cleaned up via RAII `Drop`.

## 6. Acceptance Criteria
- [ ] Pure state unit tests confirm `Save & Apply` and `Reset` remain disabled when `draft_config == saved_config`, enable immediately on any setting change, re-disable if the user manually reverts the change back to the saved value, and `Reset` restores `saved_config` + refreshes the preview.
- [ ] Concurrency guard tests confirm `is_saving` blocks duplicate `Save & Apply` / `Ctrl+S` triggers and preserves any newer `draft_config` edits made while a save is in flight.
- [ ] Integration tests using a temporary `config.toml` path confirm `Save & Apply` writes settings atomically (zero leftover temp files) and a simulated next launch (`load_with_bridge`) restores the exact persisted settings with `is_dirty() == false`.
- [ ] Error-path tests confirm a failed Stage 1 config save leaves `saved_config` unchanged, keeps `draft_config` and `is_dirty() == true` intact, skips Stage 2 OS apply, and displays a plain-language `NoticeKind::Error` banner.
- [ ] Cross-platform classification and mock-bridge tests cover Windows, macOS, and Linux success (`Active` + `NoticeKind::Success`), manual-step (`Info`/`Warning`), OS apply failure (`Warning` while preserving saved state), and `Open OS Settings` success/fallback/error paths without mutating host OS state.
- [ ] `NoticeKind::Success` uses `palette.status_success` in both Dark and Light themes, and the dismissible inline feedback banner renders cleanly without crowding the `52px` footer bar.
- [ ] Automated jargon audit confirms zero forbidden technical terms appear in any static label, startup load warning, save error, OS apply notice, or `Open OS Settings` message.
- [ ] `plokplok-gui` retains `#![forbid(unsafe_code)]`, adds zero external crates / zero `wgpu` dependency, and `atool verify P4-S2 --json` passes cleanly (`cargo test`, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check`, `cargo build`) with zero warnings.

## 7. Open Questions & Ambiguities
None — all ambiguities resolved.
