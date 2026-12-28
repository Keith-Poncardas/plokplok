# Implementation Plan: P3-S2 — Native Windows `.scr` Screensaver Contract & OS Registration

## 1. Technical Approach

`P3-S2` extends `crates/plokplok-screensaver` with native Windows `.scr` integration while preserving 100% cross-platform compilation and zero warnings on Windows, macOS, and Linux:

1. **Pure-Rust Parsing & Discovery Layer (Cross-Platform, 0% `unsafe`):**
   - Isolate Windows `.scr` flag parsing (`/s`, `/S`, `-s`, `/c`, `/c:<HWND>`, `/c <HWND>`, `/p <HWND>`, `/p:<HWND>`, `/l <HWND>`, plus `.scr` no-arg fallback) in `windows_args.rs` integrated cleanly into `cli.rs` via `parse_cli_args_with_program`. Keep `parse_cli_args` 100% backward-compatible with all `P3-S1` callers and tests.
   - Isolate GUI executable discovery (`windows_config.rs`), `.scr` installation discovery, path validation, and active-path normalization (`windows_os.rs`) as pure functions testable on every OS.
2. **Isolated `#[cfg(windows)]` Win32 FFI Layer (Minimal, Documented `unsafe`):**
   - Use `windows-sys` (`0.59`) strictly under `[target.'cfg(windows)'.dependencies]` with the smallest feature set required (`Win32_Foundation`, `Win32_Graphics_Gdi`, `Win32_System_LibraryLoader`, `Win32_System_Registry`, `Win32_UI_WindowsAndMessaging`).
   - Implement `/p <HWND>` mini-preview (`windows_preview.rs`) using a Win32 `WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS` window painting top-down 32-bit BGRA pixels (`RenderSurface::copy_bgra8`) via GDI `StretchDIBits` (`BI_RGB`) driven by `TickScheduler` + dynamic `SetTimer`. No DirectX/Vulkan/OpenGL/WebView dependency, keeping Windows 7/8.1/10/11 compatibility intact and idle redraw CPU at 0%.
   - Implement per-user Registry / `SystemParametersInfoW` status queries and registration (`windows_os.rs`) using RAII `HKEY` closing guards (`RegCloseKey`) and UTF-16 null-terminated buffers—zero admin elevation (`HKCU\Control Panel\Desktop` only) and zero shell interpolation.
   - Keep `#[allow(unsafe_code)]` tightly scoped to the Win32 FFI helpers with explicit `// SAFETY: ...` justification comments on every `unsafe` block so `cargo clippy --workspace --all-targets -- -D warnings` passes with zero warnings.
3. **PE Icon & Metadata Embedding (`build.rs`):**
   - Use `winresource` (`0.1`) under `[target.'cfg(windows)'.build-dependencies]` in both `crates/plokplok-screensaver` and `crates/plokplok-gui` to embed `assets/icons/windows/plokplok.ico` and PE `VERSIONINFO` metadata when targeting Windows.
   - Apply `#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]` to `crates/plokplok-screensaver/src/main.rs` so Windows `/s`, `/c`, and `/p` launches never flash a console window in release builds.

## 2. Planned File Changes

### Create
- `crates/plokplok-screensaver/build.rs` — Embeds `assets/icons/windows/plokplok.ico` and PE `VERSIONINFO` metadata (`PlokPlok.scr`) on Windows builds.
- `crates/plokplok-gui/build.rs` — Embeds `assets/icons/windows/plokplok.ico` and PE `VERSIONINFO` metadata (`plokplok.exe`) on Windows builds.
- `crates/plokplok-screensaver/src/windows_args.rs` — Cross-platform parser for Windows `.scr` flags (`/s`, `/c`, `/c:<HWND>`, `/p <HWND>`, `/l <HWND>`, case-insensitive) and `.scr` program-name detection.
- `crates/plokplok-screensaver/src/windows_config.rs` — Prioritized `plokplok.exe` candidate resolver and `/c` configuration UI launcher.
- `crates/plokplok-screensaver/src/windows_preview.rs` — `#[cfg(windows)]` Win32 child-HWND live preview renderer reusing `ClockRenderer`, `RenderSurface::copy_bgra8`, and `TickScheduler`, plus cross-platform timer helper and testable `run_embedded_preview_with_timeout`.
- `crates/plokplok-screensaver/src/windows_os.rs` — `WindowsScreensaverStatus`, `WindowsOsError`, pure `.scr` path classification/validation/discovery helpers, and `#[cfg(windows)]` `HKCU` Registry + `SystemParametersInfoW` + `control.exe` helpers.
- `crates/plokplok-screensaver/tests/windows_scr_integration.rs` — End-to-end tests covering Windows `.scr` CLI dispatch, pure-Rust PE `.rsrc` verification (`RT_GROUP_ICON`, `RT_ICON`, `RT_VERSION`), read-only Windows screensaver status query, and headless hidden-parent-HWND `/p` rendering smoke test.

### Modify
- `Cargo.toml` — Add `windows-sys` (`0.59`, minimal Win32 features) and `winresource` (`0.1`) to `[workspace.dependencies]`.
- `crates/plokplok-screensaver/Cargo.toml` — Add `[target.'cfg(windows)'.dependencies]` (`windows-sys`) and `[target.'cfg(windows)'.build-dependencies]` (`winresource`).
- `crates/plokplok-gui/Cargo.toml` — Add `[target.'cfg(windows)'.build-dependencies]` (`winresource`).
- `crates/plokplok-screensaver/src/cli.rs` — Add `CliAction::Configure { parent_hwnd }` and `CliAction::EmbedPreview { parent_hwnd }`, add `parse_cli_args_with_program`, delegate Windows `.scr` tokens to `windows_args`, and update `help_text()`.
- `crates/plokplok-screensaver/src/runtime.rs` — Add `InvalidPreviewWindow`, `UnsupportedPlatform`, `ConfigUiUnavailable`, and `PreviewWindowError` variants to `RuntimeError`, and expose `pub(crate) fn local_clock_datetime()`.
- `crates/plokplok-screensaver/src/lib.rs` — Wire and re-export `windows_args`, `windows_config`, `windows_os`, and `windows_preview` public symbols.
- `crates/plokplok-screensaver/src/main.rs` — Add release Windows GUI subsystem attribute, pass `argv[0]` into `parse_cli_args_with_program`, and dispatch `Configure` and `EmbedPreview` cleanly.

## 3. Data & Migration Plan

None — `P3-S2` performs read-only `config.toml` resolution via `plokplok-core` and adds no database schemas or migrations. Windows Registry registration writes strictly to per-user `HKCU\Control Panel\Desktop\SCRNSAVE.EXE` when explicitly invoked by the user/GUI (never during tests).

## 4. Verification & Test Strategy

| Acceptance Criterion (`spec.md`) | Automated Verification |
|---|---|
| 1. Windows `.scr` flag parsing (`/s`, `/S`, `-s`, `/c`, `/c:1234`, `/c 1234`, `/p 5678`, `/P:5678`, `/l 9012`, `.scr` vs non-`.scr` no-arg fallback, malformed/missing HWND errors, `P3-S1` compatibility) | Unit tests in `windows_args.rs` and `cli.rs` + integration cases in `windows_scr_integration.rs` |
| 2. Embedded `plokplok.ico` and PE `VERSIONINFO` metadata in Windows binaries | `#[cfg(windows)]` integration test in `windows_scr_integration.rs` parsing compiled PE `.rsrc` directories of `plokplok-screensaver.exe` and `plokplok.exe` to assert `RT_GROUP_ICON` (`14`), `RT_ICON` (`3`), and `RT_VERSION` (`16`) |
| 3. `/s` fullscreen dispatch, `/p <HWND>` live child-window rendering, and `/c` configuration UI routing | Unit tests for `resolve_gui_executable_candidates` and `compute_preview_timer_ms` + `#[cfg(windows)]` integration test creating a real hidden Win32 parent HWND (`152×112`), running `run_embedded_preview_with_timeout`, and asserting live painted frames + clean teardown |
| 4. Registry / SPI query, validation, `.scr` discovery, and settings helpers without mutating host registry | Pure unit tests for `is_plokplok_scr_path` (including quoted & 8.3 paths), `validate_scr_registration_path`, and `resolve_installed_scr_candidates` + `#[cfg(windows)]` read-only `query_windows_screensaver_status()` smoke test |
| 5. Scoped/documented `unsafe` FFI and zero-warning workspace gates | `atool verify P3-S2 --json` executing `cargo test --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace`, and `cargo build --workspace` |
