<p align="center">
  <img src="docs/media/brand-banner.png" alt="PlokPlok — Minimalist Pure-Rust Desktop Clock Screensaver" width="100%" />
</p>

<p align="center">
  <a href="https://keith-poncardas.github.io/plokplok"><strong>Download Website</strong></a> &nbsp;·&nbsp;
  <a href="https://github.com/Keith-Poncardas/plokplok/releases"><strong>GitHub Releases</strong></a> &nbsp;·&nbsp;
  <a href="#installation"><strong>Installation</strong></a> &nbsp;·&nbsp;
  <a href="#clock-variant-previews"><strong>Clock Styles</strong></a> &nbsp;·&nbsp;
  <a href="CONTRIBUTING.md"><strong>Contributing</strong></a> &nbsp;·&nbsp;
  <a href="https://ko-fi.com/dev_keith_io"><strong>Buy Me a Coffee</strong></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-1.85%2B%20%7C%20Edition%202024-orange?logo=rust" alt="Rust 1.85+ Edition 2024" />
  <img src="https://img.shields.io/badge/Platforms-Windows%20%7C%20macOS%20%7C%20Linux-blue" alt="Windows, macOS, and Linux" />
  <img src="https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-green" alt="Dual-licensed MIT OR Apache-2.0" />
  <img src="https://img.shields.io/badge/Architecture-Pure%20Rust%20%7C%20Zero%20WebView-18181b" alt="Pure Rust, Zero WebView" />
  <a href="https://ko-fi.com/dev_keith_io"><img src="https://img.shields.io/badge/Ko--fi-Buy%20Me%20a%20Coffee-F59E0B?logo=ko-fi&logoColor=white" alt="Support PlokPlok on Ko-fi" /></a>
</p>

---

## Overview

**PlokPlok** is an open-source, lightweight, cross-platform desktop clock screensaver built in **100% pure Rust** for Windows, macOS, and Linux.

Inspired by the timeless minimalist split-flap aesthetic of Fliqlo, PlokPlok delivers razor-sharp, distraction-free full-screen timekeeping while expanding beyond a single fixed design with **six curated built-in clock styles**, a compact native settings window with **embedded and fullscreen live previews**, and **near-zero idle CPU and memory overhead**—with zero Electron, zero WebView, and zero mandatory GPU driver requirements so it runs smoothly even on older hardware.

- **Non-technical users:** Visit the dedicated [PlokPlok Download Website](https://keith-poncardas.github.io/plokplok) or [GitHub Releases](https://github.com/Keith-Poncardas/plokplok/releases) to grab a branded installer for your operating system.
- **Open-source contributors:** Read the [Tech Stack & Architecture](#tech-stack--architecture), [Development Setup](#development-setup), and [Contributing](#contributing) sections below to get started in minutes.

---

## Features

- **Six Curated Clock Styles:** Switch effortlessly between **Classic Dark**, **Light Edition**, **Midnight OLED Minimal**, **Warm Paper**, **Retro Amber Digital**, and **Swiss Analog**—all rendered from a shared pure-Rust clock core.
- **Smooth Mechanical & Calm Transitions:** Authentic `280ms` 2.5D split-flap folding motion with dynamic hinge shading, smooth `180ms` crossfade/phosphor/hand sweep, or `0ms` instant updates.
- **Near-Zero Idle CPU & RAM:** CPU-first 2D vector rendering sleeps completely between clock ticks and wakes strictly for active transition frames—ideal for laptops, older desktops, and all-day desk clocks.
- **Responsive Orientation & Multi-Monitor Support:** Automatically switches between side-by-side landscape tiles and stacked vertical tiles on rotated portrait monitors; display clocks on **All Displays** or **Primary Only** (cleanly blanking secondary screens).
- **OLED Screen Care & Dark-Room Comfort:** Uniform luminance brightness dimming (`20%–100%`) that preserves strict `#000000` OLED blacks, plus optional periodic **OLED Pixel Shift**.
- **Dual Live Preview Before Saving:** Inspect changes instantly in the embedded live preview inside the compact `700 × 470 px` management window, or click **Fullscreen Preview** (`P` / `Space` / `F11`) to test full-screen without modifying saved settings.
- **Native OS Integration:** Native Windows `.scr` screensaver (`/s`, `/c`, `/p <HWND>`) with zero-admin per-user activation, pure-Rust macOS `.saver` bundle (`ScreenSaverView`), and Linux X11/Wayland fullscreen runtime with `xscreensaver` / `swayidle` / `hypridle` / XDG autostart integration.
- **End-to-End Official Branding:** Custom Horological Minimalism split-flap icon embedded from pre-install installers (`.exe`, `.dmg`, `.pkg`, `.AppImage`, `.deb`) through installed shortcuts, windows, and taskbar/dock entries.

---

## Application Mockups & Screenshots

### Compact Management Window (Dark Mode — Default)

The `700 × 470 px` management window keeps every control scannable on a single screen with zero clutter: live clock preview, one-click **Fullscreen Preview**, 3×2 **Clock Style** grid, customization controls, and dirty-state **Reset** / **Save & Apply** actions.

<p align="center">
  <img src="docs/media/gui-main.png" alt="PlokPlok compact management window in Dark mode showing Classic Dark live preview, skin picker, and controls rail" width="820" />
</p>

### Skin Selector & Light Theme Parity

Switch between Dark and Light UI themes directly in the top header. Selecting any skin updates the embedded live preview immediately and highlights unsaved edits cleanly in the footer until you save or reset.

<p align="center">
  <img src="docs/media/gui-skin-selector.png" alt="PlokPlok management window in Light mode highlighting Warm Paper skin selection and unsaved changes indicator" width="820" />
</p>

### Fullscreen Preview & Automatic Orientation Adaptation

One-click **Fullscreen Preview** launches the real screensaver engine immediately (`Esc`, click, or >10px mouse movement returns cleanly to settings). Landscape displays render side-by-side split-flap cards, while portrait monitors automatically switch to stacked cards.

<p align="center">
  <img src="docs/media/fullscreen-preview.png" alt="PlokPlok fullscreen preview showing widescreen 2.5D split-flap motion alongside a portrait stacked monitor" width="900" />
</p>

---

## Clock Variant Previews

<p align="center">
  <img src="docs/media/skins-gallery.png" alt="Gallery of all six built-in PlokPlok clock styles" width="920" />
</p>

| Clock Style | Aesthetic | Preview |
|---|---|---|
| **Classic Dark** | Traditional matte charcoal split-flap tiles (`#141416`) on pure black with condensed numerals and top-left `AM`/`PM` badge. | <img src="docs/media/skin-classic-dark.png" alt="Classic Dark clock skin preview" width="380" /> |
| **Light Edition** | Crisp studio-white split-flap cards (`#FFFFFF`) on soft studio gray (`#F4F4F5`) for bright daytime workspaces. | <img src="docs/media/skin-light-edition.png" alt="Light Edition clock skin preview" width="380" /> |
| **Midnight OLED Minimal** | Borderless, ultra-clean geometric numerals over strict `#000000` canvas optimized for OLED panels and low ambient light. | <img src="docs/media/skin-midnight-oled.png" alt="Midnight OLED Minimal clock skin preview" width="380" /> |
| **Warm Paper** | Soft editorial paper tones (`#F6F1E7` / `#EFE8DA`) with warm sepia ink for comfortable daylight reading. | <img src="docs/media/skin-warm-paper.png" alt="Warm Paper clock skin preview" width="380" /> |
| **Retro Amber Digital** | Pure-vector chamfered 7-segment digits with warm vintage amber phosphor glow (`#FFB000`) and subtle ghost segments. | <img src="docs/media/skin-retro-amber.png" alt="Retro Amber Digital clock skin preview" width="380" /> |
| **Swiss Analog** | Precision railway-inspired matte dial (`#161619`) with baton indices, clean sweeping hands, and signature Swiss red second hand. | <img src="docs/media/skin-swiss-analog.png" alt="Swiss Analog clock skin preview" width="380" /> |

---

## Tech Stack & Architecture

PlokPlok follows a strict **"Less Is More"** pure-Rust dual-surface architecture with zero WebView dependencies and zero mandatory GPU requirements:

- **Core Domain (`plokplok-core`):** 100% safe pure Rust handling `AppConfig` validation/clamping, atomic `config.toml` persistence (`directories` + `toml`), clock state/formatting (`chrono`), OLED pixel-shift math, and `ClockSkin` contracts.
- **CPU-First 2D Renderer (`plokplok-render`):** 100% safe pure Rust powered by `tiny-skia` and `ttf-parser` with bundled SIL OFL 1.1 fonts (`Oswald-Bold.ttf`, `Inter-SemiBold.ttf`) for zero host font drift, reusable scratch buffers for zero-allocation animations, all 6 skins, brand asset generation, and media showcase generation.
- **Screensaver Runtime (`plokplok-screensaver`):** Ultra-lightweight native fullscreen host using `winit` + `softbuffer` with an idle-first `TickScheduler` (`ControlFlow::WaitUntil`), `10px` jitter-tolerant `DismissalController`, Windows `.scr` CLI/GDI `/p <HWND>` + per-user Registry helpers, and macOS/Linux OS integration helpers.
- **Compact Management GUI (`plokplok-gui`):** `#![forbid(unsafe_code)]` native desktop app built on `iced` (`tiny-skia` software backend, zero `wgpu`), embedding live `plokplok-render` previews, non-destructive child-process fullscreen preview launching, and two-stage atomic Save & Apply.
- **macOS Screen Saver Bundle (`plokplok-macos-saver`):** 100% pure-Rust `cdylib` implementing `ScreenSaverView` via `objc2` / `objc2-app-kit` FFI inside `PlokPlok.saver`.

```mermaid
flowchart LR
    Core["plokplok-core<br/>(AppConfig, config.toml,<br/>Clock State, Skin Traits)"]
    Render["plokplok-render<br/>(CPU-first tiny-skia,<br/>6 Skins, Fonts, Brand)"]
    Saver["plokplok-screensaver<br/>(winit + softbuffer,<br/>Win .scr / Linux X11 & Wayland)"]
    MacSaver["plokplok-macos-saver<br/>(Pure-Rust objc2<br/>ScreenSaverView .saver)"]
    Gui["plokplok-gui<br/>(Compact 700x470 iced UI,<br/>Embedded + Fullscreen Preview)"]

    Core --> Render
    Core --> Saver
    Core --> MacSaver
    Core --> Gui
    Render --> Saver
    Render --> MacSaver
    Render --> Gui
    Saver --> Gui
```

---

## Project Structure

```text
plokplok/
├── .github/
│   ├── ISSUE_TEMPLATE/             # Bug report & feature request forms
│   ├── PULL_REQUEST_TEMPLATE.md    # Contributor PR checklist
│   └── workflows/
│       ├── ci.yml                  # Format, Clippy, cross-platform tests & packaging smoke checks
│       └── release.yml             # SemVer v* release builds, installers & SHA256SUMS.txt
├── assets/
│   ├── brand/                      # Master SVGs & optically scaled PNGs (16px–1024px)
│   ├── fonts/                      # Bundled SIL OFL 1.1 fonts (Oswald-Bold, Inter-SemiBold, OFL.txt)
│   └── icons/                      # Platform icons (Windows .ico/NSIS BMPs, macOS .icns, Linux hicolor, web)
├── crates/
│   ├── plokplok-core/              # Config schema, atomic TOML persistence, clock math & CI contract tests
│   ├── plokplok-render/            # tiny-skia engine, 6 skins, brand & media showcase generators
│   ├── plokplok-screensaver/       # Fullscreen runtime, smart sleep loop, Win/macOS/Linux OS helpers
│   ├── plokplok-gui/               # Compact 700x470 iced management window & OS apply bridge
│   └── plokplok-macos-saver/       # Pure-Rust macOS ScreenSaverView (.saver) cdylib
├── docs/
│   ├── architecture/               # Architecture overview & branch-protection.md governance guide
│   ├── design/                     # Horological Minimalism design-system.md & tokens.json
│   └── media/                      # Official deterministic PNG mockups & skin previews
├── packaging/
│   ├── windows/                    # Branded NSIS MUI2 installer script (plokplok.nsi)
│   ├── macos/                      # productbuild distribution.xml, welcome & conclusion HTML
│   └── linux/                      # Canonical Freedesktop plokplok.desktop entry
├── scripts/
│   ├── windows/                    # PowerShell NSIS installer builder (build_installer.ps1)
│   ├── macos/                      # .saver, .app, .dmg & .pkg assembly scripts
│   └── linux/                      # .deb & .AppImage assembly scripts
├── CONTRIBUTING.md                 # Contributor workflow & engineering guidelines
├── LICENSE-APACHE                  # Apache License, Version 2.0
├── LICENSE-MIT                     # MIT License
└── Cargo.toml                      # Virtual Rust workspace (Edition 2024, MSRV 1.85)
```

---

## Installation

### Recommended: Dedicated Download Website

Download the right installer for your computer in one click at the **[PlokPlok Download Website](https://keith-poncardas.github.io/plokplok)** or directly from **[GitHub Releases](https://github.com/Keith-Poncardas/plokplok/releases)**.

### Windows (x64)
1. Download **`PlokPlok-<version>-windows-x64-setup.exe`**.
2. Run the setup wizard (installs per-user into `%LOCALAPPDATA%\Programs\PlokPlok` with **no administrator prompt required**).
3. Keep **"Set as Active Windows Screensaver"** checked (or open **PlokPlok Settings** afterward and click **Save & Apply**).

> **Windows SmartScreen note (unsigned open-source v1):** Because v1 community releases are unsigned, Windows Defender SmartScreen may display *"Windows protected your PC"*. Verify the file against `SHA256SUMS.txt`, then click **More info → Run anyway**.

### macOS (Apple Silicon & Intel Universal)
- **Disk Image (`.dmg`):** Download **`PlokPlok-<version>-macos-universal.dmg`**, drag **PlokPlok.app** into **Applications**, and double-click **PlokPlok.saver** (or open **PlokPlok** and click **Save & Apply** to install into `~/Library/Screen Savers`).
- **Installer Package (`.pkg`):** Download **`PlokPlok-<version>-macos-universal.pkg`** and follow the guided installer to place `PlokPlok.app` in `/Applications` and `PlokPlok.saver` in `/Library/Screen Savers`.
- Select **PlokPlok** in **System Settings → Screen Saver**.

> **macOS Gatekeeper note (unsigned open-source v1):** If macOS says the app is from an unidentified developer, verify `SHA256SUMS.txt`, then right-click **PlokPlok.app → Open** (or click **Open Anyway** in **System Settings → Privacy & Security**).

### Linux (x86_64 — X11 & Wayland)
- **Debian / Ubuntu (`.deb`):**
  ```bash
  sudo apt install ./plokplok_<version>_amd64.deb
  ```
- **Universal AppImage (`.AppImage`):**
  ```bash
  chmod +x PlokPlok-<version>-linux-x86_64.AppImage
  ./PlokPlok-<version>-linux-x86_64.AppImage
  ```
- Open **PlokPlok** from your app launcher and click **Save & Apply** to configure idle autostart, or print ready-to-use `swayidle` / `hypridle` / `xscreensaver` snippets with `plokplok-screensaver --linux-snippet`.

### Verifying Release Checksums

Every GitHub Release includes `SHA256SUMS.txt`:

```bash
# Linux / macOS
sha256sum -c SHA256SUMS.txt --ignore-missing

# Windows (PowerShell)
Get-FileHash .\PlokPlok-*-windows-x64-setup.exe -Algorithm SHA256
```

---

## Usage & Configuration

### Management Window & Keyboard Shortcuts
Launch **PlokPlok** (`plokplok`) to browse clock styles, tune appearance, preview live, and apply to your operating system.

| Shortcut | Action |
|---|---|
| `Ctrl + S` / `Cmd + S` | Save settings & apply as active screensaver |
| `P` / `Space` / `F11` | Launch one-click **Fullscreen Preview** |
| `Arrow Keys` | Navigate between the 6 clock styles |
| `Esc` | Exit **Fullscreen Preview** or dismiss inline status notice |

### Screensaver CLI Flags (`plokplok-screensaver` / `PlokPlok.scr`)

| Flag | Description |
|---|---|
| `--preview` | Launch fullscreen preview without modifying OS registration or `config.toml` |
| `--skin <slug>` | Override skin for preview (`classic-dark`, `light-edition`, `midnight-oled`, `warm-paper`, `retro-amber`, `swiss-analog`) |
| `--12h` / `--24h`, `--seconds` / `--no-seconds`, `--date` / `--no-date` | In-memory preview overrides |
| `--scale <50..125>`, `--brightness <20..100>` | Override size or luminance dimming for preview |
| `--transition <flip\|fade\|instant>`, `--monitors <all\|primary>` | Override animation or multi-monitor behavior |
| `/s` or `/S` | Windows native fullscreen screensaver mode |
| `/c` or `/c:<HWND>` | Windows Screen Saver Settings configuration hook |
| `/p <HWND>` | Windows Screen Saver Settings embedded mini-preview |
| `--linux-snippet` | Print `xscreensaver`, `swayidle`, and `hypridle` integration snippets |

### Configuration File (`config.toml`)

PlokPlok stores preferences as human-readable TOML inside your standard OS config directory (zero database):
- **Windows:** `%APPDATA%\PlokPlok\config.toml`
- **macOS:** `~/Library/Application Support/PlokPlok/config.toml`
- **Linux:** `$XDG_CONFIG_HOME/plokplok/config.toml` (defaults to `~/.config/plokplok/config.toml`)

```toml
skin_id = "classic_dark"        # classic_dark | light_edition | midnight_oled | warm_paper | retro_amber | swiss_analog
time_format = "12h"             # 12h | 24h
show_seconds = false
show_date = false
scale = 100                     # 50..=125 (%)
brightness = 100                # 20..=100 (%)
transition_mode = "flip"        # flip | fade | instant
monitor_mode = "all_displays"   # all_displays | primary_only
oled_pixel_shift = false
```

Unknown keys are ignored and out-of-range values clamp safely to valid bounds without crashing.

---

## Development Setup

### Requirements
- **Rust:** `1.85` or newer (Edition `2024`) with `rustfmt` and `clippy` components (`rustup component add rustfmt clippy`).
- **Git:** With standard LF/CRLF handling (`.gitattributes` enforces LF for shell scripts and YAML).

### OS-Specific Build Prerequisites
- **Windows:** Visual Studio Build Tools (MSVC toolchain). Optional: [NSIS 3.x](https://nsis.sourceforge.io/) (`choco install nsis`) to compile the branded Windows `.exe` installer locally.
- **macOS:** Xcode Command Line Tools (`xcode-select --install`). For universal release builds: `rustup target add aarch64-apple-darwin x86_64-apple-darwin`.
- **Linux (Debian/Ubuntu):** Install minimal X11/Wayland development headers:
  ```bash
  sudo apt-get update
  sudo apt-get install -y libx11-dev libxcursor-dev libxi-dev libxkbcommon-dev libxrandr-dev libwayland-dev pkg-config
  ```

---

## Building from Source

```bash
# Clone the repository
git clone https://github.com/Keith-Poncardas/plokplok.git
cd plokplok

# Build the entire workspace (release)
cargo build --workspace --release

# Launch the compact management GUI
cargo run -p plokplok-gui

# Launch an immediate fullscreen screensaver preview
cargo run -p plokplok-screensaver -- --preview
```

### Regenerating Deterministic Brand & Media Assets

All icons (`assets/`) and visual documentation previews (`docs/media/`) are generated deterministically in pure Rust with zero external image tools:

```bash
# Regenerate all 31 brand/OS icons under assets/
cargo run -p plokplok-render --example generate_brand_assets

# Regenerate all 11 showcase previews under docs/media/
cargo run -p plokplok-render --example generate_media_previews
```

### Building Platform Installers Locally

- **Windows (`.exe` NSIS installer):** `pwsh -File` [scripts/windows/build_installer.ps1](scripts/windows/build_installer.ps1)
- **macOS (`.saver`, `.app`, `.dmg`, `.pkg`):** Run [scripts/macos/build_saver_bundle.sh](scripts/macos/build_saver_bundle.sh), [scripts/macos/build_app_bundle.sh](scripts/macos/build_app_bundle.sh), [scripts/macos/build_dmg.sh](scripts/macos/build_dmg.sh), and [scripts/macos/build_pkg.sh](scripts/macos/build_pkg.sh)
- **Linux (`.deb` & `.AppImage`):** Run [scripts/linux/build_deb.sh](scripts/linux/build_deb.sh) and [scripts/linux/build_appimage.sh](scripts/linux/build_appimage.sh)

---

## Testing

Run the full local verification suite before opening or updating any pull request:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo check --workspace --all-targets
cargo test --workspace
cargo build --workspace
```

Automated coverage across workspace crates includes:
- **`plokplok-core`:** TOML round-trip/clamping/atomic writes, design token parity (`tokens_parity.rs`), clock math/OLED pixel shift, and CI/packaging contract validation (`packaging_and_ci.rs`).
- **`plokplok-render`:** Pixel-level rendering across all 6 skins (landscape, portrait, dimming, zero-flash frame-0 transition regressions, OLED `#000000` invariants), brand asset determinism (`brand_assets.rs`), and media preview + README link verification (`media_previews.rs`).
- **`plokplok-screensaver`:** Idle-first scheduler cadence, `10px` jitter dismissal filter, Windows `.scr` CLI/PE icon resource/HWND preview tests, and macOS/Linux XDG integration tests.
- **`plokplok-gui`:** Pure dirty-state/save-concurrency reducer tests, mock OS bridge matrix, Horological Minimalism Dark/Light token parity, and zero-jargon copy audits (`gui_contract.rs`).
- **`plokplok-macos-saver`:** `Info.plist` generation, thumbnail/bundle layout validation, and `SaverRenderDriver` cadence tests.

---

## Contributing

Contributions are warmly welcomed! Please read [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/design/design-system.md](docs/design/design-system.md) before starting work.

Key principles:
1. **Pure Rust Only (Desktop App):** Never add Electron, Tauri/WebView2, Chromium, or browser UI layers to the desktop binaries.
2. **CPU-First & Lean:** Keep idle CPU near zero, avoid unnecessary crate bloat, and preserve `#![forbid(unsafe_code)]` / strict documented FFI isolation.
3. **Zero Warnings:** Every PR must pass `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.

---

## Git & Pull Request Workflow

PlokPlok uses a guarded Gitflow workflow detailed in [docs/architecture/branch-protection.md](docs/architecture/branch-protection.md):

- **`main`:** Stable, production-ready releases only (direct pushes blocked).
- **`development`:** Primary integration branch for ongoing work and testing.
- **`feature/<short-name>` / `fix/<short-name>`:** Contributor branches created from and targeting `development`.
- **Conventional Commits:** Use `feat(scope):`, `fix(scope):`, `refactor(scope):`, `docs(scope):`, `test(scope):`, `chore(scope):`, or `perf(scope):`.
- **Human-Gated Merge Policy:** Passing all 7 GitHub Actions CI checks (`Lint & Format`, `Test & Build` across Windows/Ubuntu/macOS, and `Packaging Smoke Check` across Windows/Ubuntu/macOS) is **necessary but never sufficient**—every pull request requires personal review, manual verification where applicable, and explicit maintainer approval before merge.

---

## Releases & Versioning

PlokPlok adheres to **Semantic Versioning (`MAJOR.MINOR.PATCH`)**:

- **Stable Releases (`vX.Y.Z`):** Tagged from `main`, built automatically by `.github/workflows/release.yml`, published as the `Latest` GitHub Release with all 5 branded installers and `SHA256SUMS.txt`, and synced to the download website.
- **Pre-Releases (`vX.Y.Z-alpha.N`, `-beta.N`, `-rc.N`):** Published separately with `prerelease: true` without replacing the stable default download.
- **Development Builds:** Triggered via manual `workflow_dispatch` on `development` as ephemeral workflow artifacts only—never published to GitHub Releases.

---

## OS Compatibility

| Operating System | Minimum Baseline | Native Integration | Distribution Package(s) |
|---|---|---|---|
| **Windows** | Windows 10+ (best-effort Windows 7 / 8.1 via CPU-first renderer) | Native `.scr` (`/s`, `/c`, `/p <HWND>`) + per-user `HKCU` registration | `PlokPlok-<version>-windows-x64-setup.exe` (NSIS) |
| **macOS** | macOS 11 (Big Sur)+ — Apple Silicon & Intel Universal | Pure-Rust `PlokPlok.saver` (`ScreenSaverView` via `objc2`) | `PlokPlok-<version>-macos-universal.dmg` & `.pkg` |
| **Linux** | Ubuntu 20.04+ / 22.04+ (`glibc 2.31+`), X11 & Wayland | Standalone fullscreen runtime + `xscreensaver` / `swayidle` / `hypridle` / XDG autostart | `PlokPlok-<version>-linux-x86_64.AppImage` & `plokplok_<version>_amd64.deb` |

---

## Support PlokPlok

PlokPlok is 100% free, open-source, and built with care—no ads, no telemetry, and no bloat. If PlokPlok looks great on your desk or saves you from heavy screensaver apps and you'd like to buy me a coffee, your support means a lot!

<p align="center">
  <a href="https://ko-fi.com/dev_keith_io">
    <img src="docs/media/support-kofi.svg" alt="Enjoying PlokPlok? Buy Keith a coffee on Ko-fi (https://ko-fi.com/dev_keith_io)" width="760" />
  </a>
</p>

---

## License

PlokPlok is dual-licensed under either of the following, at your option:

- **MIT License** — see [LICENSE-MIT](LICENSE-MIT)
- **Apache License, Version 2.0** — see [LICENSE-APACHE](LICENSE-APACHE)

Bundled clock display and UI fonts (`Oswald-Bold.ttf` and `Inter-SemiBold.ttf`) are distributed under the **SIL Open Font License 1.1** — see [assets/fonts/OFL.txt](assets/fonts/OFL.txt).
