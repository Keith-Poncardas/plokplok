# Contributing to PlokPlok

Thank you for your interest in contributing to **PlokPlok**, an open-source, lightweight, pure-Rust desktop clock screensaver for Windows, Linux, and macOS.

## Core Engineering Principles

PlokPlok follows a strict **"Less Is More"** engineering philosophy:

- **Pure Rust Only (Desktop App):** Never introduce WebView-based runtimes (Electron, Tauri/WebView2, Chromium) or web UI frameworks into the desktop application.
- **CPU-First & Low Overhead:** Prioritize near-zero idle CPU usage, minimal memory footprint, and broad compatibility with older hardware and OS versions.
- **Lean Dependencies:** Avoid unnecessary crates, background daemons, or speculative abstractions.
- **Safe Rust by Default:** Workspace lints enforce `unsafe_code = "warn"` and `undocumented_unsafe_blocks = "warn"`. Any `unsafe` FFI code (such as Win32 or macOS `ScreenSaverView` bindings) must be narrowly isolated, explicitly annotated with `#[allow(unsafe_code)]`, and accompanied by a clear `// SAFETY:` justification.

## Workspace Layout

- `crates/plokplok-core` — Configuration schema, TOML persistence, clock state, and `ClockSkin` contracts
- `crates/plokplok-render` — CPU-first 2D clock rendering engine and built-in clock skins
- `crates/plokplok-screensaver` — Cross-platform screensaver runtime (`plokplok-screensaver` binary) and native OS hooks
- `crates/plokplok-gui` — Compact native management GUI (`plokplok` binary)
- `crates/plokplok-macos-saver` — Pure-Rust macOS `.saver` dynamic library (`cdylib` + `rlib`)

## Branching & Git Workflow

PlokPlok follows a guarded Gitflow model:

- `main` — Stable, production-ready releases only. Direct pushes are restricted.
- `development` — Primary integration branch for ongoing work and testing before release.
- `feature/<short-name>` — New capabilities or enhancements branched from and targeting `development`.
- `fix/<short-name>` — Bug fixes branched from and targeting `development`.

### Commit Messages

Use [Conventional Commits](https://www.conventionalcommits.org/):

- `feat(scope): ...` — New user-facing or internal feature
- `fix(scope): ...` — Bug fix
- `refactor(scope): ...` — Code restructuring without behavior changes
- `docs(scope): ...` — Documentation updates
- `test(scope): ...` — Adding or updating tests
- `chore(scope): ...` — Build, tooling, or repository maintenance
- `perf(scope): ...` — Performance or memory optimization

## Mandatory Local Checks

Before opening or updating a pull request, run the full workspace verification suite locally (requires Rust `1.85` or newer):

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```

All checks must pass with **zero warnings** and **zero test failures**.

## Pull Request & Review Policy

1. Open pull requests against the **`development`** branch (never directly against `main`).
2. Complete the pull request template checklist and include screenshots or recordings for any visual or UI changes.
3. **Human-Gated Merges:** Passing automated CI checks is necessary, but **never sufficient** for merging. Every pull request requires personal review, manual testing where applicable, and explicit approval from the project maintainer.

## Licensing

PlokPlok is dual-licensed under either:

- **MIT License** ([LICENSE-MIT](LICENSE-MIT))
- **Apache License, Version 2.0** ([LICENSE-APACHE](LICENSE-APACHE))

at your option. Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in PlokPlok shall be dual-licensed as above, without any additional terms or conditions.
