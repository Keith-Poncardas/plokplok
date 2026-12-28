# Implementation Plan: P1-S2 — Official PlokPlok Logo & Multi-OS Icon Asset Pipeline

## 1. Technical Approach

### Pure-Rust Rendering & Zero-External-Tool Pipeline
Build the brand asset pipeline directly inside `crates/plokplok-render` using **`tiny-skia`** (`ADR-001`, reused directly by `P2-S1` for the clock renderer) with zero external CLI tools (no ImageMagick, Inkscape, Python, or Node) and zero `unsafe` code:

1. **Workspace Dependency (`tiny-skia`):**
   - Add `tiny-skia = "0.11"` under `[workspace.dependencies]` in root `Cargo.toml` and inherit it in `crates/plokplok-render/Cargo.toml`.
   - Use `tiny-skia`'s built-in `Pixmap::encode_png()` for lossless anti-aliased RGBA PNG output, and write compact, spec-exact, 100% safe-Rust binary encoders for Windows `.ico`, Windows 24-bit `BI_RGB` `.bmp`, and macOS `.icns`.
2. **Modular `plokplok_render::brand` Architecture:**
   - `src/brand/mod.rs` — Public types (`OpticalTier`, `BrandAssetError`), Horological Minimalism color palette constants synchronized 1:1 with `docs/design/tokens.json`, high-level render entrypoints, and `generate_all_assets(assets_root: &Path)` orchestrator.
   - `src/brand/draw.rs` — Anti-aliased `tiny-skia` vector geometry for the split-flap clock tile mark across the three optical scaling tiers (`Micro` `16–24px`, `Standard` `32–128px`, `Hero` `256–1024px`), plus composite brand renders (`render_nsis_header`, `render_nsis_sidebar`, `render_macos_thumbnail`, `render_apple_touch_icon`, `render_og_image`).
   - `src/brand/svg.rs` — Deterministic pure-vector SVG emitters (`master_svg`, `simple_svg`, `wordmark_svg`) using LF line endings, explicit `xmlns` and `viewBox`, and zero scripts or external references.
   - `src/brand/encoders.rs` — Spec-compliant safe-Rust binary encoders:
     - `encode_bmp_24`: Unpremultiplies `tiny-skia` RGBA onto an opaque surface, writes 14-byte `BITMAPFILEHEADER` (`"BM"`) + 40-byte `BITMAPINFOHEADER` (`biBitCount = 24`, `biCompression = 0`, positive `biHeight`) + bottom-up BGR scanlines padded to 4-byte row stride.
     - `encode_ico`: Writes 6-byte `ICONDIR` + 16-byte `ICONDIRENTRY` table (`256` encoded as byte `0`); emits `<= 64px` frames as 32-bit BGRA DIB (`biHeight = size * 2`, unpremultiplied bottom-up BGRA XOR data + 32-bit-aligned 1-bit AND mask) for universal Windows 7–11 and NSIS compatibility, and `> 64px` frames (`128`, `256`) as PNG payloads.
     - `encode_icns`: Writes `"icns"` magic + big-endian file length + big-endian `[OSType | chunk_len | PNG bytes]` records for all 11 standard chunks (`icp4`–`ic14`).
3. **Deterministic Generator CLI Example:**
   - `crates/plokplok-render/examples/generate_brand_assets.rs` invokes `plokplok_render::brand::generate_all_assets` targeting `<workspace_root>/assets`, producing byte-identical outputs on repeated runs across Windows, Linux, and macOS.
4. **Automated Asset Verification Suite:**
   - `crates/plokplok-render/tests/brand_assets.rs` runs automatically on every `cargo test --workspace` / `atool verify`, parsing and validating all 29 committed files under `assets/` (headers, exact pixel dimensions, container framing, non-blank pixel variance, SVG well-formedness & tokens, optical scaling tiers, and byte-level determinism).

### Design System & Token Alignment
- Every rendered surface and SVG uses exact tokens from `docs/design/design-system.md` Section 2 & `docs/design/tokens.json`:
  - Tile base `#141416`, top flap `#18181B`, bottom flap `#121214`, rim highlight `#2A2A2E`
  - Hinge seam `#050506`, off-white clock hands `#E4E4E7`, horological amber pivot/accent `#F59E0B`
  - Dark surfaces `#09090B` / `#121215`, light NSIS header surface `#FAFAFA` / `#E4E4E7`
- Optical scaling tiers (`Micro`, `Standard`, `Hero`) ensure `16×16` and `24×24` taskbar/favicon icons remain bold and legible without blurred micro-bevels, while `256–1024px` icons include refined hinge recess, mechanical side notches, and cardinal hour batons.
- Visual inspection of generated PNG outputs (`plokplok-16.png`, `plokplok-256.png`, `thumbnail@2x.png`, `og-image.png`) will be performed directly during implementation before handoff to verification.

### API/CLI Contracts, Error Handling & Backward Compatibility
- Existing `plokplok_render::renderer_info()` remains intact; `pub mod brand;` is added cleanly to `plokplok_render`.
- Fallible encoding/IO operations return typed `BrandAssetError` (`std::fmt::Display` + `std::error::Error`) with zero `.unwrap()` in library code.
- Adding `tiny-skia` updates `Cargo.lock` (tracked in Git per `P1-S1` convention).

## 2. Planned File Changes

### Create
- `crates/plokplok-render/src/brand/mod.rs` — Public brand asset API, `OpticalTier`, `BrandAssetError`, color tokens, and `generate_all_assets` orchestrator.
- `crates/plokplok-render/src/brand/draw.rs` — `tiny-skia` vector drawing for optically scaled PlokPlok icons and composite installer/macOS/web graphics.
- `crates/plokplok-render/src/brand/svg.rs` — Master, simplified micro, and horizontal wordmark SVG emitters.
- `crates/plokplok-render/src/brand/encoders.rs` — Safe-Rust 24-bit `BI_RGB` BMP, multi-size ICO (DIB + PNG), and Apple ICNS encoders.
- `crates/plokplok-render/examples/generate_brand_assets.rs` — Deterministic CLI generator producing all 29 brand and platform assets.
- `crates/plokplok-render/tests/brand_assets.rs` — Automated integration test suite verifying all 29 committed assets, binary container integrity, dimensions, SVGs, and determinism.
- `assets/brand/{plokplok.svg,plokplok-simple.svg,plokplok-wordmark.svg}` — Master & optical SVG brand assets.
- `assets/brand/png/plokplok-{16,24,32,48,64,128,256,512,1024}.png` — 9 optically scaled master PNGs.
- `assets/icons/windows/{plokplok.ico,nsis-header.bmp,nsis-sidebar.bmp}` — Windows multi-size icon and NSIS wizard graphics.
- `assets/icons/macos/{PlokPlok.icns,thumbnail.png,thumbnail@2x.png}` — macOS icon bundle and `.saver` thumbnails.
- `assets/icons/linux/hicolor/{16x16,32x32,48x48,128x128,256x256,512x512}/apps/plokplok.png` and `assets/icons/linux/hicolor/scalable/apps/plokplok.svg` — Linux `hicolor` icon hierarchy.
- `assets/icons/web/{favicon.ico,favicon.svg,apple-touch-icon.png,icon-192.png,icon-512.png,og-image.png}` — Website favicons and social share image.

### Modify
- `Cargo.toml` — Add `tiny-skia = "0.11"` under `[workspace.dependencies]`.
- `crates/plokplok-render/Cargo.toml` — Add `tiny-skia.workspace = true`.
- `crates/plokplok-render/src/lib.rs` — Export `pub mod brand;`.
- `Cargo.lock` — Updated automatically by Cargo when resolving `tiny-skia`.

## 3. Data & Migration Plan
None — `P1-S2` produces static brand/icon assets and pure-Rust rendering/encoding modules with no database or user config changes.

## 4. Verification & Test Strategy

| Acceptance Criterion (`spec.md` Section 7) | Verification Method |
|---|---|
| 1. All 29 brand and platform assets exist at exact documented paths under `assets/` | `tests/brand_assets.rs::all_required_assets_exist_and_are_non_empty` + PNG/SVG dimension assertions |
| 2. Optical scaling follows Design System Section 2 (`Micro`, `Standard`, `Hero`) with crisp `16×16` legibility | Unit tests on `OpticalTier::for_size` + `tests/brand_assets.rs::optical_tiers_and_contrast_are_distinct` + direct visual inspection of rendered PNGs (`16px`, `256px`, `thumbnail@2x.png`, `og-image.png`) |
| 3. Windows `plokplok.ico` (7 sizes) + 24-bit uncompressed `BI_RGB` NSIS BMPs (`150×57`, `164×314`) valid | Binary parser tests in `tests/brand_assets.rs::windows_ico_and_nsis_bmps_are_valid` checking ICO directory, DIB/PNG payloads, `"BM"`, `biBitCount == 24`, `biCompression == 0`, exact stride & size |
| 4. macOS `PlokPlok.icns` valid `"icns"` header + all 11 PNG chunks (`icp4`–`ic14`) | Binary parser test `tests/brand_assets.rs::macos_icns_and_thumbnails_are_valid` checking `"icns"` magic, big-endian total length, and embedded PNG IHDR width/height per OSType |
| 5. Automated integration tests verify existence, headers, dimensions, non-blank content, SVGs & determinism | Full `crates/plokplok-render/tests/brand_assets.rs` suite including deterministic re-render byte-equality checks and SVG XML/token/LF checks |
| 6. `atool verify P1-S2 --json` passes all configured checks with zero warnings | Execute `atool verify P1-S2 --json` covering `cargo test`, `cargo fmt --check`, `cargo clippy -D warnings`, `cargo check`, and `cargo build` |
