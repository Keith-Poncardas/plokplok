---
artifact: spec
status: approved
version: 2
updated_at: '2026-12-27T15:11:16Z'
upstream_hashes:
  project_context: 705b3c337820bd253650c309d12f93022b0499e3d272978c94fe56841cea9f7c
  design: 34f4b2cfdb63e3fa9758247347aa5909a238792d65da98c13c007830defadd1b
---

# Specification: P1-S2 — Official PlokPlok Logo & Multi-OS Icon Asset Pipeline

## 1. Traceability
- **Roadmap Phase:** `PHASE-1` — Workspace Foundation, Brand Assets & Configuration Core
- **Specification ID:** `P1-S2`
- **Depends On:** `P1-S1` (`IMPLEMENTED`)
- **Project Context References:**
  - Section 4.4 (Official Branding & End-to-End Icon Consistency)
  - Section 4.6 (Mandatory Final Deliverables — Item 3)
  - Section 5 (Technology Stack — Pure Rust, Zero Bloat)
- **Design System References:**
  - `docs/design/design-system.md` Section 1 (Horological Minimalism Aesthetic)
  - `docs/design/design-system.md` Section 2 (Official Brand Mark, Optical Scaling Rules & Required Platform Assets)
  - `docs/design/tokens.json` (Brand & UI Color Palette)
- **ADR References:**
  - `ADR-001` (Pure-Rust `tiny-skia` 2D Rendering Core)
  - `ADR-005` (Branded OS Installers & Website)
  - `ADR-006` (Horological Minimalism Design System & Multi-Resolution Split-Flap Tile Icons)

## 2. Objective & Scope
Design the official **PlokPlok** brand identity following the **Horological Minimalism** aesthetic and build a 100% pure-Rust, deterministic asset generation and verification pipeline producing crisp, optically scaled icon sets and installer graphics for Windows, macOS, Linux, and the dedicated download website.

### In Scope
- Official Horological Minimalism split-flap tile brand mark in vector SVG (`assets/brand/plokplok.svg`, `assets/brand/plokplok-simple.svg`, `assets/brand/plokplok-wordmark.svg`) and optically scaled PNG master matrix (`16, 24, 32, 48, 64, 128, 256, 512, 1024` px).
- Windows icon and NSIS installer branding assets under `assets/icons/windows/`:
  - Multi-size `plokplok.ico` (`16, 24, 32, 48, 64, 128, 256` px) ready for pre-install NSIS `.exe` embedding, app `.exe`, `.scr`, and desktop shortcuts.
  - Branded NSIS wizard header (`nsis-header.bmp`, `150×57` px, 24-bit uncompressed `BI_RGB` BMP) and sidebar (`nsis-sidebar.bmp`, `164×314` px, 24-bit uncompressed `BI_RGB` BMP).
- macOS icon and screensaver thumbnail assets under `assets/icons/macos/`:
  - Multi-resolution `PlokPlok.icns` (`16`–`1024` px `@1x`/`@2x` standard Apple ICNS chunks) for `.app` and `.dmg` volume icon.
  - `thumbnail.png` (`180×116` px) and `thumbnail@2x.png` (`360×232` px) for `PlokPlok.saver` in macOS Screen Saver settings.
- Linux `hicolor` icon hierarchy under `assets/icons/linux/hicolor/` (`16, 32, 48, 128, 256, 512` px PNGs + `scalable/apps/plokplok.svg`).
- Dedicated website favicon and social preview assets under `assets/icons/web/` (`favicon.ico`, `favicon.svg`, `apple-touch-icon.png`, `icon-192.png`, `icon-512.png`, `og-image.png`).
- Deterministic pure-Rust asset generator (`cargo run -p plokplok-render --example generate_brand_assets`) built on `tiny-skia` (zero external ImageMagick/Inkscape/Python/Node requirements).
- Automated pure-Rust verification test suite (`crates/plokplok-render/tests/brand_assets.rs`) running under `cargo test --workspace` to validate existence, binary container headers, exact dimensions, non-blank visual content, SVG structure, and optical scaling distinctions.

### Out of Scope
- Embedding `plokplok.ico` into Windows PE binaries via `build.rs` / `winres` — covered in `P3-S2`.
- Assembling the macOS `PlokPlok.saver` bundle and `Info.plist` — covered in `P3-S3`.
- Loading the window/taskbar icon inside the `iced` management GUI — covered in `P4-S1`.
- Authoring NSIS `.nsi`, `.dmg`/`.pkg`, and `.AppImage`/`.deb` packaging scripts — covered in `P5-S1`.
- Application UI screenshots and 6-skin showcase mockups under `docs/media/` — covered in `P5-S2`.
- Building the static HTML/CSS/JS download website under `website/` — covered in `P5-S3`.

## 3. Functional Requirements

### 3.1 Official Brand Mark Visual Design (Horological Minimalism)
1. **Primary Emblem Geometry:**
   - Rounded matte charcoal split-flap tile (`#141416` base, top flap `#18181B`, bottom flap `#121214`, subtle `#2A2A2E` rim highlight) representing a precision mechanical flip-clock tile.
   - Crisp dark horizontal center hinge seam (`#050506`) bisecting the tile cleanly.
   - Minimalist geometric horological clock hands set to the classic balanced `10:10` position in high-contrast off-white (`#E4E4E7`), cleanly intersecting behind/across the hinge aesthetic so the emblem is immediately recognizable as a clock screensaver even at `16×16` px.
   - Restrained warm horological amber center pivot / brand indicator dot (`#F59E0B`) anchoring the hands with a crisp dark separation ring at medium/large sizes.
2. **Three Optical Scaling Tiers (`docs/design/design-system.md` Section 2):**
   - **Micro Tier (`16×16`, `24×24` px):** Larger tile fill (`~92%` of canvas) with pixel-snapped rounded corners, thicker high-contrast center hinge seam, omitted micro-bevels/cardinal ticks/side notches, bold readable `10:10` hands, and prominent amber center dot (`#F59E0B`) so taskbar, tray, and browser favicons stay razor-sharp.
   - **Standard Tier (`32×32`, `48×48`, `64×64`, `128×128` px):** Balanced tile fill (`~88%` of canvas), subtle `#2A2A2E` rim highlight, crisp hinge seam with recessed shadow line, mechanical left/right side hinge notches (`>= 64px`), clean `10:10` hands, and amber center dot with subtle dark collar.
   - **Hero / Retina Tier (`256×256`, `512×512`, `1024×1024` px):** Refined top/bottom split-flap luminance separation (`#18181B` → `#121214`), subtle top inner edge highlight, recessed center hinge channel with precision mechanical side cutouts, four restrained cardinal hour batons (12, 3, 6, 9 o'clock), precision rounded-cap `10:10` hands, and amber pivot dot.
3. **Wordmark Lockup (`assets/brand/plokplok-wordmark.svg`):**
   - Horizontal vector lockup pairing the PlokPlok tile mark left with clean geometric `"PlokPlok"` brand typography right (`viewBox="0 0 360 96"`), using pure vector paths/clean sans fallback and brand tokens (`#F4F4F5` + `#F59E0B` accent) suitable for dark surfaces in documentation and banners.

### 3.2 Multi-OS & Web Asset Matrix
1. **Master Brand Assets (`assets/brand/`):**
   - `plokplok.svg` (Hero-tier master vector, `viewBox="0 0 512 512"`).
   - `plokplok-simple.svg` (Micro-tier optical vector, `viewBox="0 0 64 64"`).
   - `plokplok-wordmark.svg` (horizontal brand lockup, `viewBox="0 0 360 96"`).
   - `png/plokplok-{16,24,32,48,64,128,256,512,1024}.png` (9 RGBA PNGs rasterized with optical tier matching each size).
2. **Windows Assets (`assets/icons/windows/`):**
   - `plokplok.ico`: Valid ICO container holding all 7 required resolutions (`16, 24, 32, 48, 64, 128, 256` px). Frames `16–64` px MUST be encoded as standard 32-bit BGRA DIB (BMP without 14-byte file header + 1-bit AND mask) for maximum compatibility with Windows 7/8.1, NSIS, and Win32 resource tools; frames `128` and `256` px MUST be encoded as PNG payloads for crisp high-DPI File Explorer rendering.
   - `nsis-header.bmp`: Exact `150×57` px, 24-bit uncompressed Windows BMP (`BI_RGB`, bottom-up scanlines, 4-byte row alignment) on a clean light neutral header strip (`#FAFAFA` with subtle bottom `#E4E4E7` divider and `#F59E0B` accent rule) displaying the crisp PlokPlok tile mark on the right.
   - `nsis-sidebar.bmp`: Exact `164×314` px, 24-bit uncompressed Windows BMP (`BI_RGB`) on a matte obsidian surface (`#09090B` → `#121215`) featuring the centered PlokPlok tile mark, subtle horological framing lines, and restrained `#F59E0B` accent rule.
3. **macOS Assets (`assets/icons/macos/`):**
   - `PlokPlok.icns`: Valid Apple ICNS container (`magic = "icns"`, exact big-endian file size) containing all standard PNG-backed chunks covering `16`–`1024` px `@1x`/`@2x`:
     - `icp4` (`16×16`), `icp5` (`32×32`), `icp6` (`64×64`), `ic07` (`128×128`), `ic08` (`256×256`), `ic09` (`512×512`), `ic10` (`1024×1024`), `ic11` (`32×32`, 16@2x), `ic12` (`64×64`, 32@2x), `ic13` (`256×256`, 128@2x), `ic14` (`512×512`, 256@2x).
   - `thumbnail.png` (`180×116` px) and `thumbnail@2x.png` (`360×232` px): Crisp miniature Classic Dark split-flap clock composition with the Horological Minimalism dual-tile look for macOS Screen Saver preferences.
4. **Linux `hicolor` Assets (`assets/icons/linux/hicolor/`):**
   - `16x16/apps/plokplok.png`, `32x32/apps/plokplok.png`, `48x48/apps/plokplok.png`, `128x128/apps/plokplok.png`, `256x256/apps/plokplok.png`, `512x512/apps/plokplok.png`
   - `scalable/apps/plokplok.svg`
5. **Website & Social Assets (`assets/icons/web/`):**
   - `favicon.ico` (3 frames: `16, 32, 48` px, 32-bit BGRA DIB).
   - `favicon.svg` (Micro-tier optical SVG).
   - `apple-touch-icon.png` (`180×180` px, opaque dark `#09090B` rounded-safe backdrop so iOS never adds black artifacts around transparent corners).
   - `icon-192.png` (`192×192` px) and `icon-512.png` (`512×512` px).
   - `og-image.png` (`1200×630` px, dark `#09090B` Horological Minimalism showcase graphic featuring the official PlokPlok tile mark and split-flap visual balance).

### 3.3 Deterministic Pure-Rust Generator & Verification Suite
1. Add `tiny-skia` to `[workspace.dependencies]` in root `Cargo.toml` and as a dependency of `crates/plokplok-render` (reused directly by `P2-S1` for the clock renderer core).
2. Implement clean reusable brand-icon rendering and binary container encoding modules inside `crates/plokplok-render` (or `crates/plokplok-render/src/brand.rs`) with an executable generator example `crates/plokplok-render/examples/generate_brand_assets.rs` runnable via:
   ```bash
   cargo run -p plokplok-render --example generate_brand_assets
   ```
   Running the generator twice MUST produce byte-identical outputs across every generated file (100% deterministic — no timestamps, no random seeds).
3. Implement an automated integration test suite at `crates/plokplok-render/tests/brand_assets.rs` executed automatically by `cargo test --workspace` that parses and validates every single committed asset under `assets/` without relying on external CLI tools.

## 4. Data & Interface Contracts

### Repository Asset Tree (`assets/`)
```text
assets/
├── brand/
│   ├── plokplok.svg
│   ├── plokplok-simple.svg
│   ├── plokplok-wordmark.svg
│   └── png/
│       ├── plokplok-16.png
│       ├── plokplok-24.png
│       ├── plokplok-32.png
│       ├── plokplok-48.png
│       ├── plokplok-64.png
│       ├── plokplok-128.png
│       ├── plokplok-256.png
│       ├── plokplok-512.png
│       └── plokplok-1024.png
└── icons/
    ├── windows/
    │   ├── plokplok.ico
    │   ├── nsis-header.bmp
    │   └── nsis-sidebar.bmp
    ├── macos/
    │   ├── PlokPlok.icns
    │   ├── thumbnail.png
    │   └── thumbnail@2x.png
    ├── linux/
    │   └── hicolor/
    │       ├── 16x16/apps/plokplok.png
    │       ├── 32x32/apps/plokplok.png
    │       ├── 48x48/apps/plokplok.png
    │       ├── 128x128/apps/plokplok.png
    │       ├── 256x256/apps/plokplok.png
    │       ├── 512x512/apps/plokplok.png
    │       └── scalable/apps/plokplok.svg
    └── web/
        ├── favicon.ico
        ├── favicon.svg
        ├── apple-touch-icon.png
        ├── icon-192.png
        ├── icon-512.png
        └── og-image.png
```

### Public Rust Module Contract (`plokplok_render::brand`)
- `pub enum OpticalTier { Micro, Standard, Hero }` with `OpticalTier::for_size(size: u32) -> Self` (`<= 24 => Micro`, `25..=128 => Standard`, `>= 129 => Hero`).
- `pub fn render_app_icon(size: u32) -> tiny_skia::Pixmap` — renders the official PlokPlok icon at `size × size` using the appropriate optical tier and anti-aliased vector geometry.
- `pub fn encode_ico(frames: &[(u32, tiny_skia::Pixmap)]) -> Result<Vec<u8>, BrandAssetError>` — encodes valid multi-resolution ICO binary (`<= 64px` as 32-bit BGRA DIB + AND mask; `> 64px` as PNG).
- `pub fn encode_bmp_24(pixmap: &tiny_skia::Pixmap) -> Vec<u8>` — encodes valid 24-bit uncompressed `BI_RGB` Windows BMP with 4-byte row padding and bottom-up scanlines.
- `pub fn encode_icns(chunks: &[([u8; 4], Vec<u8>)]) -> Vec<u8>` — encodes valid Apple ICNS binary container with big-endian headers.
- `pub fn render_nsis_header() -> tiny_skia::Pixmap` (`150×57`), `pub fn render_nsis_sidebar() -> tiny_skia::Pixmap` (`164×314`), `pub fn render_macos_thumbnail(scale: u32) -> tiny_skia::Pixmap` (`180×116` / `360×232`), `pub fn render_apple_touch_icon() -> tiny_skia::Pixmap` (`180×180`), and `pub fn render_og_image() -> tiny_skia::Pixmap` (`1200×630`).

## 5. UI/UX, Visual Craft & Accessibility
- Strictly adheres to `docs/design/design-system.md` Section 2 & `docs/design/tokens.json` hex tokens (`#141416`, `#18181B`, `#121214`, `#2A2A2E`, `#050506`, `#E4E4E7`, `#F59E0B`, `#09090B`, `#FAFAFA`).
- High contrast between charcoal tile (`#141416`) and off-white hands (`#E4E4E7`, contrast ratio `> 13:1`, exceeding WCAG AAA) plus warm amber focal point (`#F59E0B`, contrast ratio `> 8:1` against `#141416`).
- Legibility on both Light and Dark OS taskbars/docks/File Explorer backgrounds: dark tile silhouette stays crisp on Light Windows/macOS themes, while subtle `#2A2A2E` outer rim keeps the tile silhouette separated on pure-black Dark taskbars/docks.
- Visual review of rendered PNG outputs (`16px`, `256px`, `nsis-header.bmp`/`nsis-sidebar.bmp`, `thumbnail@2x.png`, `og-image.png`) performed directly before verification sign-off.

## 6. Edge Cases, Error Handling & Security
- **NSIS BMP Strictness:** NSIS `MUI_HEADERIMAGE_BITMAP` and `MUI_WELCOMEFINISHPAGE_BITMAP` reject 32-bit BMPs, compressed BMPs, and top-down BMPs on older Windows/NSIS versions. Encoder MUST strictly emit 24-bit `BI_RGB` (`compression = 0`), positive `biHeight` (bottom-up scanlines), and 4-byte padded row stride (`(width * 3 + 3) & !3`), compositing alpha cleanly onto the solid background color.
- **ICO Directory Width/Height Encoding:** In ICO directory entries, `256` px is encoded as byte `0` (per Microsoft ICO spec); `16..128` encode their literal byte value. AND-mask rows are padded to 32-bit (4-byte) boundaries.
- **ICNS Big-Endian Headers:** Every ICNS chunk length includes its 8-byte header (`4-byte OSType + 4-byte length + payload.len()`), and root file length includes the 8-byte `"icns"` header.
- **Zero Unsafe Code:** All binary container encoders/decoders and `tiny-skia` vector drawing use 100% safe Rust (passing `unsafe_code = "warn"` with `-D warnings`).
- **SVG Security & Portability:** Generated SVGs contain strictly static geometric shapes/paths with explicit `xmlns="http://www.w3.org/2000/svg"` and `viewBox`, with zero `<script>`, zero external URLs/fonts/images, and LF line endings.
- **Cross-Platform Determinism:** Running `generate_brand_assets` on Windows, Linux, or macOS creates parent directories automatically and writes deterministic byte-identical files using explicit LF endings for SVGs.

## 7. Acceptance Criteria
- [ ] All 29 required brand and platform assets exist at their exact documented paths under `assets/`:
  - 3 SVGs + 9 PNGs (`16`–`1024` px) under `assets/brand/`
  - `plokplok.ico` + `nsis-header.bmp` (`150×57`) + `nsis-sidebar.bmp` (`164×314`) under `assets/icons/windows/`
  - `PlokPlok.icns` + `thumbnail.png` (`180×116`) + `thumbnail@2x.png` (`360×232`) under `assets/icons/macos/`
  - 6 `hicolor` PNGs (`16`–`512` px) + `scalable/apps/plokplok.svg` under `assets/icons/linux/hicolor/`
  - `favicon.ico`, `favicon.svg`, `apple-touch-icon.png` (`180×180`), `icon-192.png` (`192×192`), `icon-512.png` (`512×512`), and `og-image.png` (`1200×630`) under `assets/icons/web/`
- [ ] Optical scaling follows `docs/design/design-system.md` Section 2 across `Micro` (`16–24px`), `Standard` (`32–128px`), and `Hero` (`256–1024px`) tiers, visually verified for legibility down to `16×16` px.
- [ ] `assets/icons/windows/plokplok.ico` parses cleanly with all 7 required resolutions (`16, 24, 32, 48, 64, 128, 256` px), and both NSIS BMP files parse cleanly as valid 24-bit uncompressed `BI_RGB` bitmaps with exact dimensions (`150×57` and `164×314`).
- [ ] `assets/icons/macos/PlokPlok.icns` parses cleanly with valid `"icns"` header and all 11 required PNG chunks (`icp4` through `ic14`) matching exact pixel dimensions.
- [ ] Automated integration tests in `crates/plokplok-render/tests/brand_assets.rs` verify every asset file's existence, binary header integrity, exact pixel dimensions, non-blank content, SVG validity, and generator determinism.
- [ ] `atool verify P1-S2 --json` passes all configured checks (`cargo test --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace --all-targets`, `cargo build --workspace`) with zero warnings and zero errors.

## 8. Open Questions & Ambiguities
None — all ambiguities resolved.
