---
artifact: spec
status: approved
version: 2
updated_at: '2026-12-28T04:33:39Z'
upstream_hashes:
  project_context: 705b3c337820bd253650c309d12f93022b0499e3d272978c94fe56841cea9f7c
  design: 34f4b2cfdb63e3fa9758247347aa5909a238792d65da98c13c007830defadd1b
---

# Specification: P3-S2 — Native Windows `.scr` Screensaver Contract & OS Registration

## 1. Traceability
- **Roadmap Phase:** `PHASE-3` (Cross-Platform Screensaver Runtime & Native OS Integration)
- **Specification ID:** `P3-S2` (`windows-native-scr-integration`)
- **Depends On:**
  - `P1-S2` (`IMPLEMENTED` — multi-size `assets/icons/windows/plokplok.ico`)
  - `P3-S1` (`IMPLEMENTED` — `plokplok-screensaver` runtime, `TickScheduler`, `CliAction`, `ClockRenderer` / `RenderSurface::copy_bgra8`)
- **Project Context References:**
  - Section 4.4 (Official Branding & End-to-End Icon Consistency — `.ico` embedded in `.exe` and `.scr` binaries)
  - Section 5 (Technology Stack & Architectural Constraints — pure Rust, CPU-first rendering, minimal Win32 API surface, Windows 10+ with best-effort Windows 7/8.1 compatibility)
  - Section 6 (External Integrations & Interfaces — Windows `.scr` CLI contract `/s`, `/c`, `/p <HWND>` and Screen Saver Registry/SPI activation)
- **Design System References:**
  - Section 2 (Required Platform Assets — Windows multi-size `plokplok.ico` embedded into `.exe` and `.scr` binaries)
  - Section 8 (Motion & Micro-Interactions — 0% idle render CPU rule applied to `/p <HWND>` preview timer as well as fullscreen runtime)

## 2. Objective & Scope

Implement native Windows `.scr` screensaver integration in `crates/plokplok-screensaver` (plus matching Windows PE icon/metadata embedding in `crates/plokplok-gui`) so PlokPlok operates as a first-class Windows screensaver supporting standard `/s`, `/c`, and `/p <HWND>` invocations, displays the official PlokPlok icon in File Explorer and Task Manager, renders a live CPU-first mini-preview inside Windows Screen Saver Settings, and provides safe Registry/`SystemParametersInfo` helpers for querying and activating `PlokPlok.scr`.

### In Scope
- **Standard Windows `.scr` CLI Contract (`crates/plokplok-screensaver/src/cli.rs` + `windows_args.rs`):**
  - Cross-platform, unit-testable parsing of all standard Windows screensaver flag formats (case-insensitive, `/` or `-` prefix):
    - `/s`, `/S`, `-s`, `-S` → fullscreen screensaver (`ScreensaverMode::Normal`).
    - `/c`, `/C`, `-c`, `-C`, `/c:<HWND>`, `/C:<HWND>`, `-c:<HWND>`, `/c <HWND>`, `/C <HWND>` → launch configuration UI (`Configure { parent_hwnd: Option<usize> }`).
    - `/p <HWND>`, `/P <HWND>`, `-p <HWND>`, `/p:<HWND>`, `/P:<HWND>`, `/l <HWND>`, `/L <HWND>`, `/l:<HWND>` → live child-window preview inside Windows Screen Saver Settings (`EmbedPreview { parent_hwnd: usize }`).
    - **No-argument fallback:** When invoked with zero arguments as a `.scr` executable (i.e. `argv[0]` ends with `.scr`, case-insensitive), route to `Configure { parent_hwnd: None }` per Microsoft's `.scr` specification; when invoked with zero arguments as a non-`.scr` binary (`plokplok-screensaver.exe` / `plokplok-screensaver`), preserve `P3-S1` fullscreen launch behavior.
  - Full backward compatibility with all `P3-S1` CLI flags (`--preview`, `--config`, `--skin`, `--12h`/`--24h`, `--seconds`/`--no-seconds`, `--date`/`--no-date`, `--scale`, `--brightness`, `--transition`, `--monitors`, `--oled-shift`/`--no-oled-shift`, `-h`/`--help`, `-V`/`--version`).
- **Embedded `/p <HWND>` Child-Window Live Preview (`crates/plokplok-screensaver/src/windows_preview.rs`):**
  - `#[cfg(windows)]`-gated Win32 child-window (`WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS`) hosted inside the `<HWND>` supplied by Windows Screen Saver Settings (`desk.cpl`).
  - Reuses `plokplok_render::ClockRenderer`, `RenderSurface::copy_bgra8`, and `TickScheduler` to paint live ticking frames via GDI `StretchDIBits` (`BI_RGB` top-down 32-bit BGRA — zero GPU/DirectX/WebView dependency, compatible with Windows 7/8.1/10/11).
  - Driven by dynamic Win32 `SetTimer` aligned with `TickScheduler::poll` (zero active CPU redraws while static, smooth `<= 16ms` animation during flip/fade, bounded parent-liveness check so closing the parent dialog terminates cleanly with zero zombie processes).
  - Does **not** dismiss on mouse movement or keypresses inside the preview box; exits cleanly on `WM_CLOSE`, `WM_DESTROY`, or parent window destruction.
- **`/c` Configuration UI Handoff (`crates/plokplok-screensaver/src/windows_config.rs`):**
  - Pure, cross-platform testable executable path resolver locating `plokplok.exe` (sibling of the running `.scr`/`.exe`, standard install directories `%LOCALAPPDATA%\Programs\PlokPlok\plokplok.exe` and `%ProgramFiles%\PlokPlok\plokplok.exe`, and `PATH` fallback).
  - Spawns the PlokPlok management GUI cleanly without modifying `config.toml`; returns a plain-language error if no GUI binary can be located.
- **Windows PE Icon & Version Metadata Embedding (`build.rs`):**
  - Add `winresource` (`0.1`) under `[target.'cfg(windows)'.build-dependencies]` in `crates/plokplok-screensaver/Cargo.toml` and `crates/plokplok-gui/Cargo.toml`.
  - Embed `assets/icons/windows/plokplok.ico` and PE `VERSIONINFO` metadata (`ProductName = "PlokPlok"`, `FileDescription`, `LegalCopyright`, version from workspace `Cargo.toml`) into both Windows binaries.
  - Suppress the console flash on Windows release builds of `plokplok-screensaver` (`#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]`) so Windows `/s`, `/c`, and `/p` activations never flash a black terminal window.
  - Deterministic Windows PE resource verification test confirming `RT_GROUP_ICON`, `RT_ICON`, and `RT_VERSION` exist in the compiled binary.
- **Safe Windows Screen Saver Query & Registration Helpers (`crates/plokplok-screensaver/src/windows_os.rs`):**
  - Cross-platform status/error types (`WindowsScreensaverStatus`, `WindowsOsError`) and pure path-matching/discovery helpers (`is_plokplok_scr_path`, `resolve_installed_scr_path`) testable on all OSes.
  - `#[cfg(windows)]` helpers backed by minimal `windows-sys` features (no administrator elevation required; per-user `HKCU\Control Panel\Desktop`):
    - `query_windows_screensaver_status()` reading `HKCU\Control Panel\Desktop\SCRNSAVE.EXE`, `SPI_GETSCREENSAVEACTIVE`, and `SPI_GETSCREENSAVETIMEOUT`.
    - `register_windows_screensaver(scr_path: &Path)` validating `scr_path` exists and has a `.scr` extension, writing `HKCU\Control Panel\Desktop\SCRNSAVE.EXE`, activating via `SystemParametersInfoW(SPI_SETSCREENSAVEACTIVE, 1, ..., SPIF_UPDATEINIFILE | SPIF_SENDCHANGE)`, and setting a safe default `ScreenSaveTimeOut` (`600`s) only if currently unset or `0` (preserving any existing user timeout).
    - `open_windows_screensaver_settings()` launching `control.exe desk.cpl,,@screensaver`.

### Out of Scope
- NSIS `.exe` installer script, Start Menu/Desktop shortcuts, and copying `PlokPlok.scr` into Windows installation directories (covered in `P5-S1`).
- macOS `.saver` `objc2` FFI bundle and Linux X11/Wayland idle-daemon helpers (covered in `P3-S3`).
- Compact `iced` management GUI UI screens and wiring the `Save & Apply` / `Open OS Settings` buttons (covered in `P4-S1` and `P4-S2`, which will directly consume the `P3-S2` public APIs).
- System-wide `HKLM` or elevated UAC registry writes (strictly per-user `HKCU` only).

## 3. Functional Requirements

1. **Windows `.scr` Argument Parsing (`windows_args.rs` & `cli.rs`):**
   - Must parse Windows screensaver flags case-insensitively with either `/` or `-` prefix:
     - `/s`, `/S`, `-s`, `-S` → `CliAction::Run(CliRunOptions { mode: ScreensaverMode::Normal, .. })`.
     - `/c`, `/C`, `-c`, `-C` → `CliAction::Configure { parent_hwnd: None }`.
     - `/c:<HWND>`, `/C:<HWND>`, `-c:<HWND>` → `CliAction::Configure { parent_hwnd: Some(hwnd) }` where `<HWND>` parses as a base-10 `usize` (returning `CliError::InvalidValue` if non-numeric or empty after `:`).
     - `/c <HWND>`, `/C <HWND>` → `CliAction::Configure { parent_hwnd: Some(hwnd) }` when the next token parses as a base-10 `usize`; if no next token exists (or next token is not a numeric HWND), treat `/c` as `parent_hwnd: None`.
     - `/p <HWND>`, `/P <HWND>`, `-p <HWND>`, `/p:<HWND>`, `/P:<HWND>`, `/l <HWND>`, `/L <HWND>`, `/l:<HWND>` → `CliAction::EmbedPreview { parent_hwnd: hwnd }` where `<HWND>` is a required non-zero base-10 `usize` (returning `CliError::MissingValue` when omitted or `CliError::InvalidValue` when `0` or non-numeric).
   - Must expose:
     - `is_scr_program_name(program: &str) -> bool` returning `true` iff the file extension of `program` equals `"scr"` (case-insensitive).
     - `parse_cli_args_with_program<I, S>(program_name: Option<&str>, args: I) -> Result<CliAction, CliError>`:
       - When `args` is empty and `program_name.is_some_and(is_scr_program_name)` → returns `Ok(CliAction::Configure { parent_hwnd: None })`.
       - When `args` is empty and `program_name` is `None` or non-`.scr` → returns `Ok(CliAction::Run(CliRunOptions::default()))`.
     - `parse_cli_args<I, S>(args: I)` preserved as a thin wrapper calling `parse_cli_args_with_program(None, args)` so all existing `P3-S1` callers and tests remain unbroken.
   - `main.rs` must pass `std::env::args().next()` as `program_name` and dispatch:
     - `CliAction::Run(opts)` → existing fullscreen `run_screensaver` path.
     - `CliAction::Configure { parent_hwnd }` → `launch_configuration_ui(parent_hwnd)`.
     - `CliAction::EmbedPreview { parent_hwnd }` → `run_embedded_preview(parent_hwnd, resolve_run_config(&CliRunOptions::default()))`.

2. **Embedded `/p <HWND>` Child-Window Live Preview (`windows_preview.rs`):**
   - Public cross-platform function `run_embedded_preview(parent_hwnd: usize, config: AppConfig) -> Result<(), RuntimeError>`:
     - On non-Windows platforms: returns `Err(RuntimeError::UnsupportedPlatform("Windows /p preview requires Windows"))` cleanly without panicking.
     - On Windows (`#[cfg(windows)]`):
       1. Validates `parent_hwnd != 0` and `IsWindow(parent_hwnd as HWND) != 0`; otherwise returns `Err(RuntimeError::InvalidPreviewWindow(parent_hwnd))`.
       2. Queries parent client rect via `GetClientRect`. Uses `max(1, width)` × `max(1, height)` for initial child window creation.
       3. Registers a Win32 class (`PlokPlokPreviewChild`) with `CS_HREDRAW | CS_VREDRAW` and creates a `WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS` window anchored at `(0, 0)` matching the parent's client size.
       4. Loads sanitized `AppConfig`, initializes `ClockRenderer::new()` and `TickScheduler::new(config)`.
       5. Handles `WM_ERASEBKGND` by returning `1` (preventing flicker).
       6. Handles `WM_PAINT` by ensuring `RenderSurface` matches current client dimensions, rendering the latest `RenderFrame` via `ClockRenderer::render`, extracting top-down BGRA pixels via `RenderSurface::copy_bgra8`, and blitting via `StretchDIBits` (`BITMAPINFOHEADER` with `biPlanes = 1`, `biBitCount = 32`, `biCompression = BI_RGB`, `biHeight = -(height as i32)`).
       7. Handles `WM_TIMER` by first checking `IsWindow(parent_hwnd) == 0` (calling `DestroyWindow(hwnd)` if parent is gone), then polling `TickScheduler::poll(local_clock_datetime(), elapsed_ms)`:
          - Only calls `InvalidateRect(hwnd, null(), 0)` when `step.needs_redraw == true`.
          - Re-arms `SetTimer` to `step.next_wake.as_millis().clamp(1, 500) as u32` (keeps idle redraws at 0 while ensuring parent destruction is noticed within `<= 500ms` even if `WM_DESTROY` was not forwarded).
       8. Handles `WM_SIZE` by invalidating the client rect and resizing the reusable `RenderSurface` on the next paint (skipping paint safely if `width == 0 || height == 0`).
       9. Handles `WM_DESTROY` by killing the timer, dropping the heap-boxed preview state cleanly (zero memory leaks), and calling `PostQuitMessage(0)`.
   - Must expose a pure, cross-platform helper `compute_preview_timer_ms(next_wake: Duration, liveness_cap_ms: u32) -> u32` so timer clamping is unit-tested on all platforms.

3. **`/c` Configuration UI Launcher (`windows_config.rs`):**
   - Pure helper `resolve_gui_executable_candidates(current_exe: &Path, local_app_data: Option<&Path>, program_files: Option<&Path>) -> Vec<PathBuf>` returning prioritized candidate paths:
     1. `<current_exe_dir>/plokplok.exe` (or `<current_exe_dir>/plokplok` on non-Windows).
     2. `<local_app_data>/Programs/PlokPlok/plokplok.exe` (Windows only, when provided).
     3. `<program_files>/PlokPlok/plokplok.exe` (Windows only, when provided).
     4. Bare executable name (`plokplok.exe` on Windows, `plokplok` on non-Windows) for `PATH` lookup.
   - `launch_configuration_ui(parent_hwnd: Option<usize>) -> Result<(), RuntimeError>` selects the first existing candidate file (or falls back to `PATH`), spawns it cleanly via `std::process::Command`, and returns `Err(RuntimeError::ConfigUiUnavailable(_))` with a plain-language message if spawning fails.

4. **Windows PE Resource & Icon Embedding (`build.rs`):**
   - `crates/plokplok-screensaver/build.rs` and `crates/plokplok-gui/build.rs` both compile a Windows resource script via `winresource::WindowsResource` strictly when `std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")`.
   - Both emit `cargo:rerun-if-changed=../../assets/icons/windows/plokplok.ico`.
   - Both embed `../../assets/icons/windows/plokplok.ico` and set PE version strings:
     - `ProductName`: `"PlokPlok"`
     - `CompanyName`: `"PlokPlok Contributors"`
     - `LegalCopyright`: `"Dual-licensed under MIT OR Apache-2.0"`
     - `FileDescription`: `"PlokPlok Clock Screensaver"` (`plokplok-screensaver`) / `"PlokPlok Screensaver Settings"` (`plokplok-gui`)
     - `OriginalFilename`: `"PlokPlok.scr"` (`plokplok-screensaver`) / `"plokplok.exe"` (`plokplok-gui`)
   - `crates/plokplok-screensaver/src/main.rs` includes `#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]`.

5. **Safe Windows Registry / `SystemParametersInfo` Helpers (`windows_os.rs`):**
   - Pure cross-platform helpers:
     - `is_plokplok_scr_path(path: &Path) -> bool`: strips surrounding quotes/whitespace and matches file stem/name case-insensitively against `plokplok.scr`, `plokplok-screensaver.scr`, or Windows 8.3 short names matching `plokpl~*.scr`.
     - `validate_scr_registration_path(path: &Path) -> Result<PathBuf, WindowsOsError>`: verifies the path has `.scr` extension (case-insensitive) and exists as a regular file on disk.
     - `resolve_installed_scr_candidates(current_exe: &Path, local_app_data: Option<&Path>, program_files: Option<&Path>, system_root: Option<&Path>) -> Vec<PathBuf>` returning prioritized search paths for `PlokPlok.scr`:
       1. `<current_exe_dir>/PlokPlok.scr`
       2. `<local_app_data>/Programs/PlokPlok/PlokPlok.scr`
       3. `<program_files>/PlokPlok/PlokPlok.scr`
       4. `<system_root>/System32/PlokPlok.scr`
     - `resolve_installed_scr_path() -> Option<PathBuf>`: inspects candidate paths using current process/environment and returns the first existing regular `.scr` file.
   - OS-gated Windows APIs (returning `Err(WindowsOsError::UnsupportedPlatform)` on non-Windows):
     - `query_windows_screensaver_status() -> Result<WindowsScreensaverStatus, WindowsOsError>`
     - `register_windows_screensaver(scr_path: &Path) -> Result<(), WindowsOsError>`
     - `open_windows_screensaver_settings() -> Result<(), WindowsOsError>`
   - All `unsafe` FFI calls must be confined exclusively to `#[cfg(windows)]` blocks inside `windows_preview.rs` and `windows_os.rs`, carry explicit `// SAFETY: ...` comments satisfying `clippy::undocumented_unsafe_blocks`, and use narrowly scoped `#[allow(unsafe_code)]` so workspace-wide `cargo clippy --workspace --all-targets -- -D warnings` passes with zero warnings.

## 4. Data & Interface Contracts

### Dependencies (Minimal Windows-Only Surface)
- `[workspace.dependencies]` (gated cleanly in `crates/plokplok-screensaver/Cargo.toml` and `crates/plokplok-gui/Cargo.toml` under `[target.'cfg(windows)'.dependencies]` / `[target.'cfg(windows)'.build-dependencies]`):
  - `windows-sys = { version = "0.59", features = ["Win32_Foundation", "Win32_Graphics_Gdi", "Win32_System_LibraryLoader", "Win32_System_Registry", "Win32_UI_WindowsAndMessaging"] }`
  - `winresource = "0.1"`

### Key Public Types & Functions (`plokplok-screensaver`)
```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliAction {
    Run(CliRunOptions),
    Configure { parent_hwnd: Option<usize> },
    EmbedPreview { parent_hwnd: usize },
    ShowHelp,
    ShowVersion,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsScreensaverStatus {
    pub is_active: bool,
    pub timeout_seconds: Option<u32>,
    pub configured_scr_path: Option<PathBuf>,
    pub is_plokplok_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowsOsError {
    UnsupportedPlatform,
    InvalidScrPath(String),
    RegistryError(String),
    SystemApiError(String),
    LaunchError(String),
}
```
- Extended `RuntimeError` variants:
  - `InvalidPreviewWindow(usize)`
  - `UnsupportedPlatform(&'static str)`
  - `ConfigUiUnavailable(String)`
  - `PreviewWindowError(String)`
- Public re-exports from `crates/plokplok-screensaver/src/lib.rs`:
  - `is_scr_program_name`, `parse_cli_args_with_program`
  - `compute_preview_timer_ms`, `run_embedded_preview`
  - `resolve_gui_executable_candidates`, `launch_configuration_ui`
  - `WindowsOsError`, `WindowsScreensaverStatus`, `is_plokplok_scr_path`, `validate_scr_registration_path`, `resolve_installed_scr_candidates`, `resolve_installed_scr_path`, `query_windows_screensaver_status`, `register_windows_screensaver`, `open_windows_screensaver_settings`

## 5. Edge Cases, Error Handling & Security

- **Malformed or Zero `<HWND>` in `/p`:** Passing `/p`, `/p:`, `/p abc`, or `/p 0` returns a structured `CliError` without calling any Win32 API or panicking. Passing a valid integer that is no longer a live Win32 window fails `IsWindow` cleanly and exits with `RuntimeError::InvalidPreviewWindow`.
- **Quoted or 8.3 Registry Paths:** Windows frequently stores `SCRNSAVE.EXE` using 8.3 short paths (e.g., `C:\PROGRA~1\PLOKPL~1\PLOKPL~1.SCR`) or surrounding quotes. `is_plokplok_scr_path` normalizes quotes/whitespace and matches both full and 8.3 PlokPlok `.scr` filenames safely.
- **Zero-Size Preview Parent (`0x0`):** If `GetClientRect` or `WM_SIZE` reports zero width or height (minimized/collapsed dialog), `WM_PAINT` skips `RenderSurface` allocation and `StretchDIBits` without panicking.
- **No Registry Mutation During Tests:** Automated tests MUST NOT write to `HKCU\Control Panel\Desktop` or open `control.exe`; only read-only status queries and pure path/validation helpers are exercised in tests.
- **No Admin Elevation / Least Privilege:** All Windows registration writes target per-user `HKCU\Control Panel\Desktop` and `SystemParametersInfoW`; zero `HKLM` writes, zero shell-injection string concatenation (`Command::new("control.exe").arg("desk.cpl,,@screensaver")` uses direct argv passing, never `cmd /C`).
- **Memory & Handle Hygiene:** Every `RegOpenKeyExW` handle is closed via an RAII drop guard (`RegCloseKey`), every `BeginPaint` is paired with `EndPaint`, and the preview `Box<PreviewState>` stored in `GWLP_USERDATA` is reclaimed exactly once on `WM_NCDESTROY` / `WM_DESTROY`.
- **Cross-Platform Build Safety:** `windows-sys` and `winresource` are strictly scoped to `[target.'cfg(windows)']`, ensuring Linux and macOS builds compile cleanly with zero warnings and zero unused dependencies.

## 6. Acceptance Criteria

- [ ] Argument parser unit tests verify all Windows `.scr` flag formats (`/s`, `/S`, `-s`, `/c`, `/C`, `/c:1234`, `/c 1234`, `/p 5678`, `/P:5678`, `/l 9012`, `.scr` no-arg fallback to `Configure`, non-`.scr` no-arg fallback to `Run`, plus invalid/missing HWND error handling) while all `P3-S1` CLI tests remain passing.
- [ ] Windows build compiles cleanly with `assets/icons/windows/plokplok.ico` and PE version metadata embedded in `plokplok-screensaver.exe` and `plokplok.exe`, verified by an automated PE `.rsrc` inspection test confirming `RT_GROUP_ICON`, `RT_ICON`, and `RT_VERSION` presence.
- [ ] `/s` launches the fullscreen `winit` + `softbuffer` screensaver, `/p <HWND>` renders live ticking `tiny-skia` frames into a target Win32 child window handle (verified by a headless Windows child-HWND integration test on Windows), and `/c` routes to the configuration UI launcher with verified candidate resolution.
- [ ] Windows Registry / `SystemParametersInfo` helpers cleanly query active screensaver status (`query_windows_screensaver_status`), validate and register per-user `.scr` paths (`register_windows_screensaver`), discover installed `PlokPlok.scr` paths, and open Windows Screen Saver Settings (`open_windows_screensaver_settings`), covered by deterministic unit tests without mutating host registry settings.
- [ ] All `unsafe` Win32 FFI blocks are strictly confined to `#[cfg(windows)]` modules with `// SAFETY:` comments, and `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo build --workspace` pass with zero errors and zero warnings.

## 7. Open Questions & Ambiguities

None — all ambiguities resolved.
