---
artifact: spec
status: approved
version: 2
updated_at: '2026-12-28T14:37:42Z'
upstream_hashes:
  project_context: 705b3c337820bd253650c309d12f93022b0499e3d272978c94fe56841cea9f7c
  design: 34f4b2cfdb63e3fa9758247347aa5909a238792d65da98c13c007830defadd1b
---

# Specification: P5-S1 — GitHub Actions CI/CD, Branch Protection & Branded OS Installers

## 1. Traceability
- **Roadmap Phase:** `PHASE-5` (CI/CD, Branded Installers, Visual Documentation & Download Website)
- **Specification ID:** `P5-S1`
- **Depends On:** `P4-S2` (`IMPLEMENTED`)
- **Project Context References:** Section 4.4 (Official Branding & End-to-End Icon Consistency), Section 4.5 (Git Workflow, Branch Protection, Licensing & SemVer Releases), Section 4.6 (Mandatory Final Deliverables), Section 5 (Technology Stack & Architectural Constraints), Section 6 (External Integrations & Interfaces), Section 7 (Non-Functional Requirements)
- **Design System References:** `docs/design/design-system.md` Section 2 (Official Brand Mark & Icon System), Section 9 (Anti-Pattern #4: No Generic Pre-Install Icons); `ADR-005`

## 2. Objective & Scope

Establish production-grade GitHub Actions CI/CD pipelines, branch protection governance documentation, and branded cross-platform installers for Windows, macOS, and Linux so every pull request is automatically verified across all three operating systems (while remaining strictly human-gated before merge) and every SemVer tag produces ready-to-install, checksummed distribution packages carrying official PlokPlok branding from pre-install icons through installed shortcuts and OS screensaver registration.

### In Scope
- **Continuous Integration Workflow (`.github/workflows/ci.yml`):**
  - Triggers on `pull_request` targeting `development` and `main`, `push` to `development` and `main`, and manual `workflow_dispatch`.
  - Dedicated, clearly named jobs suitable as GitHub required status checks:
    1. `Formatting & Linting` (`ubuntu-latest`): `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` (plus packaging shell syntax `sh -n` and workflow/script hygiene checks).
    2. `Cross-Platform Test & Build` matrix (`windows-latest`, `ubuntu-latest`, `macos-latest`): installs minimal Linux system build headers on Ubuntu, runs `cargo check --workspace --all-targets`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo build --workspace --release`.
    3. `Packaging Smoke Check` (lightweight validation verifying NSIS script compiles cleanly on `windows-latest` with `makensis`, Linux `.deb` & `AppDir` staging succeed on `ubuntu-latest`, and macOS `.app` + `.saver` bundle assembly succeeds on `macos-latest`).
  - Uses explicit least-privilege `permissions: contents: read`, Rust toolchain pinned to MSRV/stable compatibility (`1.85` / `stable`), `concurrency` cancellation for superseded PR runs, and Cargo dependency caching.
- **SemVer Release & Distribution Workflow (`.github/workflows/release.yml`):**
  - Triggers on Git tags matching `v*` (e.g., `v0.1.0`, `v1.0.0`, `v1.0.0-rc.1`) and manual `workflow_dispatch` (with `dry_run` / artifact-only mode for testing release builds from `development` without publishing a GitHub Release).
  - Enforces SemVer tag validation (`^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$`) and verifies tag version parity with `[workspace.package].version` in root `Cargo.toml`.
  - Cleanly separates **stable releases** (`vX.Y.Z` → GitHub Release with `prerelease: false`, `make_latest: true`) from **pre-releases** (`vX.Y.Z-alpha.N` / `-beta.N` / `-rc.N` → GitHub Release with `prerelease: true`, `make_latest: false`) and **development builds** (`workflow_dispatch` → ephemeral workflow artifacts only, never published to GitHub Releases).
  - Builds and packages all 5 canonical OS installers + `SHA256SUMS.txt` manifest + structured release notes (highlighting changes, SHA-256 verification, and unsigned SmartScreen/Gatekeeper guidance).
  - Includes optional secret-gated code-signing and notarization hooks for Windows Authenticode, macOS Developer ID + `notarytool` + `stapler`, and optional GPG signing of `SHA256SUMS.txt` — gracefully skipping with clear log messages when secrets are not configured so unsigned open-source v1 releases succeed cleanly.
- **Windows Branded NSIS `.exe` Installer (`packaging/windows/plokplok.nsi`, `scripts/windows/build_installer.ps1`):**
  - Modern UI 2 (`MUI2`) per-user installer (`RequestExecutionLevel user`, default `$LOCALAPPDATA\Programs\PlokPlok`, customizable directory page — zero UAC elevation required, matching `plokplok-screensaver::windows_os` zero-admin registration).
  - Embeds `assets/icons/windows/plokplok.ico` directly into both the installer executable (`MUI_ICON`) and uninstaller (`MUI_UNICON`) so File Explorer displays the official PlokPlok icon **before** installation begins.
  - Embeds `assets/icons/windows/nsis-header.bmp` (`150×57`) and `assets/icons/windows/nsis-sidebar.bmp` (`164×314`) for branded wizard visuals, plus dual license display (`LICENSE-MIT` / `LICENSE-APACHE`) and clean VIProductVersion PE metadata.
  - Installs `plokplok.exe` (management GUI), `PlokPlok.scr` (copied from `plokplok-screensaver.exe`, both carrying embedded `plokplok.ico`), `LICENSE-MIT`, `LICENSE-APACHE`, and `uninstall.exe`.
  - Creates branded Start Menu shortcut and optional Desktop shortcut (enabled by default) pointing to `plokplok.exe` with `plokplok.ico` (`plokplok.exe,0`), registers Add/Remove Programs under `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\PlokPlok` with `DisplayIcon`, and provides an optional (default-checked) component/finish action to activate `PlokPlok.scr` via per-user `HKCU\Control Panel\Desktop\SCRNSAVE.EXE` + `SystemParametersInfoW` (preserving any existing non-zero timeout or defaulting to 600s) and launch PlokPlok.
  - Clean uninstaller removes installed binaries, Start Menu/Desktop shortcuts, Uninstall registry entry, and clears `SCRNSAVE.EXE` only if it currently points to PlokPlok (preserving user `%APPDATA%\PlokPlok\config.toml` by default).
- **macOS Branded `.dmg` & `.pkg` Packaging (`packaging/macos/`, `scripts/macos/build_app_bundle.sh`, `scripts/macos/build_dmg.sh`, `scripts/macos/build_pkg.sh`, extending `scripts/macos/build_saver_bundle.sh`):**
  - Extends `scripts/macos/build_saver_bundle.sh` to support optional `--dylib <path>` / `--arch universal|native` so CI can assemble a universal (`aarch64` + `x86_64` via `lipo`) `PlokPlok.saver` bundle while keeping single-arch local invocation unchanged.
  - `scripts/macos/build_app_bundle.sh`: assembles `PlokPlok.app` containing `Contents/MacOS/plokplok`, `Contents/MacOS/plokplok-screensaver` (required by `plokplok-gui::launcher` for Fullscreen Preview), `Contents/Resources/PlokPlok.icns`, `Contents/Resources/PlokPlok.saver` (required by `plokplok-screensaver::macos_os` for GUI Save & Apply), and a `plutil -lint`-verified `Contents/Info.plist` (`CFBundleIdentifier = io.github.keithponcardas.plokplok`, `CFBundleIconFile = PlokPlok.icns`, `LSMinimumSystemVersion = 11.0`, `NSHighResolutionCapable = true`).
  - `scripts/macos/build_dmg.sh`: produces branded `PlokPlok-<version>-macos-<arch>.dmg` containing `PlokPlok.app`, `/Applications` symlink, `PlokPlok.saver`, and `.VolumeIcon.icns` (`assets/icons/macos/PlokPlok.icns`) with the HFS+ custom-icon flag (`SetFile -a C`) so the mounted disk image displays the official PlokPlok icon.
  - `scripts/macos/build_pkg.sh`: produces branded `PlokPlok-<version>-macos-<arch>.pkg` via `pkgbuild` + `productbuild` using `packaging/macos/distribution.xml` (welcome/license/conclusion HTML) installing `PlokPlok.app` to `/Applications` and `PlokPlok.saver` to `/Library/Screen Savers`.
  - Both scripts support optional environment-driven codesigning/notarization hooks without failing when unsigned.
- **Linux Branded `.deb` & `.AppImage` Packaging (`packaging/linux/`, `scripts/linux/build_deb.sh`, `scripts/linux/build_appimage.sh`):**
  - Canonical `packaging/linux/plokplok.desktop` aligned 1:1 with `plokplok-screensaver::linux_os::generate_desktop_entry` (`Version=1.5`, `Name=PlokPlok`, `Icon=plokplok`, `Categories=Utility;Clock;`, `StartupWMClass=plokplok`).
  - `scripts/linux/build_deb.sh`: builds `plokplok_<version>_amd64.deb` via `dpkg-deb --root-owner-group --build` installing `/usr/bin/plokplok`, `/usr/bin/plokplok-screensaver`, `/usr/share/applications/plokplok.desktop`, full `hicolor` PNG (`16, 32, 48, 128, 256, 512`) + `scalable/apps/plokplok.svg` icons, `/usr/share/doc/plokplok/copyright`, `DEBIAN/control` (minimal runtime dependencies for CPU-first X11/Wayland), and safe `postinst`/`postrm` icon/desktop cache refresh hooks. Supports `--stage-only` for cross-platform or dry-run validation.
  - `scripts/linux/build_appimage.sh`: assembles a Freedesktop-compliant `AppDir` with `AppRun` (launches `usr/bin/plokplok` by default; dispatches `--preview`, `--screensaver`, `--linux-snippet`, or basename `plokplok-screensaver` to `usr/bin/plokplok-screensaver`), root `plokplok.desktop`, root `plokplok.png` (`256×256`) + `.DirIcon`, full `usr/share/icons/hicolor/` icon matrix, and `usr/bin/{plokplok,plokplok-screensaver}`, then packages `PlokPlok-<version>-linux-x86_64.AppImage` via `appimagetool` (supporting `--stage-only` for deterministic AppDir verification).
- **Line-Ending Hygiene (`.gitattributes`):**
  - Explicitly pin `*.sh text eol=lf`, `*.yml text eol=lf`, `*.yaml text eol=lf`, `*.desktop text eol=lf`, `*.plist text eol=lf`, and `*.nsi text eol=crlf` so shell scripts and installer definitions authored on Windows never break on Linux/macOS runners.
- **Branch Protection & Release Governance Guide (`docs/architecture/branch-protection.md`):**
  - Complete maintainer setup guide for GitHub Branch Protection Rules / Rulesets on `main` and `development`, exact required status check names matching `.github/workflows/ci.yml`, mandatory human-gated PR review policy, SemVer release runbook (`development` → PR → `main` → `v*` tag), and optional code-signing secrets inventory.
- **Automated Structural & Contract Verification (`crates/plokplok-core/tests/packaging_and_ci.rs`):**
  - Pure-Rust cross-platform integration tests (zero new crates) running under `cargo test --workspace` that validate workflow YAML structure, job/check name parity with `docs/architecture/branch-protection.md`, matrix targets, tag/pre-release separation, signing-hook non-blocking guards, NSIS/macOS/Linux script existence, LF line endings on `.sh` scripts, canonical asset path references, and icon/desktop-entry parity.

### Out of Scope
- Generating `docs/media/` screenshots/mockups or rewriting the 16-section `README.md` (deferred to `P5-S2`).
- Building the `website/` static download site or `.github/workflows/pages.yml` (deferred to `P5-S3`).
- Purchasing or provisioning live commercial code-signing certificates or Apple Developer credentials (v1 ships unsigned with optional secret-gated hooks ready for future provisioning).
- Adding Homebrew Cask, Winget, AUR, or Flatpak third-party store submissions (post-v1 distribution channels).
- Introducing any new Rust crate dependencies or modifying desktop runtime rendering/GUI behavior.

## 3. Functional Requirements

### 3.1 GitHub Actions CI Workflow (`.github/workflows/ci.yml`)
1. Triggers on:
   - `pull_request` to `development` and `main`
   - `push` to `development` and `main`
   - `workflow_dispatch`
2. Defines top-level `permissions: contents: read` and `concurrency` group `${{ github.workflow }}-${{ github.ref }}` with `cancel-in-progress: true` on non-main PR runs.
3. Defines three cleanly named jobs whose display names match `docs/architecture/branch-protection.md` verbatim:
   - **`Lint & Format`** (`ubuntu-latest`):
     - Checks out repo, installs Rust toolchain (`rustfmt`, `clippy`) with Cargo cache.
     - Runs `cargo fmt --all -- --check`.
     - Installs minimal Linux GUI/X11/Wayland build packages (`libx11-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libxcursor-dev`, `libxi-dev`, `libxrandr-dev`, `pkg-config`).
     - Runs `cargo clippy --workspace --all-targets -- -D warnings`.
     - Runs `sh -n` syntax validation across all `scripts/**/*.sh` files.
   - **`Test & Build (${{ matrix.os }})`** (strategy matrix with `fail-fast: false` over `windows-latest`, `ubuntu-latest`, `macos-latest`):
     - Installs minimal Linux build dependencies when `runner.os == 'Linux'`.
     - Runs `cargo check --workspace --all-targets`.
     - Runs `cargo test --workspace`.
     - Runs `cargo clippy --workspace --all-targets -- -D warnings` (ensuring OS-gated modules like Win32 `windows_preview.rs`/`windows_os.rs`, macOS `objc2` `macos_view.rs`, and Linux `linux_os.rs` are linted with `-D warnings` on their native OS).
     - Runs `cargo build --workspace --release`.
   - **`Packaging Smoke Check (${{ matrix.os }})`** (strategy matrix over `windows-latest`, `ubuntu-latest`, `macos-latest`, `needs: [lint]` or parallel with release build):
     - On `windows-latest`: verifies `makensis` compiles `packaging/windows/plokplok.nsi` against the freshly built release binaries into a valid `.exe` installer.
     - On `ubuntu-latest`: verifies `scripts/linux/build_deb.sh` builds a valid `.deb` (`dpkg-deb --info` & `--contents`) and `scripts/linux/build_appimage.sh --stage-only` builds a valid `AppDir`.
     - On `macos-latest`: verifies `scripts/macos/build_saver_bundle.sh` and `scripts/macos/build_app_bundle.sh` produce `plutil -lint`-valid `PlokPlok.saver` and `PlokPlok.app` bundles.
4. No auto-merge logic, auto-approve bots, or bypass steps may exist in `.github/workflows/ci.yml`.

### 3.2 GitHub Actions Release Workflow (`.github/workflows/release.yml`)
5. Triggers on:
   - `push.tags: ['v*']`
   - `workflow_dispatch` with inputs: `dry_run` (`boolean`, default `true`) so maintainers can test full cross-platform installer builds on `development` without creating a GitHub Release.
6. **`Prepare Release`** job (`ubuntu-latest`):
   - Validates tag format on tag pushes (`^v([0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?)$`).
   - Extracts `version` from `Cargo.toml` (`[workspace.package].version`) and, on `v*` tag pushes, fails immediately if `${TAG#v} != ${CARGO_VERSION}` to prevent mis-versioned installers.
   - Classifies release channel deterministically:
     - Tag with no `-` suffix (`vX.Y.Z`) → `is_prerelease=false`, `is_stable=true`, `publish_release=true`.
     - Tag with `-` suffix (`vX.Y.Z-rc.1`, `vX.Y.Z-beta.1`, `vX.Y.Z-alpha.1`) → `is_prerelease=true`, `is_stable=false`, `publish_release=true`.
     - `workflow_dispatch` → `publish_release=false` (development/staging artifacts only).
7. **OS Installer Build Jobs** (`needs: prepare`):
   - **`Package Windows`** (`windows-latest`):
     - Builds `plokplok` and `plokplok-screensaver` (`--release`).
     - Optionally signs `plokplok.exe` and `PlokPlok.scr` if `WINDOWS_CERT_PFX_BASE64` and `WINDOWS_CERT_PASSWORD` secrets are set.
     - Runs `scripts/windows/build_installer.ps1` to produce `PlokPlok-<version>-windows-x64-setup.exe`.
     - Optionally signs the NSIS `.exe` installer when signing secrets are present.
     - Uploads installer artifact.
   - **`Package macOS`** (`macos-latest`):
     - Adds both `aarch64-apple-darwin` and `x86_64-apple-darwin` Rust targets (`MACOSX_DEPLOYMENT_TARGET=11.0`) and builds `plokplok`, `plokplok-screensaver`, and `plokplok-macos-saver` (`--release`) for both architectures, combining them into universal binaries via `lipo -create`.
     - Runs `scripts/macos/build_saver_bundle.sh`, `scripts/macos/build_app_bundle.sh`, `scripts/macos/build_dmg.sh`, and `scripts/macos/build_pkg.sh` to produce `PlokPlok-<version>-macos-universal.dmg` and `PlokPlok-<version>-macos-universal.pkg`.
     - Runs optional secret-gated codesign (`APPLE_CERTIFICATE_P12_BASE64`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_INSTALLER_IDENTITY`) and notarization/stapling (`APPLE_ID`, `APPLE_APP_SPECIFIC_PASSWORD`, `APPLE_TEAM_ID`); logs clear unsigned notice and continues cleanly when secrets are absent.
     - Uploads `.dmg` and `.pkg` artifacts.
   - **`Package Linux`** (`ubuntu-22.04` for broader glibc compatibility across Ubuntu 22.04+ / Debian 12+ while respecting GitHub's active runner set):
     - Builds `plokplok` and `plokplok-screensaver` (`--release`).
     - Runs `scripts/linux/build_deb.sh` → `plokplok_<version>_amd64.deb`.
     - Downloads pinned `appimagetool` (verified against pinned SHA-256) and runs `scripts/linux/build_appimage.sh` → `PlokPlok-<version>-linux-x86_64.AppImage`.
     - Uploads `.deb` and `.AppImage` artifacts.
8. **`Publish Release`** job (`ubuntu-latest`, `needs: [prepare, package-windows, package-macos, package-linux]`, `permissions: contents: write`):
   - Downloads all 5 installer artifacts into `dist/`.
   - Generates `dist/SHA256SUMS.txt` (`sha256sum` sorted by filename, relative basenames only).
   - Optionally creates `dist/SHA256SUMS.txt.asc` if `GPG_PRIVATE_KEY` secret is set.
   - Always uploads the combined `dist/` bundle (including `SHA256SUMS.txt`) as a workflow artifact (so `workflow_dispatch` dev builds remain downloadable for testing without polluting Releases).
   - When `publish_release == 'true'` (`v*` tag push): creates/updates the GitHub Release via `gh release create` (or `softprops/action-gh-release`) with:
     - `prerelease: ${{ needs.prepare.outputs.is_prerelease == 'true' }}`
     - `latest: ${{ needs.prepare.outputs.is_stable == 'true' }}`
     - Structured release notes documenting OS downloads, SHA-256 verification commands, and plain-language SmartScreen / Gatekeeper notes for unsigned open-source releases.

### 3.3 Windows NSIS Installer (`packaging/windows/plokplok.nsi` & `scripts/windows/build_installer.ps1`)
9. Must embed `assets/icons/windows/plokplok.ico` via `!define MUI_ICON` and `!define MUI_UNICON` so the pre-install `.exe` file displays the official PlokPlok icon in File Explorer before the user ever opens it.
10. Must embed `assets/icons/windows/nsis-header.bmp` (`MUI_HEADERIMAGE`, `MUI_HEADERIMAGE_BITMAP`) and `assets/icons/windows/nsis-sidebar.bmp` (`MUI_WELCOMEFINISHPAGE_BITMAP`, `MUI_UNWELCOMEFINISHPAGE_BITMAP`).
11. Must set `Unicode True`, `RequestExecutionLevel user`, `InstallDir "$LOCALAPPDATA\Programs\PlokPlok"`, `InstallDirRegKey HKCU "Software\PlokPlok" "InstallDir"`, and valid `VIProductVersion` / `VIAddVersionKey` PE version metadata (`ProductName = PlokPlok`, `LegalCopyright = Dual-licensed under MIT OR Apache-2.0`).
12. Must copy `plokplok.exe`, `PlokPlok.scr` (staged from `plokplok-screensaver.exe`), `LICENSE-MIT`, and `LICENSE-APACHE` into `$INSTDIR`, and write `uninstall.exe`.
13. Must create:
    - Start Menu folder `$SMPROGRAMS\PlokPlok` with `PlokPlok.lnk` (icon: `$INSTDIR\plokplok.exe,0`) and `Uninstall PlokPlok.lnk` (icon: `$INSTDIR\uninstall.exe,0`).
    - Optional (checked by default) Desktop shortcut `$DESKTOP\PlokPlok.lnk` (icon: `$INSTDIR\plokplok.exe,0`).
    - Optional (checked by default) component activating `PlokPlok.scr` in `HKCU\Control Panel\Desktop\SCRNSAVE.EXE` + `ScreenSaveActive = 1` (preserving existing non-zero `ScreenSaveTimeOut` or defaulting to `600`) and calling `SystemParametersInfoW` (`SPI_SETSCREENSAVEACTIVE`) via NSIS `System::Call` so Windows picks it up immediately with zero UAC elevation.
    - Add/Remove Programs registration in `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\PlokPlok` (`DisplayName`, `DisplayVersion`, `Publisher`, `DisplayIcon = "$INSTDIR\plokplok.exe,0"`, `UninstallString`, `EstimatedSize`, `NoModify = 1`, `NoRepair = 1`).
14. Finish page includes optional `"Launch PlokPlok"` checkbox (`MUI_FINISHPAGE_RUN "$INSTDIR\plokplok.exe"`).
15. Uninstaller cleanly removes binaries, shortcuts, `HKCU\Software\PlokPlok`, Uninstall key, and resets `HKCU\Control Panel\Desktop\SCRNSAVE.EXE` only when it currently points to `$INSTDIR\PlokPlok.scr` (never clobbering another screensaver), while leaving `%APPDATA%\PlokPlok\config.toml` untouched unless removed by the user.
16. `scripts/windows/build_installer.ps1` accepts `-Version`, `-Profile` (`release`/`debug`), `-OutDir`, `-SkipBuild`, stages `PlokPlok.scr` from `plokplok-screensaver.exe`, resolves `makensis.exe` (PATH or standard Program Files install paths), compiles `packaging/windows/plokplok.nsi`, and verifies the output `.exe` exists and is non-empty.

### 3.4 macOS `.app`, `.dmg`, and `.pkg` Packaging (`packaging/macos/`, `scripts/macos/`)
17. `scripts/macos/build_saver_bundle.sh` retains backward compatibility (`--profile`, `--out`) and adds optional `--dylib <path>` and `--version <ver>` flags so universal `lipo` dylibs can be packaged into `PlokPlok.saver` cleanly.
18. `scripts/macos/build_app_bundle.sh` builds `PlokPlok.app` with:
    - `Contents/MacOS/plokplok` (chmod `+x`)
    - `Contents/MacOS/plokplok-screensaver` (chmod `+x`)
    - `Contents/Resources/PlokPlok.icns` (copied from `assets/icons/macos/PlokPlok.icns`)
    - `Contents/Resources/PlokPlok.saver` (copied recursively from staged `PlokPlok.saver`)
    - `Contents/Info.plist` with `CFBundleIdentifier = io.github.keithponcardas.plokplok`, `CFBundleExecutable = plokplok`, `CFBundleIconFile = PlokPlok.icns`, `CFBundleShortVersionString` & `CFBundleVersion`, `LSMinimumSystemVersion = 11.0`, `NSHighResolutionCapable = true`, validated with `plutil -lint` when available.
19. `scripts/macos/build_dmg.sh` creates a compressed UDZO disk image `PlokPlok-<version>-macos-<arch>.dmg` containing `PlokPlok.app`, an `Applications` symlink to `/Applications`, `PlokPlok.saver`, and `.VolumeIcon.icns` copied from `assets/icons/macos/PlokPlok.icns` with custom volume icon bit set (`SetFile -a C` when available), plus optional secret-gated `codesign` & `notarytool` hooks.
20. `scripts/macos/build_pkg.sh` creates `PlokPlok-<version>-macos-<arch>.pkg` via `pkgbuild` (two component packages: `PlokPlok.app` → `/Applications` and `PlokPlok.saver` → `/Library/Screen Savers`, disabling bundle relocation via `--component-plist`) + `productbuild` using `packaging/macos/distribution.xml` + branded welcome/license/conclusion resources, plus optional `productsign` & `notarytool` hooks.

### 3.5 Linux `.deb` & `.AppImage` Packaging (`packaging/linux/`, `scripts/linux/`)
21. `packaging/linux/plokplok.desktop` defines the canonical Freedesktop 1.5 entry (`Name=PlokPlok`, `GenericName=Clock Screensaver`, `Comment=Minimalist flip clock screensaver`, `Exec=plokplok`, `Icon=plokplok`, `Terminal=false`, `Categories=Utility;Clock;`, `StartupWMClass=plokplok`).
22. `scripts/linux/build_deb.sh` creates `plokplok_<version>_amd64.deb` (and supports `--stage-only`, `--version`, `--bin-dir`, `--out`, `--arch`) containing:
    - `usr/bin/plokplok` (`0755`) & `usr/bin/plokplok-screensaver` (`0755`)
    - `usr/share/applications/plokplok.desktop` (`0644`)
    - `usr/share/icons/hicolor/{16x16,32x32,48x48,128x128,256x256,512x512}/apps/plokplok.png` (`0644`)
    - `usr/share/icons/hicolor/scalable/apps/plokplok.svg` (`0644`)
    - `usr/share/doc/plokplok/copyright` (`0644`, referencing dual MIT OR Apache-2.0)
    - `DEBIAN/control` (`Package: plokplok`, `Version`, `Section: utils`, `Priority: optional`, `Architecture`, `Maintainer`, `Homepage`, `Depends: libc6 (>= 2.31), libx11-6, libxkbcommon0`, `Recommends: libwayland-client0`, `Description`)
    - `DEBIAN/postinst` & `DEBIAN/postrm` (`0755`) calling `gtk-update-icon-cache` and `update-desktop-database` guarded with `command -v`.
23. `scripts/linux/build_appimage.sh` assembles `PlokPlok.AppDir` (supporting `--stage-only`, `--version`, `--bin-dir`, `--out`, `--appimagetool`) containing:
    - `AppRun` (`0755`, POSIX sh): dispatches to `usr/bin/plokplok-screensaver` when `$ARGV0` ends in `plokplok-screensaver` or when invoked with `--screensaver`, `--preview`, `--linux-snippet`, `--skin`, `/s`, or `/S`; otherwise launches `usr/bin/plokplok`.
    - Root `plokplok.desktop` (with `Exec=plokplok` & `Icon=plokplok`), root `plokplok.png` (`256×256`), and `.DirIcon` copy/symlink so AppImage desktop integration tools display the official PlokPlok icon before and after installation.
    - Full `usr/share/icons/hicolor/` icon matrix and `usr/bin/{plokplok,plokplok-screensaver}`.
    - Runs `ARCH=x86_64 appimagetool` to produce `PlokPlok-<version>-linux-x86_64.AppImage` (`chmod +x`) when not in `--stage-only` mode.

### 3.6 Branch Protection & Release Governance (`docs/architecture/branch-protection.md`)
24. Documents exact GitHub Branch Protection / Ruleset settings for `main` and `development`:
    - `main`: PRs only (no direct pushes, including admins or explicitly documented break-glass policy), 1+ approving review from repository maintainer/CODEOWNERS, dismiss stale approvals on new commits, require conversation resolution, block force-pushes and branch deletion, and require all CI status checks from `.github/workflows/ci.yml` (`Lint & Format`, `Test & Build (windows-latest)`, `Test & Build (ubuntu-latest)`, `Test & Build (macos-latest)`, `Packaging Smoke Check (windows-latest)`, `Packaging Smoke Check (ubuntu-latest)`, `Packaging Smoke Check (macos-latest)`).
    - `development`: PRs from `feature/*` and `fix/*`, require same CI status checks, mandatory maintainer review & manual testing before merge, block force-pushes and deletion.
    - Explicit statement of the **Human-Gated Merge Policy** (CI passing is necessary, never sufficient).
    - Step-by-step SemVer release runbook (`development` → PR to `main` → version bump & tag `vX.Y.Z` → automated release build → verify `SHA256SUMS.txt` & release notes), pre-release tag conventions, and complete optional signing secrets table.

## 4. Data & Interface Contracts

### 4.1 Canonical Release Artifact Naming Contract (Consumed by `P5-S3` Website Sync)

| Platform | Package Format | Canonical Filename | Signing Hook Env Vars (Optional) |
|---|---|---|---|
| Windows (x64) | NSIS Installer | `PlokPlok-<version>-windows-x64-setup.exe` | `WINDOWS_CERT_PFX_BASE64`, `WINDOWS_CERT_PASSWORD` |
| macOS (Universal) | Branded Disk Image | `PlokPlok-<version>-macos-universal.dmg` | `APPLE_CERTIFICATE_P12_BASE64`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_APP_SPECIFIC_PASSWORD`, `APPLE_TEAM_ID` |
| macOS (Universal) | Installer Package | `PlokPlok-<version>-macos-universal.pkg` | Same as above + `APPLE_INSTALLER_IDENTITY` |
| Linux (x86_64) | AppImage | `PlokPlok-<version>-linux-x86_64.AppImage` | — |
| Linux (amd64) | Debian/Ubuntu `.deb` | `plokplok_<version>_amd64.deb` | — |
| All Platforms | Checksums Manifest | `SHA256SUMS.txt` (+ optional `SHA256SUMS.txt.asc`) | `GPG_PRIVATE_KEY`, `GPG_PASSPHRASE` |

*(Where `<version>` is the SemVer string without leading `v`, e.g., `0.1.0` or `1.0.0-rc.1`.)*

### 4.2 Required CI Status Check Names Contract (Shared by `.github/workflows/ci.yml` & `docs/architecture/branch-protection.md`)
- `Lint & Format`
- `Test & Build (windows-latest)`
- `Test & Build (ubuntu-latest)`
- `Test & Build (macos-latest)`
- `Packaging Smoke Check (windows-latest)`
- `Packaging Smoke Check (ubuntu-latest)`
- `Packaging Smoke Check (macos-latest)`

### 4.3 Repository File Layout Added/Updated by `P5-S1`
- `.github/workflows/ci.yml`
- `.github/workflows/release.yml`
- `.gitattributes` (explicit LF/CRLF rules for scripts, YAML, plist, desktop, and NSIS files)
- `packaging/windows/plokplok.nsi`
- `packaging/macos/distribution.xml` (+ `welcome.html`, `conclusion.html`)
- `packaging/linux/plokplok.desktop`
- `scripts/windows/build_installer.ps1`
- `scripts/macos/build_saver_bundle.sh` (extended with `--dylib` / `--version`)
- `scripts/macos/build_app_bundle.sh`
- `scripts/macos/build_dmg.sh`
- `scripts/macos/build_pkg.sh`
- `scripts/linux/build_deb.sh`
- `scripts/linux/build_appimage.sh`
- `docs/architecture/branch-protection.md`
- `crates/plokplok-core/tests/packaging_and_ci.rs`

## 5. Edge Cases, Error Handling & Security
- **Zero Untrusted Script Injection in GitHub Actions:** Never interpolate untrusted PR titles, branch names, or commit messages directly inside `run:` shell blocks; pass GitHub context values through `env:` variables with proper quoting.
- **Least-Privilege Workflow Tokens:** `.github/workflows/ci.yml` declares `permissions: contents: read`. `.github/workflows/release.yml` grants `contents: write` strictly to the final `publish` job (all build/package jobs remain `contents: read`).
- **Pinned Third-Party Tooling:** External build tools fetched during release packaging (e.g., `appimagetool`) are pinned to an exact release URL and verified against a hardcoded SHA-256 checksum before `chmod +x` execution.
- **Secret Hygiene:** Optional signing secrets (`WINDOWS_CERT_PFX_BASE64`, `APPLE_CERTIFICATE_P12_BASE64`, `GPG_PRIVATE_KEY`, passwords) are decoded only into temporary runner files, deleted in `always()` cleanup steps, and never echoed to workflow logs. When any required signing secret for an OS is absent, signing is cleanly skipped rather than failing the release.
- **Version-Tag Mismatch Protection:** `release.yml` aborts before building if a `v*` tag does not match `[workspace.package].version` in `Cargo.toml`, preventing inconsistent binary/installer version metadata.
- **Cross-Platform Line Endings:** `.gitattributes` forces LF on `*.sh`, `*.desktop`, `*.plist`, and `*.yml` so contributors working on Windows never accidentally introduce CRLF breaks in POSIX shell packaging scripts.
- **Safe Uninstallation on Windows:** The NSIS uninstaller only clears `HKCU\Control Panel\Desktop\SCRNSAVE.EXE` when it matches PlokPlok's installed `.scr` path, never disrupting another screensaver the user switched to later, and preserves user `config.toml`.
- **Zero Admin Elevation on Windows:** Installing under `$LOCALAPPDATA\Programs\PlokPlok` (`RequestExecutionLevel user`) avoids UAC prompts while staying 100% compatible with `plokplok-screensaver::windows_os::resolve_installed_scr_candidates`.

## 6. Acceptance Criteria
- [ ] `.github/workflows/ci.yml` validates cleanly with valid YAML syntax, least-privilege `permissions`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and cross-platform matrix targets (`windows-latest`, `ubuntu-latest`, `macos-latest`) on PRs to `development` and `main`.
- [ ] `.github/workflows/release.yml` validates cleanly, triggers on `v*` tags (plus dry-run `workflow_dispatch`), validates tag-vs-`Cargo.toml` version parity, separates stable releases (`prerelease: false`, `latest: true`) from pre-releases (`prerelease: true`) and dev artifact builds, produces all 5 canonical OS installers + `SHA256SUMS.txt`, and includes optional non-blocking secret-gated signing/notarization hooks.
- [ ] `packaging/windows/plokplok.nsi` embeds `assets/icons/windows/plokplok.ico` (`MUI_ICON` & `MUI_UNICON`), `nsis-header.bmp`, and `nsis-sidebar.bmp`, installs `plokplok.exe` + `PlokPlok.scr` + dual licenses, creates branded Start Menu & Desktop shortcuts, supports per-user screensaver activation, and provides clean uninstall; `scripts/windows/build_installer.ps1` stages and invokes `makensis` cleanly.
- [ ] macOS packaging (`scripts/macos/build_saver_bundle.sh`, `build_app_bundle.sh`, `build_dmg.sh`, `build_pkg.sh`, `packaging/macos/distribution.xml`) assembles `PlokPlok.app` (including bundled `plokplok-screensaver` and `PlokPlok.saver` + `PlokPlok.icns`), branded `.dmg` (with `.VolumeIcon.icns`), and branded `.pkg` with optional signing/notarization hooks.
- [ ] Linux packaging (`packaging/linux/plokplok.desktop`, `scripts/linux/build_deb.sh`, `scripts/linux/build_appimage.sh`) packages `plokplok` + `plokplok-screensaver`, all 6 `hicolor` PNG sizes + scalable SVG, canonical `.desktop` entry (`StartupWMClass=plokplok`, `Icon=plokplok`), `.DirIcon`/root icon for AppImage, and Debian `control`/copyright/icon-cache hooks.
- [ ] `docs/architecture/branch-protection.md` documents exact GitHub branch protection rules for `main` and `development`, exact required CI check names matching `.github/workflows/ci.yml`, the human-gated PR review policy, SemVer release workflow, and optional signing secrets reference.
- [ ] Pure-Rust integration test suite (`crates/plokplok-core/tests/packaging_and_ci.rs`) passes under `cargo test --workspace`, verifying workflow syntax/structure, check-name parity, asset path integrity, LF line endings on shell scripts, and packaging contracts with zero new dependencies and zero warnings (`cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check`, `cargo build`).

## 7. Open Questions & Ambiguities
None — all ambiguities resolved.
