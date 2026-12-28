# Implementation Plan: P5-S2 — Official Visual Previews, Application Mockups & 16-Section README

## 1. Technical Approach

### Architectural Decisions & Module Boundaries
- **Zero New Dependencies & 100% Safe Pure Rust:** The showcase generator lives inside `crates/plokplok-render` (`src/showcase.rs` + `examples/generate_media_previews.rs`), reusing existing `ClockRenderer`, `render_skin_swatch`, `RenderSurface`, `brand::render_app_icon`, `shapes`, `color`, and bundled SIL OFL fonts (`FontRole::DisplayCondensed` / `FontRole::UiSans`) with zero external image libraries, zero headless browsers, and zero host system-font dependencies.
- **Real Engine Fidelity & Exact Design Token Parity:**
  - All 6 individual skin showcases (`docs/media/skin-*.png`, `1280×720`) are rendered directly through `ClockRenderer` using the canonical horological showcase timestamp (`2026-12-28 10:09:36`) so screenshots match the live screensaver pixel-for-pixel.
  - `docs/media/skins-gallery.png` (`1440×900`) composites all 6 live `ClockRenderer` outputs into a clean 3×2 Horological Minimalism showcase grid with crisp titles and hairline cards (also ready for direct reuse in `P5-S3`'s download website).
  - `docs/media/fullscreen-preview.png` (`1440×860`) renders a clean Horological Minimalism presentation backdrop featuring a primary widescreen monitor displaying an active mid-flip 2.5D split-flap `Classic Dark` transition (`10:08 → 10:09` at `120ms` via `ClockRenderer`) paired with a rotated portrait display rendering stacked vertical split-flap cards to illustrate responsive orientation adaptation.
  - `docs/media/gui-main.png` (`1400×940`, 2× Retina of the exact `700×470` v1 management window) and `docs/media/gui-skin-selector.png` (`1400×940`, Light mode spotlighting `Warm Paper` selection + unsaved footer state) render pixel-accurate 2× vector recreations of `crates/plokplok-gui/src/app.rs` & `theme.rs` using exact Dark and Light tokens from `docs/design/tokens.json`, embedding the live `ClockRenderer` preview frame, real `render_skin_swatch` 3×2 cards, and official `brand::render_app_icon` header mark.
  - `docs/media/brand-banner.png` (`1280×420`) renders the official Horological Minimalism brand hero banner combining `brand::render_app_icon`, crisp vector wordmark & tagline, and a subtle 6-skin color-dot bar on obsidian `#09090B`.
- **Comprehensive 16-Section `README.md`:**
  - Authored cleanly in root `README.md` with clear top-of-page onboarding for everyday non-technical users (hero banner, badges, download website CTA, feature summary, visual mockups, 6-skin preview table, plain-language install & SmartScreen/Gatekeeper notes, usage & shortcuts) followed by deep technical & contributor sections (dual-surface architecture + Mermaid diagram, exact project structure, `config.toml` schema/paths, dev setup, build commands, testing, contributing, Gitflow/human-gated PR workflow, SemVer releases/channels, OS compatibility matrix, dual `MIT OR Apache-2.0` + SIL OFL license attribution).
- **Automated Verification (`crates/plokplok-render/tests/media_previews.rs`):**
  - Verifies all 11 PNGs exist under `docs/media/`, carry valid PNG signatures and exact IHDR dimensions, contain non-uniform rendered content (and strict `#000000` background on `skin-midnight-oled.png`), match deterministic in-memory PNG output from `plokplok_render::showcase`, and verifies `README.md` contains all 16 required section headings plus zero broken relative image/file links.

### UI & Design System Alignment
- Strictly follows `docs/design/design-system.md` Sections 1–5, 7 and `docs/design/tokens.json` (Horological Minimalism Dark & Light palettes, 6 skin palettes, 4px spacing grid, `700×470` compact window geometry, and zero technical jargon in user-facing installation/usage copy).

## 2. Planned File Changes

### Create
- `crates/plokplok-render/src/showcase.rs` — Public `EXPECTED_MEDIA_ASSETS`, `ShowcaseSpec`, `generate_all_media_previews`, and individual deterministic pure-Rust PNG renderers for all 11 `docs/media/` showcases.
- `crates/plokplok-render/examples/generate_media_previews.rs` — CLI example entrypoint (`cargo run -p plokplok-render --example generate_media_previews`) writing all 11 PNGs into `docs/media/`.
- `docs/media/brand-banner.png` (`1280×420`) — Generated official brand banner.
- `docs/media/gui-main.png` (`1400×940`) — Generated Dark mode compact Management GUI mockup.
- `docs/media/gui-skin-selector.png` (`1400×940`) — Generated Light mode Management GUI & skin selector showcase.
- `docs/media/fullscreen-preview.png` (`1440×860`) — Generated fullscreen preview showcase (landscape mid-flip + portrait stacked monitor).
- `docs/media/skins-gallery.png` (`1440×900`) — Generated 3×2 composite gallery of all 6 clock skins.
- `docs/media/skin-classic-dark.png` (`1280×720`) — Generated Classic Dark skin preview.
- `docs/media/skin-light-edition.png` (`1280×720`) — Generated Light Edition skin preview.
- `docs/media/skin-midnight-oled.png` (`1280×720`) — Generated Midnight OLED Minimal skin preview.
- `docs/media/skin-warm-paper.png` (`1280×720`) — Generated Warm Paper skin preview.
- `docs/media/skin-retro-amber.png` (`1280×720`) — Generated Retro Amber Digital skin preview.
- `docs/media/skin-swiss-analog.png` (`1280×720`) — Generated Swiss Analog skin preview.
- `crates/plokplok-render/tests/media_previews.rs` — Automated verification of all 11 PNGs (existence, IHDR dimensions, determinism, OLED `#000000` background) and `README.md` (all 16 required headings + zero broken relative links).

### Modify
- `crates/plokplok-render/src/lib.rs` — Expose `pub mod showcase;`.
- `README.md` — Replace 2-line placeholder with the complete 16-section documentation linking cleanly to `docs/media/`, `CONTRIBUTING.md`, `docs/architecture/branch-protection.md`, `LICENSE-MIT`, `LICENSE-APACHE`, and `assets/fonts/OFL.txt`.

## 3. Data & Migration Plan
- **None.** No database or configuration schema changes.

## 4. Verification & Test Strategy

| Acceptance Criterion (`spec.md` §6) | Automated Verification |
|---|---|
| `cargo run -p plokplok-render --example generate_media_previews` runs cleanly in pure Rust and generates all 11 PNGs under `docs/media/` | Direct CLI execution + `media_previews.rs::all_eleven_media_previews_exist_with_valid_png_headers_and_dimensions` |
| Valid PNG headers, exact dimensions, non-blank pixels, pure `#000000` OLED canvas, deterministic byte parity | `media_previews.rs::generated_media_assets_match_deterministic_in_memory_renders` and `midnight_oled_preview_preserves_pure_black_background` |
| `gui-main.png` & `gui-skin-selector.png` accurately reflect v1 `700×470` GUI layout, Dark/Light tokens, and real embedded previews/swatches | Visual inspection via `read_file` (image viewer) + pixel/color palette assertions in `media_previews.rs` |
| `README.md` explicitly covers all 16 required sections with accurate commands/paths | `media_previews.rs::readme_contains_all_sixteen_required_sections` |
| Zero broken relative image or file links in `README.md` | `media_previews.rs::readme_relative_links_and_images_resolve_cleanly` |
| Zero new external crates and clean workspace verification (`test`, `fmt`, `clippy -D warnings`, `check`, `build`) | `git diff -- Cargo.toml Cargo.lock` + `atool verify P5-S2 --json` |
