# Implementation Tasks: P1-S1 — Cargo Workspace, Dual Licensing & Repository Governance

- [x] Task 1: Create root `Cargo.toml` virtual workspace manifest with shared `[workspace.package]` metadata, `[workspace.dependencies]`, `[workspace.lints]`, and `[profile.release]`
- [x] Task 2: Create `rustfmt.toml` (stable options, `edition = "2024"`, `newline_style = "Unix"`) and `clippy.toml` (`msrv = "1.85"`)
- [x] Task 3: Scaffold `crates/plokplok-core` (`Cargo.toml`, `src/lib.rs`) with crate metadata constants, `app_identity()`, and unit tests
- [x] Task 4: Scaffold `crates/plokplok-render` (`Cargo.toml`, `src/lib.rs`) depending on `plokplok-core` with `renderer_info()` and unit tests
- [x] Task 5: Scaffold `crates/plokplok-screensaver` (`Cargo.toml`, `src/lib.rs`, `src/main.rs`) with `runtime_info()`, binary target `plokplok-screensaver`, and unit tests
- [x] Task 6: Scaffold `crates/plokplok-gui` (`Cargo.toml`, `src/lib.rs`, `src/main.rs`) with `gui_info()`, binary target `plokplok`, and unit tests
- [x] Task 7: Scaffold `crates/plokplok-macos-saver` (`Cargo.toml` with `cdylib` + `rlib`, `src/lib.rs`) with `#[cfg(target_os = "macos")]` boundary, cross-platform fallback, `saver_info()`, and unit tests
- [x] Task 8: Add `LICENSE-MIT` and `LICENSE-APACHE` (`Copyright (c) 2026 Keith Poncardas`) and remove superseded root `LICENSE`
- [x] Task 9: Update `.gitignore` (preserving `Cargo.lock`), create `CONTRIBUTING.md`, and add `.github/PULL_REQUEST_TEMPLATE.md` plus `.github/ISSUE_TEMPLATE/{bug_report.yml,feature_request.yml,config.yml}`
- [x] Task 10: Configure `commands.{test,lint,typecheck,build}` in `.agentic/config.yaml`
- [x] Task 11: Run full verification suite (`atool verify P1-S1 --json`, binary smoke execution, and YAML/ignore validation) and resolve any warnings or issues
