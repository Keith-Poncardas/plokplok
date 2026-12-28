---
artifact: spec
status: approved
version: 2
updated_at: '2026-12-28T14:49:17Z'
upstream_hashes:
  project_context: 705b3c337820bd253650c309d12f93022b0499e3d272978c94fe56841cea9f7c
  design: 34f4b2cfdb63e3fa9758247347aa5909a238792d65da98c13c007830defadd1b
---

# Specification: P5-S2 — Official Visual Previews, Application Mockups & 16-Section README

## 1. Traceability
- **Roadmap Phase:** `PHASE-5` (CI/CD, Branded Installers, Visual Documentation & Download Website)
- **Specification ID:** `P5-S2`
- **Depends On:** `P4-S2` (`IMPLEMENTED`)
- **Project Context References:** Section 4.1 (Clock Screensaver & Variants), Section 4.3 (Compact Management Interface & Preview Experience), Section 4.4 (Official Branding & End-to-End Icon Consistency), Section 4.5 (Git Workflow, Branch Protection, Licensing & SemVer Releases), Section 4.6 (Mandatory Final Deliverables — Items 5 & 6)
- **Design System References:** `docs/design/design-system.md` Sections 1–5, 7; `docs/design/tokens.json`; `ADR-006`

## 2. Objective & Scope

Build a deterministic, 100% pure-Rust preview-export tool inside `plokplok-render` that generates crisp, high-resolution official PNG showcases under `docs/media/` directly from the real `ClockRenderer` engine, brand mark renderer, and Horological Minimalism design tokens, and author the complete, production-ready 16-section `README.md` serving both everyday non-technical users and Rust open-source contributors.

### In Scope
- **Deterministic Pure-Rust Media Showcase Generator (`crates/plokplok-render/src/showcase.rs` + `crates/plokplok-render/examples/generate_media_previews.rs`):**
  - 100% safe pure Rust (`tiny-skia` + `ClockRenderer` + `render_skin_swatch` + `brand` + bundled SIL OFL `Inter-SemiBold.ttf` / `Oswald-Bold.ttf` fonts — zero new crates, zero external headless browsers or ImageMagick tools).
  - Invokable via `cargo run -p plokplok-render --example generate_media_previews` (mirroring `generate_brand_assets.rs`).
  - Deterministically generates all **11 official high-resolution PNG showcase assets** under `docs/media/`:
    1. `docs/media/brand-banner.png` (`1280×420`) — Official PlokPlok Horological Minimalism hero banner displaying the split-flap tile mark, wordmark, concise tagline, and 6-skin mini accent strip.
    2. `docs/media/gui-main.png` (`1400×940`, 2× Retina of exact `700×470` v1 management window) — Compact Management GUI in default Dark theme showing the real `Classic Dark` embedded live preview, `Active` status badge, `Light` theme toggle, 3×2 real rendered skin swatch grid, right controls rail (`Time & Display`, `Appearance`, `Displays & Screen Care`), and anchored footer (`Reset`, `Open OS Settings`, `Save & Apply`).
    3. `docs/media/gui-skin-selector.png` (`1400×940`, 2× Retina of `700×470`) — Management GUI Light theme / skin-selector showcase highlighting an alternate skin (`Swiss Analog` or `Warm Paper`) with active amber selection ring, `Unsaved changes` amber footer dot + enabled `Reset` & `Save & Apply`, demonstrating both Light/Dark parity and live skin switching.
    4. `docs/media/fullscreen-preview.png` (`1440×860`) — Fullscreen preview experience showcase framing a primary widescreen display showing a mid-flip 2.5D split-flap `Classic Dark` transition alongside a rotated portrait display demonstrating responsive stacked orientation adaptation.
    5. `docs/media/skins-gallery.png` (`1440×900`) — 3×2 composite showcase grid displaying all 6 built-in clock skins rendered through `ClockRenderer` with crisp labels and subtle borders (also directly reusable by `P5-S3` download website).
    6. `docs/media/skin-classic-dark.png` (`1280×720`) — Full-resolution `Classic Dark` (`10:09 AM` split-flap, anchored on `fliqlo-reference.jpg`).
    7. `docs/media/skin-light-edition.png` (`1280×720`) — Full-resolution `Light Edition` (`10:09 AM` white split-flap).
    8. `docs/media/skin-midnight-oled.png` (`1280×720`) — Full-resolution `Midnight OLED Minimal` (`10:09` with subtle date on pure `#000000`).
    9. `docs/media/skin-warm-paper.png` (`1280×720`) — Full-resolution `Warm Paper` (`10:09 AM` with date on matte `#F6F1E7`).
    10. `docs/media/skin-retro-amber.png` (`1280×720`) — Full-resolution `Retro Amber Digital` (`10:09:36` vector 7-segment amber glow).
    11. `docs/media/skin-swiss-analog.png` (`1280×720`) — Full-resolution `Swiss Analog` (`10:09:36` matte dial with Swiss red second hand).
- **Comprehensive 16-Section `README.md`:**
  - Replaces the placeholder 2-line root `README.md` with a polished, welcoming, production-ready repository landing page explicitly containing all **16 mandatory sections**:
    1. Overview (hero banner, status/license/MSRV badges, download website & GitHub Releases CTAs)
    2. Features
    3. Application Mockups & Screenshots (official branding, management GUI, skin selector, fullscreen preview)
    4. Clock Variant Previews (all 6 skins gallery + individual skin showcase table/previews)
    5. Tech Stack & Architecture (pure-Rust dual-surface architecture + Mermaid crate/dataflow diagram)
    6. Project Structure (accurate workspace & packaging tree)
    7. Installation (dedicated website + Windows NSIS `.exe`, macOS `.dmg`/`.pkg`, Linux `.AppImage`/`.deb`, SHA-256 verification, unsigned SmartScreen/Gatekeeper plain-language guidance)
    8. Usage & Configuration (management GUI workflow, keyboard shortcuts, CLI flags including `/s`, `/c`, `/p`, `--preview`, `--linux-snippet`, `config.toml` paths & full reference)
    9. Development Setup (Rust 1.85+ / Edition 2024, OS prerequisites for Windows/macOS/Linux)
    10. Building from Source (workspace builds, running GUI/screensaver, regenerating brand & media assets, local installer scripts)
    11. Testing (verification commands and test suite overview)
    12. Contributing (links to `CONTRIBUTING.md`, engineering principles, local pre-PR checks)
    13. Git & Pull Request Workflow (guarded Gitflow, Conventional Commits, human-gated review policy, link to `docs/architecture/branch-protection.md`)
    14. Releases & Versioning (SemVer policy, stable vs. pre-release vs. dev build separation, canonical artifacts & `SHA256SUMS.txt`)
    15. OS Compatibility (minimum OS baselines, hardware friendliness, native screensaver integration matrix)
    16. License (dual `MIT OR Apache-2.0` + bundled SIL OFL 1.1 fonts attribution)
- **Automated Verification Suite (`crates/plokplok-render/tests/media_previews.rs`):**
  - Verifies all 11 PNG files exist under `docs/media/`, carry valid PNG headers and exact expected dimensions, contain non-uniform rendered pixel content (and pure `#000000` background on `skin-midnight-oled.png`), match deterministic regeneration from `plokplok_render::showcase`, and verifies every relative image/file link and all 16 required section headings in `README.md` resolve cleanly with zero broken links.

### Out of Scope
- Building the static download website in `website/` or `.github/workflows/pages.yml` (deferred to `P5-S3`, which will directly reuse `docs/media/` assets).
- Modifying clock rendering skins, screensaver runtime behavior, or `iced` GUI behavior.
- Adding any new external Cargo crate dependencies or non-Rust image tooling.
- Capturing non-deterministic OS window screenshots that vary by developer desktop wallpaper, DPI scaling, or system fonts.

## 3. Functional Requirements

### 3.1 Deterministic Pure-Rust Showcase Renderer (`plokplok-render::showcase`)
1. Expose a clean public API in `crates/plokplok-render/src/showcase.rs`:
   - `pub struct ShowcaseSpec { pub rel_path: &'static str, pub width: u32, pub height: u32 }`
   - `pub const EXPECTED_MEDIA_ASSETS: &[ShowcaseSpec]` enumerating all 11 canonical files under `docs/media/`.
   - `pub fn generate_all_media_previews(media_dir: &Path) -> Result<Vec<PathBuf>, RenderError>` writing all 11 PNG files deterministically.
   - Individual pure rendering functions (returning `Result<Vec<u8>, RenderError>` PNG bytes) so tests can verify exact determinism without duplicating generation logic.
2. **Real Engine Fidelity:**
   - Every clock face in `skin-*.png`, `skins-gallery.png`, `fullscreen-preview.png`, `gui-main.png`, and `gui-skin-selector.png` MUST be rendered directly through `ClockRenderer` / `render_skin_swatch` using the canonical horological showcase timestamp (`2026-12-28 10:09:36`, classic `10:09` horological composition; `fullscreen-preview.png` renders a genuine `140ms` / mid-flip split-flap transition from `10:08` → `10:09`).
   - `gui-main.png` and `gui-skin-selector.png` MUST accurately mirror the real implemented v1 `700 × 470 px` layout from `crates/plokplok-gui/src/app.rs` & `theme.rs` (44px top header with PlokPlok mark + status pill + theme toggle, 58%/42% 2-column workspace with 16:9 preview card + `Fullscreen Preview` button + 3×2 skin picker + 3-section controls rail, and 52px footer bar with `Reset`, optional `Unsaved changes` indicator, `Open OS Settings`, and `Save & Apply`) using exact Dark and Light hex tokens from `docs/design/tokens.json`.
   - `brand-banner.png` MUST render the official PlokPlok split-flap tile mark via `plokplok_render::brand::render_brand_icon` alongside crisp typography (`PlokPlok` + subtitle) on a dark obsidian Horological Minimalism canvas (`#09090B`) with amber accent (`#F59E0B`).
3. **Zero Unsafe Code & Zero External Tools:** `showcase.rs` and `examples/generate_media_previews.rs` remain 100% safe pure Rust with zero new dependencies in `Cargo.toml`.

### 3.2 Comprehensive 16-Section `README.md`
4. Root `README.md` MUST be clear, well-structured, visually scannable on GitHub (both Light and Dark GitHub themes), approachable for non-technical users at the top (Overview, Features, Visuals, Installation, Usage), and thorough for Rust contributors below (Architecture, Project Structure, Dev Setup, Building, Testing, Contributing, Git/PR Workflow, Releases, OS Compatibility, License).
5. Must embed all official previews from `docs/media/` with descriptive `alt` text and valid relative markdown links (`docs/media/brand-banner.png`, `gui-main.png`, `gui-skin-selector.png`, `fullscreen-preview.png`, `skins-gallery.png`, and all 6 `skin-*.png` files).
6. Must include all 16 required sections explicitly as top-level (`##`) headings matching the canonical checklist:
   - Overview (hero header + intro)
   - Features
   - Application Mockups & Screenshots
   - Clock Variant Previews
   - Tech Stack & Architecture
   - Project Structure
   - Installation
   - Usage & Configuration
   - Development Setup
   - Building from Source
   - Testing
   - Contributing
   - Git & Pull Request Workflow
   - Releases & Versioning
   - OS Compatibility
   - License
7. Every canonical artifact filename, CLI flag, keyboard shortcut, `config.toml` path/default, Rust MSRV (`1.85`), crate name, and workflow reference in `README.md` MUST accurately match the implemented codebase and `P5-S1` contracts (zero stale or invented commands).
8. Non-technical user sections (Overview, Features, Installation, Usage) MUST use plain, friendly language (including clear SmartScreen/Gatekeeper notes for unsigned v1 installers) and link prominently to the dedicated download website (`https://keith-poncardas.github.io/plokplok`) as well as GitHub Releases.

## 4. Data & Interface Contracts

### 4.1 Canonical `docs/media/` Asset Inventory (Shared with `README.md` and `P5-S3` Website)

| Filename | Dimensions | Content |
|---|---|---|
| `docs/media/brand-banner.png` | `1280 × 420` | Official PlokPlok logo mark, wordmark, and tagline banner |
| `docs/media/gui-main.png` | `1400 × 940` | Compact Management GUI (Dark mode, `Classic Dark` active, 3×2 skin picker, controls rail) |
| `docs/media/gui-skin-selector.png` | `1400 × 940` | Management GUI Light mode & skin selector spotlight (`Warm Paper` selected, unsaved footer state) |
| `docs/media/fullscreen-preview.png` | `1440 × 860` | Fullscreen preview showcase (widescreen 2.5D mid-flip + portrait stacked monitor) |
| `docs/media/skins-gallery.png` | `1440 × 900` | 3×2 overview grid of all 6 built-in clock skins |
| `docs/media/skin-classic-dark.png` | `1280 × 720` | Classic Dark split-flap showcase (`10:09 AM`) |
| `docs/media/skin-light-edition.png` | `1280 × 720` | Light Edition split-flap showcase (`10:09 AM`) |
| `docs/media/skin-midnight-oled.png` | `1280 × 720` | Midnight OLED Minimal showcase (`10:09`, pure `#000000`) |
| `docs/media/skin-warm-paper.png` | `1280 × 720` | Warm Paper split-flap showcase (`10:09 AM` + date) |
| `docs/media/skin-retro-amber.png` | `1280 × 720` | Retro Amber Digital showcase (`10:09:36`) |
| `docs/media/skin-swiss-analog.png` | `1280 × 720` | Swiss Analog showcase (`10:09:36` with Swiss red second hand) |

### 4.2 Generator Command Contract
- Command: `cargo run -p plokplok-render --example generate_media_previews`
- Behavior: Creates `docs/media/` if absent, writes all 11 PNGs deterministically, prints generated count, and exits `0`.

## 5. Edge Cases, Error Handling & Security
- **Deterministic Output Across OSes:** Because `showcase.rs` relies strictly on bundled SIL OFL fonts (`assets/fonts/Oswald-Bold.ttf`, `assets/fonts/Inter-SemiBold.ttf`) and deterministic fixed timestamps (`2026-12-28 10:09:36`), output PNGs are identical across Windows, macOS, and Linux (zero host system-font drift).
- **Reasonable Repository Footprint:** `tiny-skia`'s PNG encoder compresses clean flat/vector surfaces efficiently; showcase PNG dimensions stay crisp (`1280–1440px` wide) without bloating git history with multi-megabyte raw textures.
- **No Broken Relative Links:** Automated test extracts every relative markdown link/image path from `README.md` (ignoring external `http://` / `https://` URLs and `#anchor` links) and asserts the target file/directory exists on disk.
- **Zero External Runtime Calls:** Generating previews and running verification tests require zero internet access or live display server (`DISPLAY`/`WAYLAND_DISPLAY` not needed).

## 6. Acceptance Criteria
- [ ] `cargo run -p plokplok-render --example generate_media_previews` executes cleanly in pure Rust with zero external tools and writes all 11 documented PNG showcases under `docs/media/`.
- [ ] All 11 PNG files exist under `docs/media/` with valid PNG headers, exact documented dimensions, non-blank visual content, pure `#000000` canvas pixels on `skin-midnight-oled.png`, and deterministic byte parity verified by `crates/plokplok-render/tests/media_previews.rs`.
- [ ] `gui-main.png` and `gui-skin-selector.png` accurately depict the implemented v1 `700 × 470` management GUI layout, controls, Horological Minimalism Dark/Light tokens, and real rendered clock previews/swatches.
- [ ] `README.md` explicitly covers all 16 required sections (Overview, Features, Application Mockups & Screenshots, Clock Variant Previews, Tech Stack & Architecture, Project Structure, Installation, Usage & Configuration, Development Setup, Building from Source, Testing, Contributing, Git & Pull Request Workflow, Releases & Versioning, OS Compatibility, License) with accurate commands, paths, and plain-language user guidance.
- [ ] Automated markdown link/image audit confirms every relative image and file reference in `README.md` resolves to an existing path in the repository with zero broken links.
- [ ] Zero new external Cargo crate dependencies are added and `atool verify P5-S2 --json` passes (`cargo test --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace --all-targets`, `cargo build --workspace`) with zero warnings.

## 7. Open Questions & Ambiguities
None — all ambiguities resolved.
