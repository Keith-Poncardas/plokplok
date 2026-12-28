# Project Conventions

> Coding standards, naming rules, error handling patterns, and repository conventions.
> Add entries via `atool memory add conventions --title "..." --body "..."`.

## Rust Workspace Baseline (Edition 2024, MSRV 1.85, Strict Lints)

- **Date:** 2026-12-27

Virtual Cargo workspace under crates/ (resolver 3, edition 2024, MSRV 1.85, dual MIT OR Apache-2.0). All member crates inherit workspace.package metadata (including keywords/categories to avoid Cargo unused_workspace_package_fields warnings) and [lints] workspace = true (unsafe_code = warn, clippy::all, dbg_macro, todo, unimplemented, undocumented_unsafe_blocks). plokplok-macos-saver uses crate-type = ['cdylib', 'rlib'] with cfg(target_os = 'macos') gating so Windows/Linux workspace checks stay zero-warning. Cargo.lock is tracked in git for binary reproducibility.

## Deterministic Brand Asset Pipeline (plokplok-render::brand)

- **Date:** 2026-12-27

All 31 official PlokPlok brand & multi-OS icon assets under assets/ are deterministically generated in 100% safe pure Rust via 'cargo run -p plokplok-render --example generate_brand_assets' using tiny-skia (no external ImageMagick/Inkscape/Python tools). Windows ICO encodes <=64px as 32-bit BGRA DIB + AND mask and >=128px as PNG; NSIS BMPs strictly emit 24-bit uncompressed BI_RGB bottom-up rows. crates/plokplok-render/tests/brand_assets.rs enforces existence, container headers, dimensions, and byte-level determinism on every cargo test.

## Core Config, Clock State & ClockSkin Contract (plokplok-core)

- **Date:** 2026-12-27

plokplok-core stays 100% safe pure Rust with zero graphics/UI deps. AppConfig deserializes via toml::Table so unknown keys are ignored, out-of-range scale (50..=125) and brightness (20..=100) clamp safely, and invalid single fields fall back without losing sibling settings. save_config_to_path writes to a unique same-dir temp file (create_new + sync_all + atomic rename). crates/plokplok-core/tests/tokens_parity.rs enforces 1:1 parity of all 6 skins and motion timings against docs/design/tokens.json.

## CPU-First 2D Clock Renderer & Bundled SIL OFL Fonts (plokplok-render)

- **Date:** 2026-12-27

plokplok-render stays 100% safe pure Rust with zero GPU deps. RenderSurface wraps a reusable tiny_skia::Pixmap and exports packed 0x00RRGGBB u32 (softbuffer), straight RGBA8 (iced), BGRA8 (Win32/macOS), and PNG. Bundled SIL OFL 1.1 fonts (assets/fonts/Oswald-Bold.ttf, Inter-SemiBold.ttf + OFL.txt) are embedded via include_bytes! and vectorized directly into tiny_skia::Path via ttf-parser with OnceLock-cached optical metrics and strict tabular digit cell widths. Split-flap animations use local offscreen tile Pixmaps with BlendMode::SourceAtop shading and hinge-pinned scale_y transforms so settled frames match static renders bit-for-bit.

## Idle-First Screensaver Runtime (plokplok-screensaver)

- **Date:** 2026-12-28

plokplok-screensaver uses winit 0.30 + softbuffer 0.4 via Arc<Window> (100% safe Rust, zero GPU deps, zero unsafe). TickScheduler drives ControlFlow::WaitUntil so static screensaving sleeps completely between whole-minute or whole-second boundaries and animates at <=16ms cadence strictly inside active 280ms flip / 180ms fade windows. DismissalController tracks per-window cursor anchors (10px Euclidean jitter threshold, 250ms startup grace with immediate Escape bypass). Blank secondary monitors in PrimaryOnly mode fill #000000 once on expose/resize with zero RenderSurface allocation or tick redraws.

## Windows .scr Native Integration & PE Resources (plokplok-screensaver)

- **Date:** 2026-12-28
- **Tags:** windows, scr, ffi, pe-resources

Windows .scr flags (/s, /c, /c:<HWND>, /p <HWND>, /l <HWND>, plus .scr no-arg fallback to Configure) are parsed cross-platform in windows_args.rs + cli.rs while preserving non-.scr CLI defaults. Unavoidable Win32 FFI (windows-sys 0.59 with minimal features) lives strictly inside #[cfg(windows)] mod win32_impl in windows_preview.rs (WS_CHILD + ClockRenderer + RenderSurface::copy_bgra8 + GDI StretchDIBits + TickScheduler SetTimer) and windows_os.rs (per-user HKCU\\Control Panel\\Desktop + SystemParametersInfoW with RAII RegKeyGuard), with // SAFETY: comments on every unsafe block. Both plokplok-screensaver and plokplok-gui embed assets/icons/windows/plokplok.ico and PE VERSIONINFO via winresource build.rs scripts verified by pure-Rust PE .rsrc tests.

## macOS .saver (objc2 FFI) & Linux X11/Wayland Integration

- **Date:** 2026-12-28
- **Tags:** macos, linux, objc2, wayland, x11, xdg

plokplok-macos-saver stays free of winit/softbuffer bloat: cross-platform bundle.rs (Info.plist generator + PNG-verified bundle validator) and driver.rs (SaverRenderDriver with idle-first animationTimeInterval) compile and test everywhere, while macos_view.rs gates objc2/objc2-app-kit ScreenSaverView FFI strictly under #[cfg(target_os = 'macos')] with // SAFETY: comments. plokplok-screensaver exposes macos_os.rs (zero-root ~/Library/Screen Savers install + System Settings launch) and 100% safe linux_os.rs (display detection, injection-safe Freedesktop Exec quoting, atomic user-scoped XDG install/remove, xscreensaver/swayidle/hypridle snippets, --linux-snippet CLI, and Linux winit app_id/WM_CLASS 'plokplok').

## Compact CPU-First iced Management GUI (plokplok-gui)

- **Date:** 2026-12-28
- **Tags:** gui, iced, tiny-skia, theme

plokplok-gui enforces #![forbid(unsafe_code)] and uses iced 0.13 (MSRV 1.80 <= 1.85) with default-features = false and features [tiny-skia, image-without-codecs, fira-sans, smol] (zero wgpu). Pure domain logic lives in state.rs (AppState/Message/StateEffect/map_keyboard_shortcut), reusable 480x270 live preview + 160x90 swatch cache in preview.rs backed by TickScheduler + ClockRenderer, child-process non-destructive --preview launcher in launcher.rs (avoiding second winit EventLoop), and 15-token Dark/Light Horological Minimalism styles in theme.rs verified 1:1 against docs/design/tokens.json in tests/gui_contract.rs.

## GUI Persistence & OS Screensaver Apply Bridge (plokplok-gui::os_bridge)

- **Date:** 2026-12-28
- **Tags:** gui, persistence, os-bridge

plokplok-gui isolates atomic config.toml persistence (plokplok-core) and native Windows/macOS/Linux screensaver status/apply/settings calls (plokplok-screensaver) behind the 100% safe SystemBridge trait in os_bridge.rs. execute_save_and_apply runs strictly two-stage (Stage 1 atomic save before Stage 2 OS activation), preserving draft_config on save failure and never overwriting concurrent draft edits on success. Inline feedback banners render dismissibly above the 52px footer hairline using NoticeKind::{Success, Info, Warning, Error}, and all static/dynamic copy is enforced jargon-free in tests/gui_contract.rs.

## CI/CD, Canonical Release Artifacts & Branded Installer Packaging

- **Date:** 2026-12-28
- **Tags:** ci, release, packaging, windows, macos, linux

GitHub Actions CI (.github/workflows/ci.yml) runs Lint & Format, Test & Build (windows-latest/ubuntu-latest/macos-latest), and Packaging Smoke Check with contents: read and zero auto-merge. Release (.github/workflows/release.yml) triggers on v* tags (validating exact parity with Cargo.toml) plus artifact-only workflow_dispatch, separating stable (latest) from pre-releases, emitting SHA256SUMS.txt and canonical filenames (PlokPlok-<v>-windows-x64-setup.exe, PlokPlok-<v>-macos-universal.dmg/.pkg, PlokPlok-<v>-linux-x86_64.AppImage, plokplok_<v>_amd64.deb), and gating Windows/macOS/GPG signing cleanly behind optional secrets. .gitattributes enforces LF on *.sh/*.yml/*.desktop/*.plist and CRLF on *.nsi/*.ps1, enforced by crates/plokplok-core/tests/packaging_and_ci.rs.

## Deterministic Media Showcases & 16-Section README Audit (plokplok-render::showcase)

- **Date:** 2026-12-28
- **Tags:** docs, media, readme, tiny-skia

All 11 official documentation and website PNG showcases under docs/media/ (brand-banner, gui-main, gui-skin-selector, fullscreen-preview, skins-gallery, and 6 skin-*.png) are deterministically generated in 100% safe pure Rust via 'cargo run -p plokplok-render --example generate_media_previews' using ClockRenderer, render_skin_swatch, brand::render_app_icon, and bundled SIL OFL fonts (zero external tools). crates/plokplok-render/tests/media_previews.rs enforces PNG IHDR dimensions, OLED #000000 canvas invariants, byte-for-byte regeneration parity, all 16 required README.md sections, and zero broken relative image/file links.

## Static Download Website & GitHub Pages Release Sync (website/)

- **Date:** 2026-12-28
- **Tags:** website, pages, release-sync, tokens

Monorepo website/ ships zero-framework static HTML5, Horological Minimalism CSS mapped 1:1 to docs/design/tokens.json (Dark default + Light parity + all 6 clock skin palettes), and vanilla ES6 JS (OS auto-detection, visibility-aware live 6-skin clock preview, validated GitHub Releases API sync with 10m sessionStorage cache and offline/404 fallback, zero innerHTML). All icons, SIL OFL fonts, and P5-S2 screenshots are self-hosted byte-for-byte under website/assets/ (zero external CDNs). .github/workflows/pages.yml uses strict LF, least-privilege Pages permissions, skips pre-releases, and refreshes _site/release-meta.json from releases/latest. crates/plokplok-core/tests/website_contract.rs enforces all contracts on cargo test.
