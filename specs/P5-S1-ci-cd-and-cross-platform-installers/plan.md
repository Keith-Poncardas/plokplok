# Implementation Plan: P5-S1 — GitHub Actions CI/CD, Branch Protection & Branded OS Installers

## 1. Technical Approach

### Architectural Decisions & Module Boundaries
- **Zero New Rust Dependencies & Zero Runtime Changes:** `P5-S1` adds CI/CD workflows, native packaging definitions/scripts, branch protection documentation, `.gitattributes` line-ending rules, and a pure-Rust structural/contract verification test suite inside `crates/plokplok-core/tests/packaging_and_ci.rs` using only `std`. Desktop crates (`plokplok-core`, `plokplok-render`, `plokplok-screensaver`, `plokplok-gui`, `plokplok-macos-saver`) remain untouched in runtime behavior.
- **Canonical Asset & Path Parity:** Every installer script consumes the deterministic brand assets already generated and test-verified in `P1-S2` (`assets/icons/windows/{plokplok.ico,nsis-header.bmp,nsis-sidebar.bmp}`, `assets/icons/macos/{PlokPlok.icns,thumbnail.png,thumbnail@2x.png}`, `assets/icons/linux/hicolor/{16x16..512x512,scalable}/apps/plokplok.{png,svg}`) and installs executables to the exact paths already expected by `plokplok-screensaver::{windows_os,macos_os,linux_os}` and `plokplok-gui::launcher`:
  - **Windows:** `$LOCALAPPDATA\Programs\PlokPlok\{plokplok.exe,PlokPlok.scr}` (per-user `RequestExecutionLevel user`, zero UAC elevation, matching `resolve_installed_scr_candidates` #1 & #2).
  - **macOS:** `PlokPlok.app/Contents/MacOS/{plokplok,plokplok-screensaver}` + `PlokPlok.app/Contents/Resources/{PlokPlok.icns,PlokPlok.saver}` (matching `launcher.rs` sibling preview lookup and `macos_os.rs` `resolve_macos_saver_source_candidates` #1), plus standalone `PlokPlok.saver` in the `.dmg` and `/Library/Screen Savers/PlokPlok.saver` in the `.pkg`.
  - **Linux:** `/usr/bin/{plokplok,plokplok-screensaver}` + `/usr/share/applications/plokplok.desktop` + `/usr/share/icons/hicolor/...` in `.deb`, and equivalent `AppDir` + `AppRun` + `.DirIcon` in `.AppImage`.
- **CI/CD Security & Determinism:**
  - `.github/workflows/ci.yml` runs with `permissions: contents: read`, cancels superseded PR runs via `concurrency`, validates formatting/linting/shell syntax in `Lint & Format`, runs full native `check`/`test`/`clippy -D warnings`/`build --release` across `windows-latest`, `ubuntu-latest`, and `macos-latest` in `Test & Build`, and exercises real native packaging dry-runs in `Packaging Smoke Check` on every PR so packaging never rots between releases.
  - `.github/workflows/release.yml` validates strict SemVer tag format and exact `v<tag> == Cargo.toml [workspace.package].version` parity in `Prepare Release`, builds universal macOS binaries (`aarch64-apple-darwin` + `x86_64-apple-darwin` via `lipo` with `MACOSX_DEPLOYMENT_TARGET=11.0`), builds Linux packages on `ubuntu-22.04` (broad glibc compatibility with pinned immutable `appimagetool` release + SHA-256 verification), separates stable (`vX.Y.Z`, `latest: true`) vs. pre-release (`vX.Y.Z-*`, `prerelease: true`) vs. dev `workflow_dispatch` (artifact-only), and gates all Windows/macOS/GPG signing & notarization steps cleanly behind secret presence checks with `always()` temp-secret cleanup.
  - `permissions: contents: write` is scoped strictly to the final `Publish Release` job; all GitHub context expressions are passed via `env:` bindings to eliminate script-injection surfaces.
- **Canonical Release Filenames (Upstream Contract for `P5-S3`):**
  - `PlokPlok-<version>-windows-x64-setup.exe`
  - `PlokPlok-<version>-macos-universal.dmg`
  - `PlokPlok-<version>-macos-universal.pkg`
  - `PlokPlok-<version>-linux-x86_64.AppImage`
  - `plokplok_<version>_amd64.deb`
  - `SHA256SUMS.txt` (+ optional `SHA256SUMS.txt.asc`)
- **Cross-Platform Line-Ending Discipline:** `.gitattributes` enforces `eol=lf` on `*.sh`, `*.yml`, `*.yaml`, `*.desktop`, and `*.plist` and `eol=crlf` on `*.nsi` so Windows contributors cannot accidentally inject `\r` into POSIX packaging scripts.

### Design & Branding Alignment
- Aligns strictly with `docs/design/design-system.md` Section 2 (Official Brand Mark & Icon System) and Section 9 Anti-Pattern #4 (No Generic Pre-Install Icons) by embedding `plokplok.ico` into NSIS `MUI_ICON`/`MUI_UNICON`, `PlokPlok.icns` into macOS `.app` and `.dmg` `.VolumeIcon.icns`, and `hicolor` PNG/SVG + `.DirIcon` into Linux `.deb` and `.AppImage`.

## 2. Planned File Changes

### Create
- `.github/workflows/ci.yml` — Cross-platform CI pipeline (`Lint & Format`, `Test & Build`, `Packaging Smoke Check` across `windows-latest`, `ubuntu-latest`, `macos-latest`) on PRs/pushes to `development` and `main`.
- `.github/workflows/release.yml` — SemVer tag & dry-run release pipeline producing all 5 canonical OS installers, `SHA256SUMS.txt`, release notes, stable/pre-release/dev separation, and optional non-blocking signing/notarization hooks.
- `packaging/windows/plokplok.nsi` — Branded NSIS MUI2 per-user installer script embedding `plokplok.ico`, `nsis-header.bmp`, `nsis-sidebar.bmp`, installing `plokplok.exe` + `PlokPlok.scr` + dual licenses, creating Start Menu/Desktop shortcuts, optional screensaver registration, and safe uninstall.
- `scripts/windows/build_installer.ps1` — PowerShell helper staging `PlokPlok.scr`, resolving `makensis.exe`, compiling `packaging/windows/plokplok.nsi` with SemVer/VIProductVersion defines, and verifying the generated `.exe`.
- `scripts/macos/build_app_bundle.sh` — Deterministic POSIX shell script assembling `PlokPlok.app` with `plokplok`, `plokplok-screensaver`, `PlokPlok.icns`, `PlokPlok.saver`, and `plutil -lint`-checked `Info.plist`.
- `scripts/macos/build_dmg.sh` — POSIX shell script creating branded compressed UDZO `.dmg` with `PlokPlok.app`, `/Applications` symlink, `PlokPlok.saver`, `.VolumeIcon.icns` (`SetFile -a C`), and optional signing/notarization hooks.
- `scripts/macos/build_pkg.sh` — POSIX shell script assembling component packages (`PlokPlok.app` → `/Applications`, `PlokPlok.saver` → `/Library/Screen Savers`) and branded product `.pkg` via `pkgbuild` + `productbuild` with optional `productsign`/notarization hooks.
- `packaging/macos/distribution.xml` — `productbuild` distribution manifest referencing welcome/conclusion HTML, dual license, and non-relocatable `.app` + `.saver` components.
- `packaging/macos/welcome.html` — Plain-language branded macOS installer welcome screen.
- `packaging/macos/conclusion.html` — Plain-language macOS installer completion guidance (how to open PlokPlok and select it in System Settings).
- `packaging/linux/plokplok.desktop` — Canonical Freedesktop 1.5 application entry (`StartupWMClass=plokplok`, `Icon=plokplok`, `Categories=Utility;Clock;`).
- `scripts/linux/build_deb.sh` — POSIX shell script assembling Debian/Ubuntu `.deb` (`plokplok_<version>_amd64.deb`) with binaries, `.desktop`, full `hicolor` PNG/SVG icons, `copyright`, `DEBIAN/control`, and `postinst`/`postrm` cache hooks (plus `--stage-only`).
- `scripts/linux/build_appimage.sh` — POSIX shell script assembling `PlokPlok.AppDir` (`AppRun`, root `.desktop`, `plokplok.png`, `.DirIcon`, full `hicolor` icons, binaries) and invoking `appimagetool` (plus `--stage-only`).
- `docs/architecture/branch-protection.md` — Maintainer guide covering `main` & `development` GitHub Branch Protection / Rulesets, exact required CI check names, human-gated PR review policy, SemVer release runbook, and optional signing secrets reference.
- `crates/plokplok-core/tests/packaging_and_ci.rs` — Pure-Rust cross-platform integration tests validating workflow YAML hygiene/contracts, required check parity, asset references, LF line endings, and packaging scripts.

### Modify
- `.gitattributes` — Add explicit LF rules for `*.sh`, `*.yml`, `*.yaml`, `*.desktop`, `*.plist` and CRLF for `*.nsi`.
- `scripts/macos/build_saver_bundle.sh` — Extend with optional `--dylib <path>` and `--version <ver>` flags for universal `lipo` CI builds while keeping existing `--profile` / `--out` usage 100% backward-compatible.

## 3. Data & Migration Plan
- **None.** No database, configuration schema (`config.toml`), or persisted state changes are introduced in `P5-S1`.

## 4. Verification & Test Strategy

| Acceptance Criterion (`spec.md` §6) | Automated Verification |
|---|---|
| `.github/workflows/ci.yml` valid YAML, least-privilege permissions, fmt/clippy/test, cross-platform matrix (`windows-latest`, `ubuntu-latest`, `macos-latest`) on `development` & `main` | Pure-Rust structural & YAML hygiene tests in `crates/plokplok-core/tests/packaging_and_ci.rs` (plus local YAML parse check if Python/PowerShell YAML tool available) |
| `.github/workflows/release.yml` valid YAML, `v*` tag + dry-run dispatch, tag-vs-`Cargo.toml` parity, stable vs. pre-release vs. dev separation, 5 canonical filenames + `SHA256SUMS.txt`, optional non-blocking signing hooks | Pure-Rust contract tests in `crates/plokplok-core/tests/packaging_and_ci.rs` verifying triggers, parity guard, channel flags, asset names, scoped `contents: write`, and optional secret guards |
| `packaging/windows/plokplok.nsi` & `scripts/windows/build_installer.ps1` embed `plokplok.ico`, header/sidebar BMPs, install app + `.scr` + licenses, create shortcuts, per-user screensaver option, clean uninstall | Asset-path & NSIS directive tests in `packaging_and_ci.rs` + live `makensis` compilation check on Windows host (if `makensis` is installed) and in CI `Packaging Smoke Check (windows-latest)` |
| macOS `.saver`, `.app`, `.dmg`, `.pkg` scripts & templates preserve bundle IDs, `.VolumeIcon.icns`, bundled `plokplok-screensaver` + `PlokPlok.saver`, LF line endings, and signing hooks | Structural, LF-line-ending, asset-path, and `Info.plist`/XML checks in `packaging_and_ci.rs` + POSIX `sh -n` syntax check (when `sh` available) + CI `Packaging Smoke Check (macos-latest)` |
| Linux `.desktop`, `.deb`, and `.AppImage` scripts include all 6 hicolor PNGs + SVG, canonical `.desktop`, `AppRun`, `.DirIcon`, and `control`/`copyright` | Structural, LF-line-ending, hicolor-matrix, and `.desktop`-parity checks in `packaging_and_ci.rs` + `sh -n` syntax check + CI `Packaging Smoke Check (ubuntu-latest)` |
| `docs/architecture/branch-protection.md` matches every required CI status check name verbatim and documents human-gated review + SemVer release flow + signing secrets | Cross-file check-name parity test in `packaging_and_ci.rs` asserting every required status check in `ci.yml` appears in `docs/architecture/branch-protection.md` |
| Zero new crate dependencies and clean workspace verification (`cargo test`, `cargo fmt --check`, `cargo clippy -D warnings`, `cargo check`, `cargo build`) | `atool verify P5-S1 --json` |
