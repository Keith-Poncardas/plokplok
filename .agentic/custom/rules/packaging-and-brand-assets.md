---
description: Canonical release artifact naming, deterministic media/brand asset pipelines, line-ending hygiene, and official creator support link for PlokPlok.
---

# Packaging, Deterministic Assets & Brand Consistency Guardrails

1. **Canonical Release Artifact Contract:** Keep GitHub Releases (`release.yml`), `README.md`, and the `website/` download sync (`P5-S3`) aligned on exact filenames: `PlokPlok-<version>-windows-x64-setup.exe`, `PlokPlok-<version>-macos-universal.dmg`, `PlokPlok-<version>-macos-universal.pkg`, `PlokPlok-<version>-linux-x86_64.AppImage`, `plokplok_<version>_amd64.deb`, and `SHA256SUMS.txt`.
2. **Deterministic Asset Regeneration:** Whenever brand marks or clock skins change visually, re-run `cargo run -p plokplok-render --example generate_brand_assets` and `cargo run -p plokplok-render --example generate_media_previews` and keep `brand_assets.rs` and `media_previews.rs` byte-parity tests passing.
3. **Strict LF on POSIX Scripts & Workflows:** Never introduce CRLF (`\r`) into `scripts/**/*.sh`, `.github/workflows/*.yml`, or `packaging/linux/*.desktop`; preserve `.gitattributes` rules and `packaging_and_ci.rs` contract checks.
4. **Official Creator Support Link:** When adding optional open-source support / coffee links in documentation or the PlokPlok download website (`website/`), link to `https://ko-fi.com/dev_keith_io` styled in Horological Minimalism dark/amber tokens (`docs/media/support-kofi.svg`).
