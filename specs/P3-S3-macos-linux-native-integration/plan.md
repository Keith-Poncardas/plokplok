# Implementation Plan: P3-S3 — Native macOS `.saver` Bundle (`objc2` FFI) & Linux X11/Wayland Integration

## 1. Technical Approach

### Architecture & Module Boundaries
1. **Ultra-Lightweight Pure-Rust `plokplok-macos-saver` Crate (Zero `winit`/`softbuffer` Bloat):**
   - Keeps its dependency graph strictly limited to `plokplok-core`, `plokplok-render`, and macOS-only `objc2` / `objc2-foundation` / `objc2-app-kit` (`#[target.'cfg(target_os = "macos")'.dependencies]`) so the compiled `PlokPlok.saver` `cdylib` stays tiny and compiles warning-free on Windows, Linux, and macOS.
   - Splits cleanly into three focused modules:
     - `bundle.rs` (100% safe, cross-platform): canonical macOS `.saver` constants (`PlokPlok.saver`, `io.github.keithponcardas.plokplok.saver`, `PlokPlokSaverView`, `LSMinimumSystemVersion = 11.0`), XML-escaped `Info.plist` generator, and structural bundle validator checking `Info.plist` keys, non-empty `Contents/MacOS/<executable>`, and PNG-signature-verified `thumbnail.png` + `thumbnail@2x.png`.
     - `driver.rs` (100% safe, cross-platform): `SaverRenderDriver` managing `AppConfig`, `RenderSurface`, `ClockSnapshot`/`ClockTransition` progression, pre-sized RGBA8 staging buffer, and idle-first macOS `animationTimeInterval` calculation (`0.016s` strictly inside active 280ms flip / 180ms fade windows; exact sleep to next second/minute boundary when static, capped to `1.0s` only when `is_preview == true`).
     - `macos_view.rs` (`#[cfg(target_os = "macos")]`, scoped `#[allow(unsafe_code)]` with `// SAFETY:` comments): declares external `ScreenSaverView` linking `ScreenSaver.framework` and defines `PlokPlokSaverView` via `objc2::define_class!`, wiring `initWithFrame:isPreview:`, `startAnimation`, `stopAnimation`, `animateOneFrame`, `drawRect:` (Retina backing pixel sizing + `NSBitmapImageRep` RGBA8 blit), `hasConfigureSheet` (`false`), and `configureSheet` (`None`).
   - Ships `scripts/macos/build_saver_bundle.sh` to assemble `PlokPlok.saver/Contents/{Info.plist,MacOS/PlokPlok,Resources/{thumbnail.png,thumbnail@2x.png}}` deterministically from `cargo build -p plokplok-macos-saver` and `assets/icons/macos/thumbnail*.png`.

2. **Cohesive OS Integration Helpers in `plokplok-screensaver` (Ready for `P4-S2` GUI):**
   - **`macos_os.rs`:** Mirrors `windows_os.rs` conventions (`MacOsScreensaverStatus`, `MacOsError`). Pure cross-platform helpers cover `.saver` bundle path recognition, `~/Library/Screen Savers/PlokPlok.saver` vs. `/Library/Screen Savers/PlokPlok.saver` resolution, `.app/Contents/Resources/PlokPlok.saver` source discovery, `defaults` module-dict parsing, and bundle structure checks. Live `#[cfg(target_os = "macos")]` functions inspect installed status, install per-user without elevation via clean staging copy, and launch System Settings (`open x-apple.systempreferences:com.apple.ScreenSaver-Settings.extension` with legacy `.prefPane` fallback); non-macOS hosts return `Err(MacOsError::UnsupportedPlatform)`.
   - **`linux_os.rs`:** 100% safe pure Rust with zero external crates. Provides deterministic `LinuxDisplayServer` detection (`Wayland` / `X11` / `Unknown`), idle-daemon backend recommendation (`hypridle` / `swayidle` / `xscreensaver` / `XdgAutostart`), timeout clamping (`60..=7200`s, default `300`s), injection-safe Freedesktop `Exec=` quoting (rejecting control characters/newlines), generators for `plokplok.desktop`, `plokplok-idle.desktop`, `~/.xscreensaver` `programs:` line, `swayidle` command, and `hypridle.conf` `listener` block, XDG path resolution, atomic same-dir temp-file+rename install/remove helpers, and Linux-gated live status inspection.
   - **Linux X11/Wayland Runtime Identity (`runtime.rs`) & CLI (`cli.rs`, `main.rs`):**
     - Adds `#[cfg(target_os = "linux")]` Wayland `app_id` and X11 `WM_CLASS` (`"plokplok"`) via `winit::platform::{wayland, x11}` so compositors match `plokplok.desktop` (`StartupWMClass=plokplok`) and `hicolor` icons.
     - Extends `cli.rs` with `--linux-snippet <desktop|autostart|xscreensaver|swayidle|hypridle>` and `--idle-timeout <SECS>` (`CliAction::PrintLinuxSnippet`), keeping every `P3-S1` and `P3-S2` flag 100% backward-compatible.

## 2. Planned File Changes

### Create
- `crates/plokplok-macos-saver/src/bundle.rs` — Bundle metadata constants, XML-escaped `Info.plist` generator, structural `.saver` bundle validator, and unit tests.
- `crates/plokplok-macos-saver/src/driver.rs` — Cross-platform `SaverRenderDriver` rendering live RGBA8 frames via `ClockRenderer` with idle-first `animationTimeInterval` math and unit tests.
- `crates/plokplok-macos-saver/src/macos_view.rs` — `#[cfg(target_os = "macos")]` pure-Rust `objc2`/`objc2-app-kit` `PlokPlokSaverView : ScreenSaverView` FFI implementation.
- `crates/plokplok-macos-saver/tests/bundle_validation.rs` — Integration tests staging a temporary `PlokPlok.saver` bundle using real `assets/icons/macos/thumbnail*.png` assets and validating driver rendering/transition cadence.
- `scripts/macos/build_saver_bundle.sh` — POSIX shell script assembling `PlokPlok.saver` from the built `cdylib`, generated `Info.plist`, and macOS thumbnails.
- `crates/plokplok-screensaver/src/macos_os.rs` — macOS `.saver` path/candidate resolution, validation, `defaults` parser, and macOS-gated status query / per-user install / System Settings launcher + unit tests.
- `crates/plokplok-screensaver/src/linux_os.rs` — Linux display-server detection, idle-backend recommendation, `.desktop`/autostart/`xscreensaver`/`swayidle`/`hypridle` snippet generators, atomic XDG install/remove helpers, and live Linux status query + unit tests.
- `crates/plokplok-screensaver/tests/macos_linux_integration.rs` — Cross-platform integration tests covering `macos_os`, `linux_os` end-to-end temp-dir XDG install/status/remove flows, injection guards, and `--linux-snippet` CLI dispatch.

### Modify
- `Cargo.toml` — Declare workspace `objc2`, `objc2-foundation`, and `objc2-app-kit` dependencies (consumed only under `cfg(target_os = "macos")`).
- `crates/plokplok-macos-saver/Cargo.toml` — Add `[target.'cfg(target_os = "macos")'.dependencies]` for `objc2`, `objc2-foundation`, and `objc2-app-kit`.
- `crates/plokplok-macos-saver/src/lib.rs` — Wire `bundle`, `driver`, and `#[cfg(target_os = "macos")] mod macos_view` and re-export public API.
- `crates/plokplok-screensaver/src/runtime.rs` — Tag Linux X11/Wayland windows with `app_id` / `WM_CLASS = "plokplok"` under `#[cfg(target_os = "linux")]`.
- `crates/plokplok-screensaver/src/cli.rs` — Add `LinuxSnippetTarget`, `CliAction::PrintLinuxSnippet`, `--linux-snippet`, `--idle-timeout`, updated `help_text()`, and unit tests.
- `crates/plokplok-screensaver/src/main.rs` — Dispatch `CliAction::PrintLinuxSnippet` cleanly to stdout.
- `crates/plokplok-screensaver/src/lib.rs` — Export `macos_os`, `linux_os`, and `LinuxSnippetTarget`.

## 3. Data & Migration Plan
None — `AppConfig` and `config.toml` schema remain unchanged (`plokplok-macos-saver` reads `config.toml` read-only via `plokplok_core::load_config()`, and Linux/macOS helpers write only standard user-scoped OS integration files when explicitly invoked).

## 4. Verification & Test Strategy
- **AC 1 (`plokplok-macos-saver` bundle, driver & `objc2` FFI):**
  - `bundle::tests` verify XML structure, XML entity escaping, canonical `CFBundleIdentifier` / `NSPrincipalClass` / `LSMinimumSystemVersion`, and every `BundleValidationError` branch.
  - `driver::tests` verify non-zero RGBA8 rendering across skins, zero-dimension error handling, `0.016s` interval during 280ms flip / 180ms fade windows, idle minute/second sleep intervals, and `1.0s` preview idle cap.
  - Code audit verifies `macos_view.rs` scopes `#[allow(unsafe_code)]` cleanly with `// SAFETY:` comments on every `unsafe` block and remains warning-free on cross-platform checks.
- **AC 2 (`build_saver_bundle.sh` & real thumbnail validation):**
  - `crates/plokplok-macos-saver/tests/bundle_validation.rs` stages a real `PlokPlok.saver` directory using `assets/icons/macos/thumbnail.png` and `thumbnail@2x.png` plus `generate_info_plist` and verifies `validate_saver_bundle` succeeds and detects missing/corrupt files.
- **AC 3 (`macos_os.rs`):**
  - Unit & integration tests verify `is_plokplok_saver_bundle`, `resolve_macos_saver_install_dirs`, `resolve_macos_saver_source_candidates`, `parse_macos_defaults_module_dict`, `validate_saver_bundle_dir`, and graceful `UnsupportedPlatform` returns on non-macOS hosts.
- **AC 4 & AC 5 (`linux_os.rs`, X11/Wayland identity, CLI `--linux-snippet`):**
  - Unit & integration tests verify `Wayland`/`X11`/`Unknown` detection, backend recommendation matrix, timeout clamping (`60..=7200`), Freedesktop `Exec=` quoting, newline/control-char injection rejection, valid `.desktop`/autostart/`xscreensaver`/`swayidle`/`hypridle` outputs, atomic temp-dir install/status/remove lifecycle, and CLI `--linux-snippet` + `--idle-timeout` parsing without regressing `P3-S1` or `P3-S2` flags.
- **AC 6 (Workspace quality gate):**
  - `atool verify P3-S3 --json` confirming `cargo test --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace`, and `cargo build --workspace` all pass with zero warnings.
