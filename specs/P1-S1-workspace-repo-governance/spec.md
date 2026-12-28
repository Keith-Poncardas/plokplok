---
artifact: spec
status: approved
version: 2
updated_at: '2026-12-27T14:54:41Z'
upstream_hashes:
  project_context: 705b3c337820bd253650c309d12f93022b0499e3d272978c94fe56841cea9f7c
  design: 34f4b2cfdb63e3fa9758247347aa5909a238792d65da98c13c007830defadd1b
---

# Specification: P1-S1 — Cargo Workspace, Dual Licensing & Repository Governance

## 1. Traceability
- **Roadmap Phase:** `PHASE-1` — Workspace Foundation, Brand Assets & Configuration Core
- **Specification ID:** `P1-S1`
- **Depends On:** None
- **Project Context References:**
  - Section 4.5 (Git Workflow, Branch Protection, Licensing & SemVer Releases)
  - Section 5 (Technology Stack & Architectural Constraints)
  - Section 7 (Non-Functional Requirements — Maintainability, Contributor Experience & Release Integrity)
- **ADR References:**
  - `ADR-001` (Pure-Rust Dual-Surface Architecture)
  - `ADR-002` (Native Cross-Platform Screensaver Integration)
  - `ADR-005` (Distribution Packaging, Website & Dual Licensing)

## 2. Objective & Scope
Establish the foundational, idiomatic pure-Rust Cargo workspace for **PlokPlok**, enforce strict workspace-wide formatting and linting baselines, transition the repository to standard Rust dual licensing (`MIT OR Apache-2.0`), introduce contributor and GitHub PR/Issue governance templates, and wire deterministic verification commands into `.agentic/config.yaml`.

### In Scope
- Virtual root `Cargo.toml` configuring shared workspace metadata, centralized internal dependency paths, workspace-wide Rust/Clippy lints, and optimized release build profiles.
- Five modular crate stubs under `crates/` reflecting PlokPlok's dual-surface architecture:
  - `crates/plokplok-core` (`lib`)
  - `crates/plokplok-render` (`lib`)
  - `crates/plokplok-screensaver` (`lib` + `bin` `plokplok-screensaver`)
  - `crates/plokplok-gui` (`lib` + `bin` `plokplok`)
  - `crates/plokplok-macos-saver` (`lib` with `crate-type = ["cdylib", "rlib"]`, cross-platform safe)
- Minimal documented stub APIs and unit smoke tests across all 5 crates verifying inter-crate dependency wiring without adding external third-party crates yet.
- Stable formatting and linting configs (`rustfmt.toml`, `clippy.toml`).
- Dual licensing: `LICENSE-MIT` and `LICENSE-APACHE` (`Copyright (c) 2026 Keith Poncardas`), replacing the single initial `LICENSE` file.
- Expanded repository `.gitignore` tailored to a cross-platform Rust desktop workspace (preserving `Cargo.lock` for binary reproducibility).
- Contributor documentation (`CONTRIBUTING.md`) and GitHub governance templates (`.github/PULL_REQUEST_TEMPLATE.md`, `.github/ISSUE_TEMPLATE/bug_report.yml`, `.github/ISSUE_TEMPLATE/feature_request.yml`, `.github/ISSUE_TEMPLATE/config.yml`).
- Populated `commands.test`, `commands.lint`, `commands.typecheck`, and `commands.build` in `.agentic/config.yaml` so `atool verify` runs deterministic Cargo gates.

### Out of Scope
- Official PlokPlok logo SVG and multi-OS icon assets (`.ico`, `.icns`, NSIS BMPs, hicolor PNGs) — covered in `P1-S2`.
- `AppConfig` schema, TOML persistence, clock formatting, OLED pixel-shift math, and `ClockSkin` trait definitions — covered in `P1-S3`.
- External third-party dependencies (`serde`, `toml`, `directories`, `tiny-skia`, `winit`, `softbuffer`, `iced`, `objc2`, etc.) — introduced in their respective owning specs (`P1-S3` through `P4-S1`).
- GitHub Actions CI/CD workflows (`.github/workflows/ci.yml`, `release.yml`, `pages.yml`), installer scripts, and branch protection guide — covered in `P5-S1` and `P5-S3`.
- Full 16-section `README.md` and visual mockups — covered in `P5-S2`.
- Dedicated static download website (`website/`) — covered in `P5-S3`.
- UI/UX implementation — not applicable in `P1-S1` (no visual UI surfaces are created here).

## 3. Functional Requirements

### 3.1 Root Cargo Workspace (`Cargo.toml`)
1. Define a virtual Cargo workspace at repository root (`Cargo.toml`) using `resolver = "3"` and listing all five member crates under `crates/`:
   - `crates/plokplok-core`
   - `crates/plokplok-render`
   - `crates/plokplok-screensaver`
   - `crates/plokplok-gui`
   - `crates/plokplok-macos-saver`
2. Define shared metadata in `[workspace.package]` inherited by all member crates:
   - `version = "0.1.0"`
   - `edition = "2024"`
   - `rust-version = "1.85"`
   - `license = "MIT OR Apache-2.0"`
   - `authors = ["Keith Poncardas"]`
   - `repository = "https://github.com/Keith-Poncardas/plokplok"`
   - `homepage = "https://keith-poncardas.github.io/plokplok"`
   - `readme = "README.md"`
   - `keywords = ["screensaver", "clock", "flip-clock", "fliqlo", "desktop"]`
   - `categories = ["gui", "multimedia"]`
3. Declare internal workspace crates under `[workspace.dependencies]` using relative paths (`plokplok-core`, `plokplok-render`, `plokplok-screensaver`) so downstream specs reference workspace dependencies consistently.
4. Configure strict workspace-wide lints inherited via `[lints] workspace = true` in every crate:
   - `[workspace.lints.rust]`: `unsafe_code = "warn"`, `unused_extern_crates = "warn"`, `unused_import_braces = "warn"`, `unused_qualifications = "warn"`.
   - `[workspace.lints.clippy]`: `all = { level = "warn", priority = -1 }`, `dbg_macro = "warn"`, `todo = "warn"`, `unimplemented = "warn"`, `undocumented_unsafe_blocks = "warn"`.
5. Configure `[profile.release]` for lightweight, high-performance native binaries:
   - `opt-level = 3`
   - `lto = "thin"`
   - `codegen-units = 1`
   - `strip = true`
   - `panic = "abort"` (release profile only, keeping dev/test unwinding intact for `cargo test`).

### 3.2 Workspace Member Crate Stubs & Dependency Graph
1. Every member crate MUST inherit `version`, `edition`, `rust-version`, `license`, `authors`, `repository`, and `homepage` from `[workspace.package]`, inherit `[lints] workspace = true`, set `publish = false` (desktop application workspace crates are not published to crates.io in v1), and include a clear `description`.
2. Enforce the clean layered dependency DAG (zero cycles, zero WebView/browser dependencies):
   - `plokplok-core` (`lib`): no internal dependencies.
   - `plokplok-render` (`lib`): depends on `plokplok-core`.
   - `plokplok-screensaver` (`lib` + `[[bin]] name = "plokplok-screensaver"`): depends on `plokplok-core`, `plokplok-render`.
   - `plokplok-gui` (`lib` + `[[bin]] name = "plokplok"`): depends on `plokplok-core`, `plokplok-render`, `plokplok-screensaver`.
   - `plokplok-macos-saver` (`[lib] crate-type = ["cdylib", "rlib"]`): depends on `plokplok-core`, `plokplok-render`.
3. Each crate's `src/lib.rs` MUST include:
   - A crate-level doc comment (`//!`) describing its architectural responsibility.
   - A lightweight public metadata helper (e.g., `pub const APP_NAME: &str = "PlokPlok";` in `plokplok-core` and a crate descriptor/summary function in downstream crates referencing upstream crate constants) proving compile-time inter-crate wiring.
   - At least one unit test (`#[cfg(test)]`) verifying the crate's stub contract and dependency wiring.
4. Binary entrypoints (`crates/plokplok-screensaver/src/main.rs` and `crates/plokplok-gui/src/main.rs`) MUST compile cleanly, invoke their respective library entrypoint stub, and exit with status `0`.
5. `plokplok-macos-saver` MUST compile and pass unit tests cleanly with zero warnings on Windows, Linux, and macOS by gating macOS-specific FFI hooks behind `#[cfg(target_os = "macos")]` and providing a clean cross-platform fallback stub on non-macOS hosts.

### 3.3 Formatting & Clippy Configuration
1. Create `rustfmt.toml` at repository root using strictly stable `rustfmt` keys (zero nightly-only options that emit warnings on stable toolchains):
   - `edition = "2024"`
   - `max_width = 100`
   - `tab_spaces = 4`
   - `newline_style = "Unix"` (aligns with `.gitattributes` LF normalization)
   - `use_small_heuristics = "Default"`
2. Create `clippy.toml` at repository root setting `msrv = "1.85"` and `cognitive-complexity-threshold = 25`.

### 3.4 Dual Licensing (`MIT OR Apache-2.0`)
1. Add `LICENSE-MIT` at repository root containing the MIT License attributed to `Copyright (c) 2026 Keith Poncardas`.
2. Add `LICENSE-APACHE` at repository root containing the complete Apache License, Version 2.0 text with copyright notice for `2026 Keith Poncardas`.
3. Remove the initial single `LICENSE` file so the repository unambiguously declares dual `MIT OR Apache-2.0` licensing consistent with Rust ecosystem norms and `Cargo.toml` metadata.

### 3.5 Repository Hygiene & Contributor Governance
1. Update `.gitignore` to ignore Rust build artifacts (`target/`, `debug/`, `**/*.rs.bk`, `*.pdb`), OS metadata (`.DS_Store`, `Thumbs.db`, `Desktop.ini`), local editor/IDE state (`.idea/`, `.vscode/`, `*.swp`, `*.swo`), local logs/env files (`*.log`, `.env`, `.env.*`), and generated installer/package outputs (`dist/`, `*.exe`, `*.scr`, `*.dmg`, `*.pkg`, `*.AppImage`, `*.deb`), while **not** ignoring `Cargo.lock` (binary crates commit `Cargo.lock` for deterministic builds).
2. Create `CONTRIBUTING.md` at repository root documenting:
   - Pure-Rust architecture & "Less Is More" dependency philosophy (no WebView/Electron/Tauri).
   - Gitflow branching model (`main` = stable production releases, `development` = integration branch, `feature/<name>` and `fix/<name>` contributor branches targeting `development`).
   - Conventional Commits specification (`feat`, `fix`, `refactor`, `docs`, `test`, `chore`, `perf`).
   - Mandatory local verification checks before opening a PR (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`).
   - Human-gated review policy (passing CI is necessary but never sufficient; maintainer review, manual testing, and approval are mandatory).
   - Dual licensing statement (`MIT OR Apache-2.0`) for all contributions.
3. Create GitHub governance templates under `.github/`:
   - `.github/PULL_REQUEST_TEMPLATE.md`: Target branch reminder (`development`), linked issue field, summary of changes, verification checklist (`cargo fmt`, `cargo clippy`, `cargo test`, manual OS verification), visual screenshot/recording section for UI changes, and pure-Rust / dual-license confirmation checkboxes.
   - `.github/ISSUE_TEMPLATE/bug_report.yml`: Structured GitHub Issue Form collecting OS & version, PlokPlok version, active clock skin/settings, steps to reproduce, expected vs. actual behavior, and logs/screenshots.
   - `.github/ISSUE_TEMPLATE/feature_request.yml`: Structured GitHub Issue Form collecting problem/motivation, proposed solution, alignment with PlokPlok's lightweight pure-Rust goals, and optional visual references.
   - `.github/ISSUE_TEMPLATE/config.yml`: Issue chooser configuration disabling blank issues (`blank_issues_enabled: false`) and providing helpful guidance/links.

### 3.6 Deterministic Verification Commands (`.agentic/config.yaml`)
1. Populate the `commands:` block in `.agentic/config.yaml`:
   - `test: 'cargo test --workspace'`
   - `lint: 'cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings'`
   - `typecheck: 'cargo check --workspace --all-targets'`
   - `build: 'cargo build --workspace'`
2. Preserve all existing settings in `.agentic/config.yaml` intact.

## 4. Data & Interface Contracts

### Workspace Crate Dependency Graph
```text
plokplok-gui (bin: plokplok, lib)
 ├── plokplok-screensaver (bin: plokplok-screensaver, lib)
 │    ├── plokplok-render (lib)
 │    │    └── plokplok-core (lib)
 │    └── plokplok-core (lib)
 ├── plokplok-render (lib)
 └── plokplok-core (lib)

plokplok-macos-saver (lib: cdylib + rlib)
 ├── plokplok-render (lib)
 └── plokplok-core (lib)
```

### Stub Module Public Interface Contracts (P1-S1 Baseline)
- `plokplok_core`:
  - `pub const APP_NAME: &str = "PlokPlok";`
  - `pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");`
  - `pub fn app_identity() -> String` — returns formatted `"PlokPlok <version>"`.
- `plokplok_render`:
  - `pub fn renderer_info() -> String` — references `plokplok_core::APP_NAME` to confirm compile-time linkage.
- `plokplok_screensaver`:
  - `pub fn runtime_info() -> String` — references `plokplok_core::APP_NAME` and `plokplok_render::renderer_info()`.
  - `src/main.rs` invokes `plokplok_screensaver::runtime_info()` cleanly and exits `0`.
- `plokplok_gui`:
  - `pub fn gui_info() -> String` — references `plokplok_core::APP_NAME`, `plokplok_render::renderer_info()`, and `plokplok_screensaver::runtime_info()`.
  - `src/main.rs` invokes `plokplok_gui::gui_info()` cleanly and exits `0`.
- `plokplok_macos_saver`:
  - `pub fn saver_info() -> String` — references `plokplok_core::APP_NAME` and `plokplok_render::renderer_info()`; exposes a `#[cfg(target_os = "macos")]` module boundary ready for `P3-S3` without warning on non-macOS hosts.

### Files Created / Modified
- **Created:**
  - `Cargo.toml`
  - `rustfmt.toml`
  - `clippy.toml`
  - `LICENSE-MIT`
  - `LICENSE-APACHE`
  - `CONTRIBUTING.md`
  - `.github/PULL_REQUEST_TEMPLATE.md`
  - `.github/ISSUE_TEMPLATE/bug_report.yml`
  - `.github/ISSUE_TEMPLATE/feature_request.yml`
  - `.github/ISSUE_TEMPLATE/config.yml`
  - `crates/plokplok-core/{Cargo.toml,src/lib.rs}`
  - `crates/plokplok-render/{Cargo.toml,src/lib.rs}`
  - `crates/plokplok-screensaver/{Cargo.toml,src/lib.rs,src/main.rs}`
  - `crates/plokplok-gui/{Cargo.toml,src/lib.rs,src/main.rs}`
  - `crates/plokplok-macos-saver/{Cargo.toml,src/lib.rs}`
- **Modified:**
  - `.gitignore`
  - `.agentic/config.yaml` (populating `commands.{test,lint,typecheck,build}`)
- **Removed:**
  - `LICENSE` (superseded by `LICENSE-MIT` + `LICENSE-APACHE`)

## 5. Edge Cases, Error Handling & Security
- **Cross-Platform `cdylib` Compilation (`plokplok-macos-saver`):** Declaring `crate-type = ["cdylib", "rlib"]` ensures `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` work cleanly on Windows, Linux, and macOS (pure `cdylib`-only crates cannot be linked by Rust integration tests cleanly). All future macOS-only FFI code and crates must stay strictly behind `cfg(target_os = "macos")`.
- **Line-Ending Consistency Across Windows/Linux/macOS:** Setting `newline_style = "Unix"` in `rustfmt.toml` aligns with `.gitattributes` (`* text=auto`) so `cargo fmt --all -- --check` produces identical results on Windows development machines and Linux/macOS CI runners.
- **Stable Toolchain Compatibility:** Only stable `rustfmt.toml` options are used so `cargo fmt` never fails or emits unstable-option warnings on standard Rust stable installations.
- **`Cargo.lock` Retention:** Because `plokplok-gui` and `plokplok-screensaver` are binary crates, `.gitignore` MUST NOT ignore `Cargo.lock`, ensuring reproducible dependency resolution across contributors and release builds.
- **Zero `unsafe` by Default:** Workspace lint `unsafe_code = "warn"` combined with `-D warnings` guarantees no accidental `unsafe` blocks slip into pure-Rust crates; future OS FFI modules (Phase 3) must explicitly opt in with `#[allow(unsafe_code)]` and `// SAFETY:` comments (`undocumented_unsafe_blocks = "warn"`).
- **Zero External Network Dependency in P1-S1:** Because P1-S1 adds zero external crates, workspace compilation, linting, and testing execute deterministically even in offline environments.

## 6. Acceptance Criteria
- [ ] Root `Cargo.toml` defines a virtual workspace with `plokplok-core`, `plokplok-render`, `plokplok-screensaver`, `plokplok-gui`, and `plokplok-macos-saver` under `crates/`, inheriting shared `[workspace.package]` metadata and `[workspace.lints]`.
- [ ] `cargo check --workspace --all-targets` passes with zero errors and zero warnings.
- [ ] `cargo fmt --all -- --check` passes with zero formatting diffs and zero unstable-option warnings.
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes with zero warnings across all five crates (including `plokplok-macos-saver` on non-macOS hosts).
- [ ] `cargo test --workspace` passes with unit tests executing across all five crates.
- [ ] `cargo build --workspace` builds cleanly, producing both `plokplok` and `plokplok-screensaver` binaries without warnings.
- [ ] Both `LICENSE-MIT` and `LICENSE-APACHE` exist at repository root with `Copyright (c) 2026 Keith Poncardas`, old single `LICENSE` is removed, and root `Cargo.toml` declares `license = "MIT OR Apache-2.0"`.
- [ ] `rustfmt.toml`, `clippy.toml`, updated `.gitignore`, `CONTRIBUTING.md`, `.github/PULL_REQUEST_TEMPLATE.md`, and `.github/ISSUE_TEMPLATE/{bug_report.yml,feature_request.yml,config.yml}` exist and are valid, well-structured, and aligned with Project Context Section 4.5 & Section 5.
- [ ] `.agentic/config.yaml` configures `commands.{test,lint,typecheck,build}`, and `atool verify P1-S1 --json` executes all four verification checks with exit code `0`.

## 7. Open Questions & Ambiguities
None — all ambiguities resolved.
