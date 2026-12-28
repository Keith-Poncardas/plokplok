# Implementation Tasks: P1-S2 — Official PlokPlok Logo & Multi-OS Icon Asset Pipeline

- [x] Task 1: Add `tiny-skia = "0.11"` to root `Cargo.toml` `[workspace.dependencies]` and `crates/plokplok-render/Cargo.toml`
- [x] Task 2: Implement `crates/plokplok-render/src/brand/encoders.rs` with 100% safe-Rust `encode_bmp_24` (24-bit `BI_RGB` bottom-up), `encode_ico` (DIB `<= 64px` + PNG `> 64px`), and `encode_icns` (Apple ICNS big-endian container) plus encoder unit tests
- [x] Task 3: Implement `crates/plokplok-render/src/brand/draw.rs` with Horological Minimalism `tiny-skia` vector icon rendering across `Micro` (`16–24px`), `Standard` (`32–128px`), and `Hero` (`256–1024px`) tiers plus NSIS header/sidebar, macOS `.saver` thumbnails, Apple touch icon, and OG social image
- [x] Task 4: Implement `crates/plokplok-render/src/brand/svg.rs` emitting deterministic static SVGs (`plokplok.svg`, `plokplok-simple.svg`, `plokplok-wordmark.svg`) with exact brand tokens and LF line endings
- [x] Task 5: Wire `crates/plokplok-render/src/brand/mod.rs`, export `pub mod brand;` from `crates/plokplok-render/src/lib.rs`, and create `crates/plokplok-render/examples/generate_brand_assets.rs`
- [x] Task 6: Run `cargo run -p plokplok-render --example generate_brand_assets` to generate all 31 assets under `assets/` and visually inspect key rendered PNGs (`16px`, `64px`, `256px`, `thumbnail@2x.png`, `og-image.png`)
- [x] Task 7: Implement `crates/plokplok-render/tests/brand_assets.rs` verifying all 31 files, PNG/ICO/BMP/ICNS/SVG container headers and exact dimensions, non-blank pixel variance, optical tier separation, and byte-identical determinism
- [x] Task 8: Run `atool verify P1-S2 --json` and resolve any formatting, Clippy, or test issues
