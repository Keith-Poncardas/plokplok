# Implementation Plan: P1-S1 — Cargo Workspace, Dual Licensing & Repository Governance

## 1. Technical Approach

### Workspace Architecture & Module Boundaries
Establish a clean, virtual pure-Rust Cargo workspace (`resolver = "3"`, `edition = "2024"`, `rust-version = "1.85"`) under `crates/` implementing PlokPlok's layered dual-surface architecture (`ADR-001`, `ADR-002`) with zero external third-party dependencies in `P1-S1`:

1. **`crates/plokplok-core` (`lib`):** Zero internal dependencies. Owns shared app metadata constants (`APP_NAME`, `APP_VERSION`, `app_identity()`) as the P1-S1 stub; will house `AppConfig`, TOML persistence, clock state, and `ClockSkin` contracts in `P1-S3`.
2. **`crates/plokplok-render` (`lib`):** Depends on `plokplok-core`. Exposes `renderer_info()` referencing `plokplok_core::APP_NAME` to validate DAG linkage; will house the CPU-first `tiny-skia` renderer and 6 skins in `P2-S1`/`P2-S2`.
3. **`crates/plokplok-screensaver` (`lib` + `[[bin]] name = "plokplok-screensaver"`):** Depends on `plokplok-core` and `plokplok-render`. Exposes `runtime_info()` and a minimal clean binary entrypoint; will house `winit`/`softbuffer` runtime and native Windows/Linux integration in `P3-S1`–`P3-S3`.
4. **`crates/plokplok-gui` (`lib` + `[[bin]] name = "plokplok"`):** Depends on `plokplok-core`, `plokplok-render`, and `plokplok-screensaver`. Exposes `gui_info()` and the primary user-facing `plokplok` binary entrypoint; will house the compact `iced` management window in `P4-S1`/`P4-S2`.
5. **`crates/plokplok-macos-saver` (`lib`, `crate-type = ["cdylib", "rlib"]`):** Depends on `plokplok-core` and `plokplok-render`. Includes `rlib` alongside `cdylib` so `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` succeed seamlessly on Windows, Linux, and macOS. Reserves a clean `#[cfg(target_os = "macos")]` module boundary (`mod macos`) with a warning-free non-macOS fallback so cross-platform checks remain green before and after `P3-S3`.

### Shared Metadata, Lints & Build Profiles
- Centralize `version`, `edition`, `rust-version`, `license = "MIT OR Apache-2.0"`, `authors`, `repository`, `homepage`, `readme`, `keywords`, and `categories` under `[workspace.package]`.
- Centralize internal path dependencies under `[workspace.dependencies]` so member crates inherit cleanly with `{ workspace = true }`.
- Enforce `[workspace.lints.rust]` (`unsafe_code = "warn"`, `unused_extern_crates = "warn"`, `unused_import_braces = "warn"`, `unused_qualifications = "warn"`) and `[workspace.lints.clippy]` (`all = { level = "warn", priority = -1 }`, `dbg_macro = "warn"`, `todo = "warn"`, `unimplemented = "warn"`, `undocumented_unsafe_blocks = "warn"`), inherited via `[lints] workspace = true` in every crate.
- Configure `[profile.release]` (`opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = true`, `panic = "abort"`) for compact, low-overhead native release binaries while keeping default unwinding in dev/test builds.
- Pair stable `rustfmt.toml` (`edition = "2024"`, `max_width = 100`, `tab_spaces = 4`, `newline_style = "Unix"`, `use_small_heuristics = "Default"`) and `clippy.toml` (`msrv = "1.85"`, `cognitive-complexity-threshold = 25`).

### Licensing, Governance & Verification Wiring
- Replace the initial single `LICENSE` file with dual `LICENSE-MIT` and `LICENSE-APACHE` (`Copyright (c) 2026 Keith Poncardas`) matching `license = "MIT OR Apache-2.0"`.
- Expand `.gitignore` for Rust/OS/IDE/installer build outputs while preserving `Cargo.lock` (recommended for workspaces producing binary executables).
- Add `CONTRIBUTING.md` and `.github/` PR and Issue Form templates reflecting the pure-Rust constraint, Gitflow (`main` / `development` / `feature/*` / `fix/*`), Conventional Commits, mandatory local checks, human-gated review policy, and dual licensing.
- Configure `.agentic/config.yaml` `commands.{test,lint,typecheck,build}` so `atool verify P1-S1 --json` deterministically runs the full Cargo verification suite.

### UI / Design System Alignment
- Not applicable — `P1-S1` establishes workspace and repository governance foundations only; UI implementation begins in `P2-S1` and `P4-S1`.

### API/CLI Contracts, Error Handling & Backward Compatibility
- All 5 crates expose deterministic, panic-free stub metadata functions (`app_identity`, `renderer_info`, `runtime_info`, `gui_info`, `saver_info`) and both binary entrypoints (`plokplok`, `plokplok-screensaver`) exit cleanly with exit code `0`.
- Strict `newline_style = "Unix"` matches `.gitattributes` (`* text=auto`) to prevent Windows vs. Linux `cargo fmt --check` drift.
- Removing `LICENSE` in favor of `LICENSE-MIT` + `LICENSE-APACHE` is clean on a greenfield repository before the first tagged release.

## 2. Planned File Changes

### Create
- `Cargo.toml` — Root virtual Cargo workspace manifest (`members`, `resolver`, `workspace.package`, `workspace.dependencies`, `workspace.lints`, `profile.release`).
- `rustfmt.toml` — Stable Rust formatting configuration with LF normalization.
- `clippy.toml` — Clippy MSRV (`1.85`) and cognitive complexity configuration.
- `LICENSE-MIT` — MIT License text attributed to `Copyright (c) 2026 Keith Poncardas`.
- `LICENSE-APACHE` — Complete Apache License, Version 2.0 text attributed to `2026 Keith Poncardas`.
- `CONTRIBUTING.md` — Contributor workflow, pure-Rust rules, Gitflow branching, Conventional Commits, local checks, human-gated review policy, and dual-license terms.
- `.github/PULL_REQUEST_TEMPLATE.md` — Structured PR checklist targeting `development`.
- `.github/ISSUE_TEMPLATE/bug_report.yml` — GitHub Issue Form for bug reports.
- `.github/ISSUE_TEMPLATE/feature_request.yml` — GitHub Issue Form for feature requests.
- `.github/ISSUE_TEMPLATE/config.yml` — Issue chooser configuration (`blank_issues_enabled: false`).
- `crates/plokplok-core/Cargo.toml` — Core library manifest inheriting workspace metadata/lints.
- `crates/plokplok-core/src/lib.rs` — Core crate doc, `APP_NAME`, `APP_VERSION`, `app_identity()`, and unit tests.
- `crates/plokplok-render/Cargo.toml` — Renderer library manifest depending on `plokplok-core`.
- `crates/plokplok-render/src/lib.rs` — Renderer crate doc, `renderer_info()`, and unit tests.
- `crates/plokplok-screensaver/Cargo.toml` — Screensaver crate manifest (`lib` + `bin: plokplok-screensaver`).
- `crates/plokplok-screensaver/src/lib.rs` — Runtime crate doc, `runtime_info()`, and unit tests.
- `crates/plokplok-screensaver/src/main.rs` — Minimal screensaver binary entrypoint calling `runtime_info()`.
- `crates/plokplok-gui/Cargo.toml` — GUI crate manifest (`lib` + `bin: plokplok`).
- `crates/plokplok-gui/src/lib.rs` — GUI crate doc, `gui_info()`, and unit tests.
- `crates/plokplok-gui/src/main.rs` — Minimal management GUI binary entrypoint calling `gui_info()`.
- `crates/plokplok-macos-saver/Cargo.toml` — macOS `.saver` crate manifest (`crate-type = ["cdylib", "rlib"]`).
- `crates/plokplok-macos-saver/src/lib.rs` — Cross-platform-safe stub with `#[cfg(target_os = "macos")]` module boundary, `saver_info()`, and unit tests.

### Modify
- `.gitignore` — Add OS metadata, IDE state, local log/env, and installer artifact ignore rules while keeping `Cargo.lock` tracked.
- `.agentic/config.yaml` — Populate `commands.test`, `commands.lint`, `commands.typecheck`, and `commands.build`.

### Delete
- `LICENSE` — Superseded by dual `LICENSE-MIT` and `LICENSE-APACHE`.

## 3. Data & Migration Plan
None — PlokPlok is database-free (`workflow.database.enabled: false`), and local TOML configuration persistence is introduced in `P1-S3`.

## 4. Verification & Test Strategy

| Acceptance Criterion (`spec.md` Section 6) | Verification Method |
|---|---|
| 1. Root `Cargo.toml` defines 5-crate virtual workspace inheriting metadata & lints | Inspect `Cargo.toml` + `crates/*/Cargo.toml` and verify via `cargo metadata --no-deps --format-version 1` |
| 2. `cargo check --workspace --all-targets` passes cleanly | Run `cargo check --workspace --all-targets` (also executed via `atool verify`) |
| 3. `cargo fmt --all -- --check` passes with zero diffs/warnings | Run `cargo fmt --all -- --check` (also executed via `atool verify`) |
| 4. `cargo clippy --workspace --all-targets -- -D warnings` passes with zero warnings | Run `cargo clippy --workspace --all-targets -- -D warnings` across all 5 crates including `plokplok-macos-saver` |
| 5. `cargo test --workspace` passes unit tests across all 5 crates | Unit tests in `plokplok-core`, `plokplok-render`, `plokplok-screensaver`, `plokplok-gui`, and `plokplok-macos-saver` verifying identity & DAG linkage |
| 6. `cargo build --workspace` builds `plokplok` and `plokplok-screensaver` binaries cleanly | Run `cargo build --workspace` and confirm both binaries exist and exit `0` |
| 7. Dual licenses (`LICENSE-MIT`, `LICENSE-APACHE`), old `LICENSE` removed, matching `Cargo.toml` | Verify file presence/absence, copyright attribution, and `license = "MIT OR Apache-2.0"` |
| 8. Governance & hygiene files (`rustfmt.toml`, `clippy.toml`, `.gitignore`, `CONTRIBUTING.md`, `.github/*`) valid | Validate YAML syntax of `.github/ISSUE_TEMPLATE/*.yml`, check `Cargo.lock` is not ignored (`git check-ignore`), and review template completeness |
| 9. `.agentic/config.yaml` commands configured & `atool verify P1-S1 --json` exits `0` | Run `atool verify P1-S1 --json` and inspect structured pass result for `test`, `lint`, `typecheck`, and `build` |
