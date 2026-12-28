# Architectural Decision Records (ADRs)

> Git-tracked project memory for durable architectural decisions.
> Add entries via `atool memory add decisions --title "..." --body "..."`.

## ADR-001: Pure-Rust Dual-Surface Architecture (tiny-skia + winit/softbuffer + iced)

- **Date:** 2026-12-27

Use a shared CPU-first 2D clock renderer core (tiny-skia) powering both an ultra-lightweight winit+softbuffer screensaver surface and a polished compact iced management GUI. Avoids WebView/GPU-only dependencies, maximizes compatibility on older hardware (Win 10+ / best-effort Win 7-8.1, macOS 11+, Ubuntu 20.04+/glibc 2.31+), and keeps idle CPU/RAM near zero.

## ADR-002: Native Cross-Platform Screensaver Integration

- **Date:** 2026-12-27

Implement native Windows .scr (/s, /c, /p <HWND>), native macOS .saver bundle via pure-Rust objc2/objc2-app-kit FFI cdylib (ScreenSaverView), and Linux X11/Wayland standalone fullscreen screensaver with idle-daemon integration (xscreensaver/swayidle/hypridle/XDG fallback).

## ADR-003: Screensaver Runtime Behavior Defaults

- **Date:** 2026-12-27

Default to smooth 2.5D split-flap animation (toggleable to instant/fade), All Displays multi-monitor mode (with Primary Only option), ~10px mouse-jitter dismissal threshold, and OS-managed idle timeout (plus Linux fallback).

## ADR-004: v1 Skin Roster, TOML Config & Dual Preview

- **Date:** 2026-12-27

Ship 6 curated built-in ClockSkin implementations in v1 (Classic Dark, Light Edition, Midnight OLED Minimal, Warm Paper, Retro Amber Digital, Swiss Analog) without runtime theme-file parsing yet. Persist core user settings (12h/24h, seconds, date, scale, brightness, animation mode, multi-monitor, OLED pixel shift) in human-readable config.toml inside standard OS config dirs. Provide both an embedded live preview inside the iced GUI and a one-click Fullscreen Preview test launch.

## ADR-005: Distribution Packaging, Website & Dual Licensing

- **Date:** 2026-12-27

Package PlokPlok as branded Windows NSIS .exe (pre-install embedded .ico), macOS branded .dmg/.pkg (.app + .saver), and Linux .AppImage + .deb, shipping unsigned open-source v1 with optional CI signing hooks ready for secrets. Build the dedicated download website inside monorepo website/ using zero-bloat static HTML/CSS/vanilla JS deployed to GitHub Pages and synced with GitHub Releases. Dual-license under MIT OR Apache-2.0 and align .agentic/config.yaml to main + development.

## ADR-006: Horological Minimalism Design System & Compact GUI Layout

- **Date:** 2026-12-27

Standardize on Horological Minimalism tokens (docs/design/tokens.json) shared across tiny-skia, iced GUI, and website/. Keep the iced management window compact (700x470px default, 2-column single-screen layout with embedded live preview, 3x2 skin picker, controls rail, and dirty-state footer). Bundle subsetted SIL OFL condensed/geometric fonts for zero system-font drift, enforce 280ms split-flap animation with 0% idle render CPU between ticks, and ship multi-resolution PlokPlok split-flap tile icons across installers, shortcuts, windows, and website.
