---
artifact: spec
status: approved
version: 2
updated_at: '2026-12-28T04:45:59Z'
upstream_hashes:
  project_context: 705b3c337820bd253650c309d12f93022b0499e3d272978c94fe56841cea9f7c
  design: 34f4b2cfdb63e3fa9758247347aa5909a238792d65da98c13c007830defadd1b
---

# Specification: P3-S3 — Native macOS `.saver` Bundle (`objc2` FFI) & Linux X11/Wayland Integration

## 1. Traceability
- **Roadmap Phase:** `PHASE-3` (Cross-Platform Screensaver Runtime & Native OS Integration)
- **Specification ID:** `P3-S3`
- **Depends On:** `P1-S2`, `P3-S1`
- **Project Context References:** Section 4.4 (Official Branding & End-to-End Icon Consistency), Section 5 (Technology Stack & Architectural Constraints — macOS `objc2` `.saver` bundle & Linux X11/Wayland idle integration), Section 6 (External Integrations & Interfaces), Section 7 (Non-Functional Requirements)
- **Design System References:** Section 2 (macOS `thumbnail.png`/`thumbnail@2x.png` & Linux `hicolor` icon assets), Section 8 (280ms/180ms/0ms animation & 0% idle render CPU rule)
- **ADR References:** `ADR-001`, `ADR-002`, `ADR-003`

## 2. Objective & Scope
Complete PlokPlok's cross-platform native OS screensaver integration by implementing:
1. The **100% pure-Rust macOS `.saver` bundle** (`crates/plokplok-macos-saver`) using `objc2`, `objc2-foundation`, and `objc2-app-kit` FFI subclassing `ScreenSaverView` (with zero Objective-C/Swift compiler toolchain requirements), paired with cross-platform `Info.plist` generation, bundle layout validation, and a deterministic bundle assembly script (`scripts/macos/build_saver_bundle.sh`).
2. **macOS OS integration helpers** (`crates/plokplok-screensaver/src/macos_os.rs`) for inspecting `PlokPlok.saver` installation in `~/Library/Screen Savers` or `/Library/Screen Savers`, installing a staged `.saver` bundle per-user without elevation, and opening macOS Screen Saver settings—ready for direct wiring by `P4-S2`.
3. **Linux X11/Wayland & idle-daemon integration** (`crates/plokplok-screensaver/src/linux_os.rs` plus X11/Wayland window class metadata and CLI snippet output) supporting display-server detection, Freedesktop `.desktop` / XDG autostart entries, and deterministic `xscreensaver`, `swayidle`, and `hypridle` configuration snippets—ready for direct wiring by `P4-S2` and packaging in `P5-S1`.

### In Scope
- **Pure-Rust macOS `.saver` Crate (`crates/plokplok-macos-saver`):**
  - Cross-platform `bundle` module: canonical bundle metadata constants (`PlokPlok.saver`, `io.github.keithponcardas.plokplok.saver`, `PlokPlokSaverView`, `PlokPlok`, `LSMinimumSystemVersion = 11.0`), XML-escaped `Info.plist` generator, and structural bundle validator checking `Contents/Info.plist`, `Contents/MacOS/PlokPlok`, `Contents/Resources/thumbnail.png`, and `Contents/Resources/thumbnail@2x.png`.
  - Cross-platform `driver` module (`SaverRenderDriver`): 100% safe frame driver wrapping `AppConfig`, `RenderSurface`, `TickScheduler`, and RGBA8 staging buffer, computing exact idle-first `animationTimeInterval` seconds (`~0.016s` strictly during 280ms flip / 180ms fade animations; sleeping until next minute/second tick while static, with a bounded preview refresh interval when `is_preview == true` so settings edits appear promptly in macOS System Settings).
  - macOS-only `#[cfg(target_os = "macos")]` `macos_view` module using `objc2`, `objc2-foundation`, and `objc2-app-kit` (linking `ScreenSaver.framework`) defining `PlokPlokSaverView : ScreenSaverView` (`initWithFrame:isPreview:`, `startAnimation`, `stopAnimation`, `animateOneFrame`, `drawRect:`, `hasConfigureSheet`, `configureSheet`) rendering `SaverRenderDriver` RGBA8 pixels cleanly into the active `NSGraphicsContext` via `NSBitmapImageRep` at Retina-aware backing pixel dimensions.
  - Deterministic POSIX shell bundle builder `scripts/macos/build_saver_bundle.sh` assembling `PlokPlok.saver` from the compiled `cdylib`, generated `Info.plist`, and `assets/icons/macos/thumbnail.png` + `thumbnail@2x.png`.
- **macOS OS Helpers (`crates/plokplok-screensaver/src/macos_os.rs`):**
  - `MacOsScreensaverStatus`, `MacOsError`, pure bundle path/name classification (`is_plokplok_saver_bundle`), install-directory resolution (`~/Library/Screen Savers/PlokPlok.saver` and `/Library/Screen Savers/PlokPlok.saver`), source bundle candidate lookup (`.app/Contents/Resources/PlokPlok.saver`, sibling `PlokPlok.saver`), `defaults` module-dict parser, and bundle directory validation.
  - `#[cfg(target_os = "macos")]` implementations of `query_macos_screensaver_status`, `install_macos_saver_bundle` (per-user copy without root), and `open_macos_screensaver_settings` (`open x-apple.systempreferences:com.apple.ScreenSaver-Settings.extension` with fallback to `/System/Library/PreferencePanes/DesktopScreenEffectsPref.prefPane`), returning `Err(MacOsError::UnsupportedPlatform)` on non-macOS hosts.
- **Linux X11/Wayland & Idle-Daemon Integration (`crates/plokplok-screensaver/src/linux_os.rs`, `runtime.rs`, `cli.rs`, `main.rs`):**
  - Linux `winit` X11/Wayland window identity tagging (`#[cfg(target_os = "linux")]` `app_id` / `WM_CLASS` set to `"plokplok"`) so compositors (Hyprland, Sway, GNOME, KDE) match `plokplok.desktop` and `hicolor` icons cleanly.
  - Pure display-server detection (`LinuxDisplayServer::{Wayland, X11, Unknown}`) from `WAYLAND_DISPLAY`, `DISPLAY`, and `XDG_SESSION_TYPE`.
  - Pure Freedesktop `.desktop` generator (`plokplok.desktop`), XDG autostart idle launcher generator (`plokplok-idle.desktop`), and idle-daemon configuration snippet generators for `xscreensaver`, `swayidle`, and `hypridle` with bounded timeout clamping (`60..=7200` seconds, default `300s`) and spec-compliant `Exec=` quoting.
  - XDG path resolver (`$XDG_DATA_HOME/applications`, `$XDG_CONFIG_HOME/autostart`, `~/.xscreensaver`, `$XDG_CONFIG_HOME/hypr/hypridle.conf`), status query (`query_linux_integration_status` / testable `query_linux_integration_status_in`), and user-scoped atomic file install/remove helpers (`install_desktop_entry_in`, `install_autostart_idle_in`, `remove_autostart_idle_in`) requiring zero root privileges.
  - CLI `--linux-snippet <xscreensaver|swayidle|hypridle|desktop|autostart>` flag (plus optional `--idle-timeout <SECS>`) on `plokplok-screensaver` printing deterministic ready-to-use snippets to stdout without launching a window or mutating files.
- **Cross-Platform Tests & Strict Zero-Warning Compliance:**
  - Comprehensive unit and integration tests executing on Windows, Linux, and macOS verifying `Info.plist` XML structure, `.saver` bundle validation against real `assets/icons/macos/thumbnail*.png`, `SaverRenderDriver` rendering and idle-first interval scheduling, macOS path/status/defaults helpers, Linux display detection, `.desktop`/autostart/idle-daemon snippet generation, atomic temp-dir installation/removal, and CLI snippet dispatch.

### Out of Scope
- Building or signing macOS `.dmg`/`.pkg` installers or Linux `.AppImage`/`.deb` packages (deferred to `P5-S1`).
- Building the `iced` management GUI or wiring GUI Save & Apply buttons to `macos_os` / `linux_os` (deferred to `P4-S1` and `P4-S2`).
- Native Cocoa modal `NSWindow` configuration sheet inside `PlokPlok.saver` (`hasConfigureSheet` returns `false`; configuration lives in the standalone `PlokPlok` management GUI per `ADR-001`/`ADR-002`).
- Modifying system-wide root-owned directories (`/Library/Screen Savers`, `/usr/share/applications`) at runtime; runtime helpers strictly target user-scoped directories.
- Writing any `.m`/`.mm`/`.swift` source files or invoking `clang`/`swiftc`.

## 3. Functional Requirements

### 3.1 Pure-Rust macOS `.saver` Bundle & `SaverRenderDriver` (`plokplok-macos-saver`)
1. **Bundle Metadata & `Info.plist` Generation:**
   - `SaverBundleMetadata::default()` populates:
     - `bundle_name`: `"PlokPlok"`
     - `bundle_identifier`: `"io.github.keithponcardas.plokplok.saver"`
     - `executable_name`: `"PlokPlok"`
     - `principal_class`: `"PlokPlokSaverView"`
     - `short_version` & `bundle_version`: `env!("CARGO_PKG_VERSION")`
     - `min_system_version`: `"11.0"`
     - `copyright`: `"Copyright © Keith Poncardas. Dual-licensed under MIT OR Apache-2.0."`
   - `generate_info_plist(&SaverBundleMetadata)` produces a well-formed UTF-8 Apple Property List 1.0 XML document containing `CFBundleDevelopmentRegion` (`en`), `CFBundleExecutable`, `CFBundleIdentifier`, `CFBundleInfoDictionaryVersion` (`6.0`), `CFBundleName`, `CFBundlePackageType` (`BNDL`), `CFBundleShortVersionString`, `CFBundleVersion`, `LSMinimumSystemVersion`, `NSPrincipalClass`, `NSHumanReadableCopyright`, and `NSHighResolutionCapable` (`<true/>`), escaping XML special characters (`&`, `<`, `>`, `"`, `'`) in all string values.
2. **Bundle Layout Validation:**
   - `validate_saver_bundle(bundle_root: &Path)` verifies:
     - `bundle_root` is a directory ending in `.saver` (case-insensitive).
     - `Contents/Info.plist` exists, is valid UTF-8, and declares `CFBundlePackageType` = `BNDL`, `NSPrincipalClass` = `PlokPlokSaverView`, `CFBundleIdentifier` = `io.github.keithponcardas.plokplok.saver`, and a non-empty `CFBundleExecutable` matching the executable file present at `Contents/MacOS/<executable>` (non-empty regular file).
     - `Contents/Resources/thumbnail.png` and `Contents/Resources/thumbnail@2x.png` both exist and begin with the 8-byte PNG magic signature (`\x89PNG\r\n\x1a\n`).
   - Returns a structured `BundleValidationReport` on success or a typed `BundleValidationError` enumerating the exact missing/invalid component.
3. **Cross-Platform `SaverRenderDriver`:**
   - Wraps `AppConfig`, `RenderSurface`, `TickScheduler`, `rgba_scratch: Vec<u8>`, and `is_preview: bool`.
   - `reload_config(&mut self)` reads `plokplok_core::load_config().config` safely (never panicking on missing/malformed `config.toml`) and resets the scheduler when configuration changes.
   - `render_frame(&mut self, width: u32, height: u32, now: ClockDateTime, now_instant: Instant) -> Result<SaverFrameOutput<'_>, RenderError>`:
     - Rejects zero dimensions cleanly without allocating or panicking.
     - Advances `TickScheduler`, renders via `ClockRenderer::render(&mut surface, &frame)`, and exports straight RGBA8 bytes via `RenderSurface::copy_rgba8(&mut rgba_scratch)` (pre-sized to `width * height * 4`).
     - Computes `next_interval_secs: f64`:
       - When `step.is_animating` is `true`: returns `0.016` (`ANIMATION_FRAME_INTERVAL_MS` = `16ms` → `60fps`).
       - When static idle (`!step.is_animating`): returns the exact seconds until the next tick boundary from `TickScheduler` (`duration_until_next_tick`), clamped to `>= 0.016s`, and additionally capped at `PREVIEW_IDLE_CAP_SECS` (`1.0s`) only when `is_preview == true` so System Settings live previews reflect updated `config.toml` changes promptly without busy-looping.
4. **Pure-Rust macOS `ScreenSaverView` FFI (`#[cfg(target_os = "macos")]`):**
   - Uses `objc2`, `objc2-foundation`, and `objc2-app-kit` (`#[link(name = "ScreenSaver", kind = "framework")]`) to declare the external `ScreenSaverView` superclass and define `PlokPlokSaverView` via `objc2::define_class!`.
   - Implements:
     - `initWithFrame:isPreview:`: initializes `SaverRenderDriver::new(is_preview)` inside a `RefCell` ivar, loads `config.toml`, and sets the initial `animationTimeInterval`.
     - `startAnimation`: reloads `config.toml`, resets scheduler state, calls `[super startAnimation]`, and triggers immediate redraw.
     - `stopAnimation`: calls `[super stopAnimation]`.
     - `animateOneFrame`: updates `animationTimeInterval` dynamically from `SaverRenderDriver`'s computed interval and marks the view dirty (`setNeedsDisplay(true)`).
     - `drawRect:`: computes backing pixel dimensions (`convertRectToBacking(bounds)` clamped to sensible bounds so Retina displays render razor-sharp), renders via `SaverRenderDriver::render_frame`, wraps the RGBA8 buffer in `NSBitmapImageRep` (`bitsPerSample: 8`, `samplesPerPixel: 4`, `hasAlpha: true`, `isPlanar: false`, `NSCalibratedRGBColorSpace`), and draws into `bounds` via `drawInRect:`.
     - `hasConfigureSheet` → returns `false`; `configureSheet` → returns `None`.
   - Every `unsafe` block inside `#[cfg(target_os = "macos")]` is explicitly scoped with `#[allow(unsafe_code)]` and accompanied by a concrete `// SAFETY:` justification comment so `cargo clippy --workspace --all-targets -- -D warnings` passes on macOS CI with zero warnings.
5. **Bundle Assembly Script (`scripts/macos/build_saver_bundle.sh`):**
   - Accepts optional `--profile <debug|release>` (default `release`) and `--out <dir>` (default `target/macos-bundle`).
   - Builds `plokplok-macos-saver` (`cargo build -p plokplok-macos-saver ...`), creates `<out>/PlokPlok.saver/Contents/{MacOS,Resources}`, writes canonical `Info.plist` (matching `CARGO_PKG_VERSION`), copies `libplokplok_macos_saver.dylib` to `Contents/MacOS/PlokPlok` (`chmod +x`), copies `assets/icons/macos/thumbnail.png` and `assets/icons/macos/thumbnail@2x.png` to `Contents/Resources/`, and runs `plutil -lint` when available.

### 3.2 macOS OS Integration Helpers (`plokplok-screensaver::macos_os`)
6. **Status Inspection & Path Resolution:**
   - `resolve_macos_saver_install_dirs(home_dir: Option<&Path>)` returns `(home.map(|h| h.join("Library/Screen Savers/PlokPlok.saver")), PathBuf::from("/Library/Screen Savers/PlokPlok.saver"))`.
   - `resolve_macos_saver_source_candidates(current_exe: &Path)` returns prioritized, deduplicated source paths for locating a bundled `PlokPlok.saver` (e.g., `../Resources/PlokPlok.saver` inside `PlokPlok.app/Contents/MacOS/plokplok`, sibling `PlokPlok.saver`, and `target/macos-bundle/PlokPlok.saver` for dev runs).
   - `is_plokplok_saver_bundle(path: &Path) -> bool` matches `.saver` bundles whose stem is `plokplok` (case-insensitive).
   - `parse_macos_defaults_module_dict(output: &str) -> bool` deterministically detects whether `defaults -currentHost read com.apple.screensaver moduleDict` output references `PlokPlok` (case-insensitive on `moduleName` or `path` containing `PlokPlok.saver`).
   - `validate_saver_bundle_dir(path: &Path) -> Result<PathBuf, MacOsError>` validates that `path` is a `.saver` directory containing `Contents/Info.plist` and `Contents/MacOS/PlokPlok`.
7. **macOS Runtime Actions (`#[cfg(target_os = "macos")]`):**
   - `query_macos_screensaver_status()` inspects user and system install paths (read-only) and performs a best-effort read-only `defaults -currentHost read com.apple.screensaver moduleDict` check (`is_active: Option<bool>`).
   - `install_macos_saver_bundle(source_bundle: &Path)` validates `source_bundle`, ensures `~/Library/Screen Savers` exists, and recursively copies the bundle via a staging directory + atomic/clean swap into `~/Library/Screen Savers/PlokPlok.saver` without requiring root privileges.
   - `open_macos_screensaver_settings()` invokes `open x-apple.systempreferences:com.apple.ScreenSaver-Settings.extension` and falls back to `open /System/Library/PreferencePanes/DesktopScreenEffectsPref.prefPane` on older macOS versions (Big Sur/Monterey).
   - On non-macOS hosts, all three live OS functions return `Err(MacOsError::UnsupportedPlatform)`.

### 3.3 Linux X11/Wayland & Idle-Daemon Integration (`plokplok-screensaver::linux_os` & Runtime/CLI)
8. **X11/Wayland Fullscreen Identity & Runtime Polish:**
   - On Linux (`#[cfg(target_os = "linux")]`), `MonitorWindow::create` sets the Wayland `app_id` and X11 `WM_CLASS` (`instance` + `class`) to `"plokplok"` using `winit::platform::wayland::WindowAttributesExtWayland` and `winit::platform::x11::WindowAttributesExtX11` (100% safe Rust) so desktop compositors match `plokplok.desktop` (`StartupWMClass=plokplok`) and apply window/icon rules cleanly.
   - Existing `winit 0.30` + `softbuffer 0.4` fullscreen behavior (borderless fullscreen across `AllDisplays` / `PrimaryOnly`, cursor hiding, jitter-tolerant dismissal, zero-monitor fallback when Wayland delays monitor enumeration) continues operating identically on both X11 and Wayland.
9. **Display-Server Detection & Idle-Daemon Recommendation:**
   - `detect_display_server_from_env(xdg_session_type, wayland_display, x11_display)` returns:
     - `LinuxDisplayServer::Wayland` when `WAYLAND_DISPLAY` is non-empty OR `XDG_SESSION_TYPE` is `"wayland"` (case-insensitive).
     - `LinuxDisplayServer::X11` when `DISPLAY` is non-empty OR `XDG_SESSION_TYPE` is `"x11"` (case-insensitive).
     - `LinuxDisplayServer::Unknown` otherwise.
   - `recommend_idle_backend(display_server, available_tools)` deterministically picks the best available backend:
     - On `Wayland`: `hypridle` (if installed) → `swayidle` (if installed) → `XdgAutostart` fallback.
     - On `X11`: `xscreensaver` (if installed) → `XdgAutostart` fallback.
     - On `Unknown`: `hypridle` → `swayidle` → `xscreensaver` → `XdgAutostart`.
10. **Deterministic Snippet & Desktop Entry Generators:**
    - `clamp_idle_timeout_secs(secs: u32) -> u32` clamps idle timeouts safely to `60..=7200` seconds (default `DEFAULT_LINUX_IDLE_TIMEOUT_SECS = 300`).
    - `quote_desktop_exec(path: &str) -> String` quotes executable paths containing spaces or Freedesktop reserved characters per the Freedesktop Desktop Entry Specification without breaking simple paths like `plokplok` or `/usr/bin/plokplok-screensaver`.
    - `generate_desktop_entry(gui_exec: &str) -> String`: valid `[Desktop Entry]` (`Version=1.5`, `Type=Application`, `Name=PlokPlok`, `GenericName=Clock Screensaver`, `Comment=Minimalist flip clock screensaver`, `Exec=<quoted>`, `Icon=plokplok`, `Terminal=false`, `Categories=Utility;Clock;`, `StartupWMClass=plokplok`).
    - `generate_xscreensaver_entry(screensaver_exec: &str) -> String`: valid `~/.xscreensaver` `programs:` line (`"PlokPlok"  <exec> \n\`) suitable for pasting into the `programs:` list.
    - `generate_swayidle_command(screensaver_exec: &str, timeout_secs: u32) -> String`: valid single-line `swayidle -w timeout <clamped> '<exec>'` command.
    - `generate_hypridle_snippet(screensaver_exec: &str, timeout_secs: u32) -> String`: valid `hypridle.conf` `listener { timeout = <clamped>; on-timeout = <exec>; }` block.
    - `generate_autostart_desktop_entry(screensaver_exec: &str, timeout_secs: u32, backend: LinuxIdleBackend) -> String`: valid XDG autostart `[Desktop Entry]` (`plokplok-idle.desktop`) with `X-GNOME-Autostart-enabled=true` invoking `swayidle`, `hypridle`, or `xscreensaver`-compatible launcher cleanly (rejecting empty executable strings via validation in installer helpers).
11. **User-Scoped XDG Installation & Status Query Helpers (Zero Root Required):**
    - `resolve_linux_xdg_paths(home_dir, xdg_config_home, xdg_data_home)` resolves standard XDG directories with canonical fallbacks (`~/.local/share/applications`, `~/.config/autostart`, `~/.xscreensaver`, `~/.config/hypr/hypridle.conf`), ignoring empty XDG env vars per XDG Base Directory Spec.
    - `install_desktop_entry_in(paths, gui_exec)` and `install_autostart_idle_in(paths, screensaver_exec, timeout_secs, backend)` create parent directories if needed and write files atomically (same-directory temp file + rename) into user-scoped directories; `remove_autostart_idle_in(paths)` removes `plokplok-idle.desktop` cleanly and returns `Ok(false)` when already absent.
    - `query_linux_integration_status_in(paths, display_server, available_tools)` inspects file existence and returns `LinuxIntegrationStatus`; `query_linux_integration_status()` executes live inspection on `#[cfg(target_os = "linux")]` and returns `Err(LinuxOsError::UnsupportedPlatform)` on non-Linux hosts.
12. **CLI Integration on `plokplok-screensaver`:**
    - Extend `cli.rs` with `LinuxSnippetTarget::{Desktop, Autostart, XScreensaver, Swayidle, Hypridle}` and `CliAction::PrintLinuxSnippet { target, timeout_secs }` parsed via:
      - `--linux-snippet <desktop|autostart|xscreensaver|swayidle|hypridle>` (also supporting `=` syntax)
      - `--idle-timeout <SECS>` (optional positive integer, clamped to `60..=7200`, defaulting to `300`)
    - Preserve 100% backward compatibility with all `P3-S1` flags (`--preview`, `--skin`, etc.) and all `P3-S2` Windows `.scr` flags (`/s`, `/c`, `/p`).
    - When `CliAction::PrintLinuxSnippet` is selected in `main.rs`, print the generated snippet to stdout and exit `0` without opening any window or modifying any file.

## 4. Data & Interface Contracts

### `crates/plokplok-macos-saver` Public API
- `pub const MACOS_SAVER_BUNDLE_NAME: &str = "PlokPlok.saver";`
- `pub const MACOS_SAVER_BUNDLE_ID: &str = "io.github.keithponcardas.plokplok.saver";`
- `pub const MACOS_SAVER_EXECUTABLE: &str = "PlokPlok";`
- `pub const MACOS_SAVER_PRINCIPAL_CLASS: &str = "PlokPlokSaverView";`
- `pub const MACOS_MIN_SYSTEM_VERSION: &str = "11.0";`
- `pub const PREVIEW_IDLE_CAP_SECS: f64 = 1.0;`
- `pub struct SaverBundleMetadata { ... }` + `generate_info_plist(&SaverBundleMetadata) -> String`
- `pub struct BundleValidationReport { ... }` + `pub enum BundleValidationError { ... }` + `validate_saver_bundle(bundle_root: &Path) -> Result<BundleValidationReport, BundleValidationError>`
- `pub struct SaverRenderDriver` + `pub struct SaverFrameOutput<'a> { pub width: u32, pub height: u32, pub rgba: &'a [u8], pub next_interval_secs: f64, pub is_animating: bool }`
- `#[cfg(target_os = "macos")]` Objective-C class export `PlokPlokSaverView` subclassing `ScreenSaverView`.

### `crates/plokplok-screensaver` Public API Additions
- **`macos_os` module:**
  - `MacOsScreensaverStatus`, `MacOsError`
  - `is_plokplok_saver_bundle`, `resolve_macos_saver_install_dirs`, `resolve_macos_saver_source_candidates`, `parse_macos_defaults_module_dict`, `validate_saver_bundle_dir`
  - `query_macos_screensaver_status`, `install_macos_saver_bundle`, `open_macos_screensaver_settings`
- **`linux_os` module:**
  - `LinuxDisplayServer`, `LinuxIdleBackend`, `LinuxXdgPaths`, `LinuxIntegrationStatus`, `LinuxOsError`
  - `DEFAULT_LINUX_IDLE_TIMEOUT_SECS`, `MIN_LINUX_IDLE_TIMEOUT_SECS`, `MAX_LINUX_IDLE_TIMEOUT_SECS`, `clamp_idle_timeout_secs`
  - `detect_display_server_from_env`, `detect_display_server`, `recommend_idle_backend`
  - `quote_desktop_exec`, `generate_desktop_entry`, `generate_xscreensaver_entry`, `generate_swayidle_command`, `generate_hypridle_snippet`, `generate_autostart_desktop_entry`
  - `resolve_linux_xdg_paths`, `query_linux_integration_status_in`, `query_linux_integration_status`, `install_desktop_entry_in`, `install_autostart_idle_in`, `remove_autostart_idle_in`
- **`cli` module:**
  - `LinuxSnippetTarget`, `CliAction::PrintLinuxSnippet { target: LinuxSnippetTarget, timeout_secs: u32 }`

### Workspace Dependency Additions (Target-Gated Only)
- Add macOS-only dependencies in root `Cargo.toml` and `[target.'cfg(target_os = "macos")'.dependencies]` in `crates/plokplok-macos-saver/Cargo.toml`:
  - `objc2 = "0.6"`
  - `objc2-foundation = { version = "0.3", features = ["NSGeometry", "NSString", "NSObject"] }`
  - `objc2-app-kit = { version = "0.3", features = ["NSBitmapImageRep", "NSGraphics", "NSGraphicsContext", "NSImageRep", "NSResponder", "NSView", "NSWindow"] }`
- Zero new runtime dependencies added to Windows or Linux targets!

## 5. Edge Cases, Error Handling & Security
- **Cross-Platform Compilation Hygiene:** All macOS Objective-C FFI (`objc2*`) is strictly gated under `#[cfg(target_os = "macos")]` so Windows and Linux builds never pull Apple frameworks or emit unused-import / dead-code warnings. Similarly, Linux `winit` X11/Wayland platform extension imports are gated under `#[cfg(target_os = "linux")]`.
- **Zero-Dimension & Retina Surfaces:** `SaverRenderDriver::render_frame` and `PlokPlokSaverView::drawRect:` reject `0×0` bounds safely and clamp extreme backing dimensions gracefully so minimized or transitioning macOS System Settings preview views never panic or OOM.
- **Injection & Escaping Safety:**
  - `generate_info_plist` escapes all XML metacharacters (`&`, `<`, `>`, `"`, `'`) to prevent malformed XML.
  - `quote_desktop_exec` and idle-daemon snippet generators reject control characters/newlines (`\n`, `\r`, `\0`) in executable paths and safely escape quotes/spaces so generated `.desktop`, `swayidle`, `hypridle`, and `.xscreensaver` snippets cannot inject arbitrary commands or corrupt user config files.
- **Non-Destructive Atomic Writes:** `install_desktop_entry_in` and `install_autostart_idle_in` write via unique same-directory temporary files followed by atomic rename and never overwrite unrelated user files (e.g., existing `~/.xscreensaver` or `hypridle.conf` are never blindly clobbered).
- **Least Privilege:** All macOS and Linux runtime install helpers operate strictly inside user-owned home/XDG directories with zero `sudo` or admin elevation required.
- **Memory & FFI Safety:** Every `unsafe` block inside `#[cfg(target_os = "macos")]` carries a `// SAFETY:` comment explaining Objective-C main-thread invariants, lifetime guarantees for `NSBitmapImageRep` bitmap planes (drawn synchronously before `rgba_scratch` is mutated or dropped), and `msg_send!` contracts.

## 6. Acceptance Criteria
- [ ] `crates/plokplok-macos-saver` implements cross-platform `bundle` (`SaverBundleMetadata`, `generate_info_plist`, `validate_saver_bundle`), cross-platform `SaverRenderDriver` (rendering via `plokplok-render` + idle-first `TickScheduler` intervals), and `#[cfg(target_os = "macos")]` pure-Rust `objc2`/`objc2-app-kit` `PlokPlokSaverView` subclassing `ScreenSaverView` with documented `// SAFETY:` blocks.
- [ ] `scripts/macos/build_saver_bundle.sh` deterministically assembles `PlokPlok.saver/Contents/{Info.plist,MacOS/PlokPlok,Resources/{thumbnail.png,thumbnail@2x.png}}`, and an automated test stages a bundle with the real `assets/icons/macos/thumbnail*.png` files and validates it via `validate_saver_bundle`.
- [ ] `crates/plokplok-screensaver/src/macos_os.rs` provides cross-platform path resolution, bundle validation, `defaults` output parsing, and macOS-gated status query, per-user `.saver` installation (`~/Library/Screen Savers/PlokPlok.saver`), and System Settings launch helpers.
- [ ] `crates/plokplok-screensaver/src/linux_os.rs` provides display-server detection (`Wayland`/`X11`/`Unknown`), idle-backend recommendation, valid XDG `.desktop` / autostart entry generators, `xscreensaver` / `swayidle` / `hypridle` snippet generators, atomic user-scoped install/remove helpers, and status inspection—plus Linux `winit` X11/Wayland `app_id`/`WM_CLASS` (`"plokplok"`) wiring and `--linux-snippet` CLI output.
- [ ] Comprehensive unit and integration tests cover `Info.plist` XML generation/escaping, `.saver` bundle validation (pass & failure cases), `SaverRenderDriver` rendering and idle-first intervals, `macos_os` pure helpers, `linux_os` display detection, escaping/injection guards, snippet generation, atomic XDG install/remove, and CLI `--linux-snippet` parsing.
- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo check --workspace`, and `cargo build --workspace` all pass with zero errors and zero warnings.

## 7. Open Questions & Ambiguities
None — all ambiguities resolved.
