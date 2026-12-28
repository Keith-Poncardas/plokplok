# Implementation Tasks: P3-S3 — Native macOS `.saver` Bundle (`objc2` FFI) & Linux X11/Wayland Integration

- [x] Task 1: Add macOS-gated `objc2`, `objc2-foundation`, and `objc2-app-kit` dependencies to root `Cargo.toml` and `crates/plokplok-macos-saver/Cargo.toml`
- [x] Task 2: Implement cross-platform macOS `.saver` bundle metadata, XML-escaped `Info.plist` generator, and structural validator in `crates/plokplok-macos-saver/src/bundle.rs`
- [x] Task 3: Implement cross-platform `SaverRenderDriver` with `plokplok-render` RGBA8 output and idle-first `animationTimeInterval` calculation in `crates/plokplok-macos-saver/src/driver.rs`
- [x] Task 4: Implement `#[cfg(target_os = "macos")]` pure-Rust `objc2`/`objc2-app-kit` `PlokPlokSaverView : ScreenSaverView` in `crates/plokplok-macos-saver/src/macos_view.rs`, export modules from `src/lib.rs`, and add `scripts/macos/build_saver_bundle.sh`
- [x] Task 5: Implement macOS screensaver path, validation, `defaults` parsing, and macOS-gated status/install/settings helpers in `crates/plokplok-screensaver/src/macos_os.rs`
- [x] Task 6: Implement Linux X11/Wayland display detection, idle-backend recommendation, injection-safe `.desktop`/autostart/`xscreensaver`/`swayidle`/`hypridle` generators, and atomic user-scoped XDG install/remove helpers in `crates/plokplok-screensaver/src/linux_os.rs`
- [x] Task 7: Wire Linux `app_id`/`WM_CLASS` (`"plokplok"`) in `runtime.rs`, add `--linux-snippet` and `--idle-timeout` to `cli.rs` and `main.rs`, and re-export `macos_os`/`linux_os` from `crates/plokplok-screensaver/src/lib.rs`
- [x] Task 8: Add cross-platform integration tests (`crates/plokplok-macos-saver/tests/bundle_validation.rs` and `crates/plokplok-screensaver/tests/macos_linux_integration.rs`) and run `atool verify P3-S3` to ensure zero warnings and full test pass
