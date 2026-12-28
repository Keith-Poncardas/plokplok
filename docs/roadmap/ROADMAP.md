<!-- Generated from docs/roadmap/roadmap.yaml by 'atool roadmap render'. Do not hand-edit statuses. -->

# Development Roadmap

- **Roadmap Status:** `approved` (v2)
- **Progress:** 14/14 specifications implemented (100%)

| Status | Count |
|---|---:|
| IMPLEMENTED | 14 |
| IN PROGRESS | 0 |
| PLANNED | 0 |
| BLOCKED | 0 |
| SUPERSEDED | 0 |

## Overview

```text
PHASE-1 — Workspace Foundation, Brand Assets & Configuration Core  [STATUS: IMPLEMENTED]
    [IMPLEMENTED] P1-S1 — Cargo Workspace, Dual Licensing & Repository Governance
    [IMPLEMENTED] P1-S2 — Official PlokPlok Logo & Multi-OS Icon Asset Pipeline
    [IMPLEMENTED] P1-S3 — Core Configuration (config.toml), Clock State & ClockSkin Contract

PHASE-2 — CPU-First 2D Clock Rendering Engine & Six Curated Skins  [STATUS: IMPLEMENTED]
    [IMPLEMENTED] P2-S1 — tiny-skia Core Renderer, Bundled Fonts & Split-Flap Skins
    [IMPLEMENTED] P2-S2 — Additional Clock Skins (Midnight OLED, Retro Amber Digital & Swiss Analog)

PHASE-3 — Cross-Platform Screensaver Runtime & Native OS Integration  [STATUS: IMPLEMENTED]
    [IMPLEMENTED] P3-S1 — Cross-Platform winit + softbuffer Screensaver Engine & Smart Sleep Loop
    [IMPLEMENTED] P3-S2 — Native Windows .scr Screensaver Contract & OS Registration
    [IMPLEMENTED] P3-S3 — Native macOS .saver Bundle (objc2 FFI) & Linux X11/Wayland Integration

PHASE-4 — Compact Native Management GUI (iced)  [STATUS: IMPLEMENTED]
    [IMPLEMENTED] P4-S1 — Compact iced Management Window, Embedded Live Preview & Skin Picker
    [IMPLEMENTED] P4-S2 — Dirty-State Persistence, OS Screensaver Apply Flow & Status Feedback

PHASE-5 — CI/CD, Branded Installers, Visual Documentation & Download Website  [STATUS: IMPLEMENTED]
    [IMPLEMENTED] P5-S1 — GitHub Actions CI/CD, Branch Protection & Branded OS Installers
    [IMPLEMENTED] P5-S2 — Official Visual Previews, Application Mockups & 16-Section README
    [IMPLEMENTED] P5-S3 — Dedicated Static Download Website & GitHub Pages Release Sync

FIXES — Bug Fixes & Maintenance  [STATUS: IMPLEMENTED]
    [IMPLEMENTED] FIX-001 — Smooth Realistic Clock Animations and Eliminate Flicker/Trails

```

## Phase Details

### PHASE-1 — Workspace Foundation, Brand Assets & Configuration Core (`IMPLEMENTED`)
**Milestone:** Pure-Rust Cargo workspace, dual licensing, official PlokPlok logo/icons, and TOML configuration core are verified

#### `[IMPLEMENTED]` P1-S1: Cargo Workspace, Dual Licensing & Repository Governance
- **Objective:** Establish the modular pure-Rust Cargo workspace, strict formatting/linting baselines, dual MIT/Apache-2.0 licenses, and contributor governance templates.
- **Depends on:** None
- **Completed at:** `2026-12-27T15:08:11Z`
- **Acceptance Criteria:**
  - [x] Cargo workspace compiles cleanly via cargo check --workspace
  - [x] cargo fmt --all -- --check and cargo clippy --workspace --all-targets -- -D warnings pass with zero warnings
  - [x] Both LICENSE-MIT and LICENSE-APACHE exist and match workspace Cargo.toml license metadata

#### `[IMPLEMENTED]` P1-S2: Official PlokPlok Logo & Multi-OS Icon Asset Pipeline
- **Objective:** Design and generate the official Horological Minimalism split-flap PlokPlok logo and complete multi-resolution icon sets for Windows, macOS, Linux, installers, and website.
- **Depends on:** P1-S1
- **Completed at:** `2026-12-27T15:25:53Z`
- **Acceptance Criteria:**
  - [x] All required Windows (.ico + NSIS BMPs), macOS (.icns + thumbnails), Linux (hicolor PNGs + SVG), and web icon files exist with verified dimensions
  - [x] Icon legibility follows Design System Section 2 optical scaling rules down to 16x16px
  - [x] Automated verification test confirms all expected brand assets load cleanly without corruption

#### `[IMPLEMENTED]` P1-S3: Core Configuration (config.toml), Clock State & ClockSkin Contract
- **Objective:** Implement database-free TOML configuration persistence, clock time/formatting logic, OLED burn-in pixel-shift math, and the shared ClockSkin contract in plokplok-core.
- **Depends on:** P1-S1
- **Completed at:** `2026-12-27T15:43:26Z`
- **Acceptance Criteria:**
  - [x] Round-trip TOML serialization/deserialization and atomic file writes pass unit tests across default and edge-case values
  - [x] Invalid or out-of-range config values clamp safely to documented bounds without panicking
  - [x] 12h/24h formatting, AM/PM transitions, and OLED pixel-shift bounds are covered by deterministic unit tests

### PHASE-2 — CPU-First 2D Clock Rendering Engine & Six Curated Skins (`IMPLEMENTED`)
**Milestone:** All 6 built-in clock skins render crisply in pure Rust via tiny-skia across landscape and portrait displays with 2.5D split-flap animation

#### `[IMPLEMENTED]` P2-S1: tiny-skia Core Renderer, Bundled Fonts & Split-Flap Skins
- **Objective:** Build the CPU-first tiny-skia clock renderer with bundled open-licensed fonts, responsive landscape/portrait layouts, brightness dimming, 2.5D split-flap animation, and Classic Dark, Light Edition, and Warm Paper skins.
- **Depends on:** P1-S3
- **Completed at:** `2026-12-27T16:07:28Z`
- **Acceptance Criteria:**
  - [x] Classic Dark, Light Edition, and Warm Paper render cleanly at landscape (1920x1080), portrait (1080x1920), and preview (400x225) resolutions without clipping
  - [x] 2.5D split-flap interpolation produces distinct mid-flip frames across 0..280ms and settles cleanly to idle static frames
  - [x] Brightness dimming scales luminance uniformly toward

#### `[IMPLEMENTED]` P2-S2: Additional Clock Skins (Midnight OLED, Retro Amber Digital & Swiss Analog)
- **Objective:** Implement the remaining three curated built-in ClockSkin variants and unified skin registry/swatch rendering in plokplok-render.
- **Depends on:** P2-S1
- **Completed at:** `2026-12-28T04:04:32Z`
- **Acceptance Criteria:**
  - [x] SkinRegistry exposes all 6 documented skins with stable IDs matching docs/design/tokens.json
  - [x] All 3 new skins render cleanly in landscape, portrait, with/without seconds and date, and at thumbnail swatch sizes
  - [x] Midnight OLED Minimal leaves background pixels strictly pure black (#000000) in automated pixel tests

### PHASE-3 — Cross-Platform Screensaver Runtime & Native OS Integration (`IMPLEMENTED`)
**Milestone:** Ultra-lightweight screensaver runtime achieves near-zero idle CPU and integrates natively across Windows, macOS, and Linux

#### `[IMPLEMENTED]` P3-S1: Cross-Platform winit + softbuffer Screensaver Engine & Smart Sleep Loop
- **Objective:** Build the lightweight native screensaver windowing runtime supporting multi-monitor displays, idle-first CPU sleep scheduling, jitter-tolerant dismissal, and fullscreen preview mode.
- **Depends on:** P2-S2
- **Completed at:** `2026-12-28T04:30:11Z`
- **Acceptance Criteria:**
  - [x] Smart scheduler unit tests verify exact next-wake durations for static idle, second ticks, and active 280ms animation windows
  - [x] Mouse-jitter filter ignores movements below threshold and triggers clean dismissal once movement exceeds ~10px or on click/keypress
  - [x] Fullscreen preview mode launches and exits cleanly without panics or leaked windows

#### `[IMPLEMENTED]` P3-S2: Native Windows .scr Screensaver Contract & OS Registration
- **Objective:** Implement the native Windows .scr executable CLI contract (/s, /c, /p <HWND>), embedded pre-install/runtime .ico resources, and Windows Screen Saver activation helpers.
- **Depends on:** P1-S2, P3-S1
- **Completed at:** `2026-12-28T04:42:14Z`
- **Acceptance Criteria:**
  - [x] Argument parser unit tests verify all Windows screensaver flag formats (/s, /c, /c:1234, /p 5678, case-insensitive)
  - [x] Windows build compiles cleanly with embedded plokplok.ico resource and valid PE icon metadata
  - [x] /s launches fullscreen screensaver, /p <HWND> renders inside target window handle, and /c routes to configuration UI

#### `[IMPLEMENTED]` P3-S3: Native macOS .saver Bundle (objc2 FFI) & Linux X11/Wayland Integration
- **Objective:** Implement pure-Rust macOS ScreenSaverView FFI (.saver cdylib bundle) and Linux X11/Wayland fullscreen + idle-daemon integration helpers.
- **Depends on:** P1-S2, P3-S1
- **Completed at:** `2026-12-28T04:52:53Z`
- **Acceptance Criteria:**
  - [x] Platform integration crates and OS-gated modules compile cleanly on their target platforms and remain warning-free on cross-platform checks
  - [x] macOS .saver bundle layout validates Info.plist principal class, cdylib binary placement, and thumbnail assets
  - [x] Linux integration helpers generate valid XDG .desktop entries and idle-daemon commands covered by unit tests

### PHASE-4 — Compact Native Management GUI (iced) (`IMPLEMENTED`)
**Milestone:** Polished, compact 700x470 pure-Rust management window delivers effortless skin browsing, live embedded and fullscreen previews, and OS activation

#### `[IMPLEMENTED]` P4-S1: Compact iced Management Window, Embedded Live Preview & Skin Picker
- **Objective:** Build the minimalist 700x470 iced management interface adhering to Horological Minimalism tokens with live embedded clock preview, fullscreen preview launch, 3x2 skin picker, and controls rail.
- **Depends on:** P1-S2, P2-S2, P3-S1
- **Completed at:** `2026-12-28T05:08:33Z`
- **Acceptance Criteria:**
  - [x] Management GUI launches at 700x470px displaying official PlokPlok icon and live-ticking embedded preview without scrolling primary controls
  - [x] Changing any skin or setting immediately updates the embedded preview and passes state-update unit tests
  - [x] Fullscreen Preview button launches the actual screensaver in test mode and returns cleanly on dismissal

#### `[IMPLEMENTED]` P4-S2: Dirty-State Persistence, OS Screensaver Apply Flow & Status Feedback
- **Objective:** Wire the anchored management GUI footer to atomic TOML config persistence, dirty-state save/reset guards, and native OS screensaver activation feedback.
- **Depends on:** P3-S2, P3-S3, P4-S1
- **Completed at:** `2026-12-28T05:17:07Z`
- **Acceptance Criteria:**
  - [x] Unit tests confirm Save & Apply stays disabled when config matches persisted state, enables on edit, and Reset restores original values
  - [x] Saving updates config.toml atomically and reflects persisted settings on next launch
  - [x] Platform apply flow surfaces accurate active status and graceful plain-language errors on failure

### PHASE-5 — CI/CD, Branded Installers, Visual Documentation & Download Website (`IMPLEMENTED`)
**Milestone:** Automated cross-platform CI/CD, pre-install branded OS installers, complete 16-section README with visual previews, and synced GitHub Pages website are shipped

#### `[IMPLEMENTED]` P5-S1: GitHub Actions CI/CD, Branch Protection & Branded OS Installers
- **Objective:** Establish GitHub Actions CI checks, SemVer tag release automation, and branded cross-platform installers displaying official PlokPlok icons from pre-install through desktop shortcuts.
- **Depends on:** P4-S2
- **Completed at:** `2026-12-28T14:45:48Z`
- **Acceptance Criteria:**
  - [x] GitHub Actions YAML workflows validate cleanly with valid syntax and cross-platform matrix targets (windows-latest, ubuntu-latest, macos-latest)
  - [x] Windows NSIS script embeds plokplok.ico as installer icon, sets branded wizard graphics, installs app + .scr, and creates branded shortcut
  - [x] Release pipeline separates stable SemVer tags from development builds and includes optional signing hooks without blocking unsigned open-source releases

#### `[IMPLEMENTED]` P5-S2: Official Visual Previews, Application Mockups & 16-Section README
- **Objective:** Generate crisp, official application screenshots/mockups for all 6 clock skins and the management UI, and author the comprehensive 16-section README.md.
- **Depends on:** P4-S2
- **Completed at:** `2026-12-28T15:02:19Z`
- **Acceptance Criteria:**
  - [x] All required visual previews exist in docs/media/ and render without broken relative image links in README.md
  - [x] README.md explicitly covers every one of the 16 required sections clearly for both non-technical users and Rust contributors
  - [x] Visual documentation accurately reflects the implemented v1 GUI and all 6 clock skins

#### `[IMPLEMENTED]` P5-S3: Dedicated Static Download Website & GitHub Pages Release Sync
- **Objective:** Build the responsive, zero-bloat static download website in website/ deployed to GitHub Pages so non-technical users can preview skins and download PlokPlok without navigating GitHub.
- **Depends on:** P5-S1, P5-S2
- **Completed at:** `2026-12-28T15:18:44Z`
- **Acceptance Criteria:**
  - [x] Website renders cleanly across mobile (360px), tablet (768px), and desktop (1280px+) viewports in both Light and Dark themes with zero external JS framework dependencies
  - [x] Interactive skin showcase previews all 6 skins accurately and download links stay synchronized with GitHub Releases with graceful offline fallback
  - [x] All navigation, download, documentation, contributing, and GitHub links resolve cleanly and .github/workflows/pages.yml validates cleanly

### FIXES — Bug Fixes & Maintenance (`IMPLEMENTED`)
**Milestone:** Verified bug fixes and regression safeguards.

#### `[IMPLEMENTED]` `[FIX]` FIX-001: Smooth Realistic Clock Animations and Eliminate Flicker/Trails
- **Objective:** Eliminate Swiss Analog second-hand ghost trails, split-flap midpoint flicker and sub-pixel jitter, per-frame allocation stutters, and GUI preview cadence jitter across all six clock skins
- **Depends on:** None
- **Completed at:** `2026-12-28T14:33:49Z`
