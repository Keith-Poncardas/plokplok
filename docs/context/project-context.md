---
artifact: project-context
status: approved
version: 2
updated_at: '2026-12-27T14:36:13Z'
---

# Project Context

## 1. Vision & Purpose

**PlokPlok** is an open-source, lightweight, cross-platform desktop clock screensaver built in **pure Rust** for Windows (10, 11, and older versions where technically feasible), Linux, and macOS.

Inspired by **Fliqlo** (visual reference archived at `docs/design/references/fliqlo-reference.jpg`), PlokPlok aims to deliver the same clean, iconic, ultra-minimalist full-screen clock aesthetic while expanding beyond a single fixed design to offer multiple selectable clock variants and customizable skins through a compact, polished native management interface. The project is designed to be accessible to everyday non-technical users (via branded installers and a dedicated download website) and welcoming to open-source contributors (via idiomatic Rust architecture, comprehensive documentation, and a guarded PR workflow).

## 2. Problem Statement & Proposed Solution

### Problem
- Popular flip-clock screensavers like Fliqlo are closed-source and limited primarily to a single clock design with minimal customization.
- Many modern cross-platform desktop utilities rely on heavy WebView/Electron stacks that consume excessive memory and CPU—especially undesirable for a screensaver or older hardware.
- Open-source desktop tools often neglect end-to-end polish (e.g., generic installer icons, GitHub-only downloads that intimidate non-technical users, or sparse setup/contribution docs).

### Proposed Solution
- Build **PlokPlok** as a native, pure-Rust desktop screensaver and compact configuration GUI with minimal CPU and memory overhead.
- Offer a curated set of clock variants—starting with **Classic Dark** (Fliqlo-inspired split-flap cards with condensed high-contrast numerals, horizontal hinge line, and `AM`/`PM` indicator), **Light Edition**, and additional clock skins—paired with a live preview before applying.
- Establish a cohesive visual identity (custom official PlokPlok logo and platform-native icon sets visible from the pre-install installer executable through installed shortcuts, windows, and taskbar/dock entries).
- Ship complete project deliverables: the Rust application, cross-platform installers/packages, Git/GitHub Actions CI/CD with human-gated merges, comprehensive `README.md` with visual mockups/screenshots, and a dedicated installation website synchronized with GitHub Releases.

## 3. Target Users & Roles

1. **Everyday / Non-Technical Desktop Users**
   - Want an attractive, distraction-free clock screensaver on Windows, Linux, or macOS (including older computers/hardware).
   - Discover and download PlokPlok from the dedicated installation website without navigating GitHub, install via a branded installer, and pick/preview/apply a clock skin through a simple compact GUI.
2. **Power Users & Customization Enthusiasts**
   - Want multiple clock styles and visual customization options beyond a single flip-clock look while keeping system resource usage minimal.
3. **Open-Source Contributors**
   - Clone, build, test, and submit `feature/*` or `fix/*` pull requests against the integration branch (`development`), relying on clear Rust conventions, modular architecture, CI checks, and thorough contributor documentation.
4. **Project Maintainer (Repository Owner)**
   - Reviews and manually tests pull requests, holds exclusive final merge approval for protected branches (`development`, `main`), and manages SemVer releases and distribution artifacts.

## 4. Core Features & Business Rules

### 4.1 Clock Screensaver & Variants
- **Visual Baseline (Reference: `docs/design/references/fliqlo-reference.jpg`):**
  - Classic split-flap aesthetic: high-contrast bold condensed numerals inside rounded-rectangle flip cards divided by a horizontal center hinge line, with compact `AM`/`PM` indicator in the top-left of the hour card.
  - Responsive orientation adaptation (side-by-side cards in landscape; stacked cards in portrait, as depicted in the reference image).
- **Clock Styles / Skins (6 Curated Built-In v1 Skins on a Shared `ClockSkin` Trait):**
  1. **Classic Dark:** Traditional black/charcoal split-flap clock closely resembling Fliqlo (`docs/design/references/fliqlo-reference.jpg`).
  2. **Light Edition:** Clean white/light-themed counterpart to the classic split-flap clock.
  3. **Midnight OLED Minimal:** Pure-black ultra-minimal typography optimized for OLED displays and low ambient light.
  4. **Warm Paper:** Soft editorial paper-tone split-flap / matte aesthetic for bright desk environments.
  5. **Retro Amber Digital:** Warm vintage amber segmented/digital glow inspired by classic desk clocks.
  6. **Swiss Analog:** Crisp minimalist railway-inspired analog clock face with clean sweep/step hands.
  - *Extensibility:* v1 ships built-in skins only; the `ClockSkin` trait architecture keeps future external/community TOML theme loading cleanly separable without overengineering v1.
- **Per-Clock Customization Controls (Persisted as TOML):**
  - Time format (`12h` with `AM`/`PM` indicator vs. `24h`)
  - Toggle seconds display & optional date display
  - Clock scale / size slider
  - Brightness dimming slider (for dark-room comfort)
  - Transition animation mode (`2.5D Split-Flap` / `Crossfade` / `Instant`)
  - Multi-monitor mode (`All Displays` default vs. `Primary Only`)
  - Optional **OLED burn-in pixel shift** (subtle periodic offset to protect OLED panels)
  - Persisted as human-readable `config.toml` inside the standard OS configuration directory (`%APPDATA%\PlokPlok`, `~/Library/Application Support/PlokPlok`, `$XDG_CONFIG_HOME/plokplok`).

### 4.2 End-to-End User Workflow & Screensaver Runtime Behavior
1. User downloads the OS-appropriate installer/package (from the dedicated website or GitHub Releases) displaying the official PlokPlok logo prior to and during installation.
2. User installs PlokPlok on their operating system (desktop shortcut, app window, and taskbar/dock icon all use official branding).
3. User opens the compact management GUI.
4. User browses and selects a preferred clock variant/skin and adjusts appearance settings.
5. User **previews** the selected clock live before saving (mandatory capability).
6. User saves and applies the selected design as the active screensaver.

**Screensaver Runtime Rules:**
- **Transitions:** Smooth 2.5D split-flap folding animation by default for flip-clock variants, with user-toggleable instant/fade mode for minimal CPU draw.
- **Multi-Monitor:** Configurable multi-monitor behavior — clock displayed across **All Displays** by default, with an optional **Primary Only** mode (blanking secondary displays).
- **Dismissal:** Any keypress, mouse click, or mouse movement exceeding a ~10px jitter threshold dismisses the screensaver cleanly (preventing accidental wakeups from optical mouse micro-jitter).
- **Idle Timeout:** Delegated to native OS screensaver settings on Windows and macOS, with an integrated/fallback idle trigger configuration path on Linux (X11/Wayland).

### 4.3 Compact Management Interface & Preview Experience
- Minimalist, small, compact window—not a sprawling dashboard.
- Focused strictly on browsing/selecting the 6 clock variants, adjusting the core customization controls, previewing, and applying the screensaver.
- **Dual Preview Capability:**
  - **Embedded Live Preview:** Real-time ticking mini-preview rendered directly inside the management window via the shared `tiny-skia` clock core as settings change.
  - **One-Click Fullscreen Preview:** Launches the actual screensaver in immediate fullscreen test mode (`ESC`, click, or mouse movement returns cleanly to the management window) before saving/applying.
- Polished and modern visual quality without sacrificing performance or introducing WebView dependencies.

### 4.4 Official Branding & End-to-End Icon Consistency
- **Visual Direction:** Minimalist split-flap clock tile mark — a dark rounded tile featuring a crisp center horizontal hinge seam and a clean geometric clock/flap motif; monochrome-first with a subtle silver/amber accent, engineered to remain sharp from `16×16` taskbar/favicon icons up to installer banners and website hero graphics.
- Platform-appropriate icon formats generated for Windows (`.ico`), macOS (`.icns`), and Linux (`.png` / `.svg`).
- Mandatory branding visibility across every surface:
  1. Installer executable/package itself (visible *before* installation completes—never a generic OS icon).
  2. Installed application binary.
  3. Desktop shortcut.
  4. Application window and taskbar / dock entry.
  5. Documentation (`README.md`, mockups) and dedicated installation website.

### 4.5 Git Workflow, Branch Protection, Licensing & SemVer Releases
- **License:** Dual-licensed under **`MIT OR Apache-2.0`** (Rust ecosystem standard; both `LICENSE-MIT` and `LICENSE-APACHE` shipped in the repository).
- **Branches:**
  - `main`: Stable, production-ready code only; direct pushes restricted; PR + CI + manual review/approval required.
  - `development`: Primary integration branch for ongoing work and testing before production release (aligned with `.agentic/config.yaml`).
  - `feature/<feat-name>` and `fix/<fix-name>`: Descriptive contributor branches.
- **Review Policy:** Passing CI checks is necessary but **never sufficient** for merge; the project maintainer must personally review, test, and approve every PR.
- **Versioning & Releases:** Semantic Versioning (`MAJOR.MINOR.PATCH`), Git tags (`v*`), clear release notes, downloadable OS binaries/installers, and clear separation between stable releases and development builds.
- **Installers & Signing Posture:**
  - **Windows:** Branded **NSIS `.exe` installer** (embeds `plokplok.ico` directly into the installer binary so official branding appears in File Explorer *before* installation begins, plus branded installer wizard visuals, `.scr` registration, and desktop shortcut icon).
  - **macOS:** Branded **`.dmg` / `.pkg`** carrying official volume/package icons and installing both the management `.app` and the pure-Rust `PlokPlok.saver` bundle.
  - **Linux:** Universal **`.AppImage`** and Debian/Ubuntu **`.deb`** packages bundling `hicolor` icons and `.desktop` entries.
  - **Code Signing:** v1 ships unsigned open-source releases accompanied by clear SmartScreen / Gatekeeper installation guidance, while structuring GitHub Actions release workflows with optional secret-gated signing/notarization hooks ready if certificates are provisioned later.

### 4.6 Mandatory Final Deliverables
Project completion explicitly requires all of the following:
1. Pure-Rust cross-platform desktop screensaver and management GUI.
2. Six curated clock variants/skins (Classic Dark, Light Edition, Midnight OLED Minimal, Warm Paper, Retro Amber Digital, Swiss Analog) with embedded + fullscreen preview and TOML-persisted configuration.
3. Official PlokPlok logo (minimalist split-flap tile mark) and OS icon/installer branding assets.
4. Git branching strategy (`main`, `development`, `feature/*`, `fix/*`), branch protection guidelines/config, dual `MIT OR Apache-2.0` licensing, and GitHub Actions CI/CD pipelines.
5. Comprehensive `README.md` covering all 16 specified sections (overview, features, screenshots/mockups, variant previews, stack/architecture, project structure, installation, usage/config, dev setup, building from source, testing, contributing, Git/PR workflow, releases/versioning, OS compatibility, license).
6. Visual mockups and screenshots covering the main UI, variant selector, Classic Dark, Light Edition, additional skins, preview experience, and official logo/branding.
7. Dedicated, responsive, zero-bloat installation website in `website/` (clean static HTML/CSS/vanilla JS) deployed to **GitHub Pages** and synchronized with the latest stable GitHub Release via the GitHub Releases API + release-tag workflow.
8. Ready-to-install OS distribution packages/installers (Windows NSIS `.exe`, macOS `.dmg`/`.pkg`, Linux `.AppImage` & `.deb`).

## 5. Technology Stack & Architectural Constraints

- **Primary Language (Desktop App):** **Pure Rust only**—no WebView-based technologies (e.g., no Electron, no Tauri/WebView2) and no web-based UI frameworks for the desktop application.
- **Shared Core & Dual-Surface Architecture:**
  - **Shared Clock Renderer Core:** CPU-first 2D vector/bitmap rendering using `tiny-skia` (no mandatory Vulkan/DX12/Metal GPU requirement, guaranteeing universal compatibility on older hardware and near-zero idle CPU/RAM usage between clock ticks).
  - **Screensaver Runtime:** Ultra-lightweight native screensaver surface backed by `winit` + `softbuffer` (and native OS integration hooks) sharing the exact same `tiny-skia` clock renderer.
  - **Management GUI:** Compact, polished desktop configuration window built with `iced` (using its software/tiny-skia backend where needed for consistency and older-hardware compatibility), embedding live previews rendered by the shared clock core.
- **Native OS Screensaver Integration Strategy:**
  - **Windows:** Native `.scr` screensaver executable supporting standard Windows flags (`/s` fullscreen, `/c` configuration, `/p <HWND>` Screen Saver Settings mini-preview), plus activation from the management GUI.
  - **macOS:** Native `.saver` bundle built in 100% pure Rust using `objc2` / `objc2-app-kit` FFI compiled as a `cdylib` implementing `ScreenSaverView`.
  - **Linux:** Standalone X11 & Wayland fullscreen screensaver executable paired with desktop-environment idle integration (`xscreensaver` / `swayidle` / `hypridle` / XDG autostart fallback).
- **Minimum Supported OS Baselines:**
  - **Windows:** Windows 10+ (best-effort compatibility with Windows 7 / 8.1 via CPU-first rendering and minimal Win32 API surface).
  - **macOS:** macOS 11 (Big Sur)+.
  - **Linux:** Ubuntu 20.04+ / glibc 2.31+ baseline across X11 and Wayland.
- **Data Storage:** Database-free (`workflow.database.enabled: false`); user preferences and selected clock configuration persisted locally as human-readable `config.toml` in the standard OS configuration directory (`directories` crate / XDG-compliant paths).
- **Engineering Principles ("Less Is More"):**
  - Idiomatic Rust following community standards (`cargo fmt`, `cargo clippy`).
  - Modular Cargo workspace with focused crates/modules and reusable shared clock rendering logic.
  - Lightweight dependency tree; avoid unnecessary libraries, background daemons, or overengineering.
  - Explicit error handling and clean resource management.
- **CI/CD Platform:** GitHub Actions (preferred) enforcing formatting, Clippy linting, compilation, unit/integration tests, and cross-platform builds (Windows, Linux, macOS).
- **Distribution Website:** Monorepo `website/` directory built with clean static HTML, CSS, and vanilla JavaScript (zero Node/framework bloat), hosted on **GitHub Pages**, and kept synchronized with GitHub Releases via client-side GitHub Releases API resolution plus automated release-tag deployment.
- **License:** Dual `MIT OR Apache-2.0`.

## 6. External Integrations & Interfaces

- **Operating System Screensaver & Windowing Interfaces:**
  - **Windows:** Native Win32 `.scr` CLI contract (`/s`, `/c`, `/p <HWND>`) + Windows Screen Saver registry/SPI activation.
  - **macOS:** Pure-Rust `objc2` FFI `ScreenSaverView` inside a `.saver` bundle.
  - **Linux:** X11/Wayland fullscreen windowing (`winit` + `softbuffer`) with idle-daemon / desktop environment hooks.
- **GitHub Ecosystem:**
  - GitHub repository for source code, issue tracking, pull requests, and branch protection.
  - GitHub Actions for automated CI/CD checks and cross-platform build/release pipelines.
  - GitHub Releases as the canonical release artifact host, synchronized with the dedicated installation website's download links and latest-version metadata.
- **No Cloud Backend / Auth / Telemetry:** PlokPlok is a local desktop screensaver; no user accounts, cloud sync, or external runtime APIs are requested.

## 7. Non-Functional Requirements

- **Performance & Memory Efficiency:** Top priority. Minimal RAM footprint and near-zero idle CPU usage, especially while the screensaver is actively running. Avoid unnecessary background processes and resource-heavy rendering loops.
- **Hardware & OS Compatibility:** Must run smoothly on older computers and hardware; prioritize backward compatibility with older versions of Windows, Linux, and macOS wherever technically feasible.
- **Visual Craft & Usability:** Compact, minimalist, modern management interface approachable for non-technical users; crisp rendering across screen resolutions, aspect ratios, and orientations.
- **Maintainability & Contributor Experience:** Clean, readable, well-documented, idiomatic Rust codebase ready for external contributors and production use (not a quick prototype).
- **Release & Contribution Integrity:** Protected branches with mandatory CI checks (`cargo fmt`, `cargo clippy`, tests, cross-platform builds) plus mandatory human review/approval before merge.

## 8. Open Questions & Ambiguities

None — all ambiguities resolved.
