# Implementation Tasks: P3-S2 — Native Windows `.scr` Screensaver Contract & OS Registration

- [x] Task 1: Add Windows-gated `windows-sys` and `winresource` dependencies to workspace and crate manifests (`Cargo.toml`, `crates/plokplok-screensaver/Cargo.toml`, `crates/plokplok-gui/Cargo.toml`) and create Windows PE icon/metadata `build.rs` scripts for `plokplok-screensaver` and `plokplok-gui`
- [x] Task 2: Implement cross-platform Windows `.scr` flag parser (`windows_args.rs`) and integrate `Configure` / `EmbedPreview` / `.scr` no-arg fallback into `cli.rs` with comprehensive unit tests
- [x] Task 3: Extend `RuntimeError` in `runtime.rs` (and share `local_clock_datetime`) and implement `/c` configuration UI candidate discovery & launcher (`windows_config.rs`) with unit tests
- [x] Task 4: Implement embedded `/p <HWND>` Win32 child-window live preview renderer (`windows_preview.rs`) using `ClockRenderer`, `RenderSurface::copy_bgra8`, `TickScheduler`, GDI `StretchDIBits`, and dynamic `SetTimer` with clean teardown
- [x] Task 5: Implement safe Windows Registry / `SystemParametersInfo` helpers and pure `.scr` path matching/validation/discovery utilities (`windows_os.rs`) with RAII handle cleanup and unit tests
- [x] Task 6: Wire all new modules into `lib.rs` and `main.rs` (including release Windows subsystem suppression and `/s`, `/c`, `/p` dispatch)
- [x] Task 7: Add end-to-end integration tests in `crates/plokplok-screensaver/tests/windows_scr_integration.rs` (CLI contracts, PE `.rsrc` icon/version verification, read-only status query, and hidden-HWND `/p` live render smoke test)
- [x] Task 8: Run full workspace verification (`cargo test`, `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo build`) and confirm zero errors and zero warnings
