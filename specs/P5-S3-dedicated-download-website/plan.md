# Implementation Plan: P5-S3 — Dedicated Static Download Website & GitHub Pages Release Sync

## 1. Technical Approach

### Architecture & Zero-Bloat Static Design
- **Self-Contained Static Root (`website/`):** Everything required for GitHub Pages (`https://keith-poncardas.github.io/plokplok`) lives directly inside `website/` with zero Node.js/npm build chain, zero CSS/JS frameworks, and zero third-party CDNs or analytics.
- **Canonical Asset Mirroring:** Web favicons (`assets/icons/web/*`), brand vector (`assets/brand/plokplok.svg`), bundled SIL OFL 1.1 fonts (`assets/fonts/{Oswald-Bold.ttf,Inter-SemiBold.ttf,OFL.txt}`), and deterministic `P5-S2` previews (`docs/media/{gui-main.png,gui-skin-selector.png,fullscreen-preview.png,support-kofi.svg}`) are mirrored byte-for-byte into `website/assets/{icons,fonts,media}/`. Both local file/HTTP previews and GitHub Pages (`_site/` staged from `website/`) work 100% offline with identical relative paths.
- **Design System Token Parity (`website/styles.css`):**
  - Maps all 15 Dark UI tokens (`:root` / `[data-theme="dark"]`), all 15 Light UI tokens (`[data-theme="light"]`), and all 6 clock skin palettes (`classic_dark`, `light_edition`, `midnight_oled`, `warm_paper`, `retro_amber`, `swiss_analog`) verbatim from `docs/design/tokens.json`.
  - Uses self-hosted `@font-face` (`Oswald` 700 + `Inter` 600) with native system fallbacks and `tabular-nums` for flicker-free clock numerals and checksum readouts.
  - Responsive layout follows `Design System Section 5.4`: `1120px` max container, mobile `< 640px` single-column, tablet `640px–1023px` 2-column grids, desktop `≥ 1024px` split hero + 3-column skin picker/download grids, uniform `44px` button heights, single-line pills (`white-space: nowrap`), and `@media (prefers-reduced-motion: reduce)` overrides.
- **Interactive Client Logic (`website/app.js`):**
  - Single strict-mode IIFE organized into clean, self-contained modules:
    1. **Theme Controller:** Zero-flash inline `<head>` script resolves `localStorage` → `prefers-color-scheme` → `dark` default; `app.js` wires the header toggle with `aria-pressed` and live icon swap.
    2. **OS Auto-Detection:** Inspects `navigator.userAgentData.platform` (fallback to `navigator.platform` / `navigator.userAgent`) to tailor the Hero primary CTA, subtitle, and default Install Guide tab across Windows, macOS, and Linux (falling back gracefully to `#download` on mobile/unknown agents).
    3. **Live 6-Skin Clock Showcase:** Single visibility-aware 1-second scheduler (pauses when `document.hidden`) driving:
       - Split-flap renderer (`classic_dark`, `light_edition`, `warm_paper`) with per-tile `280ms` 2.5D top/bottom fold motion (`140ms` fold-in + `140ms` unfold-out with hinge darkening) triggered strictly on changed tiles, plus top-left `AM`/`PM` badge in 12h mode.
       - Borderless `#000000` geometric numeral renderer (`midnight_oled`) with `180ms` calm fade.
       - Pure inline SVG 7-segment chamfered digit renderer (`retro_amber`) with `#2A1E0A` ghost segments, `#FFB000` active segments, and warm `#F59E0B` phosphor glow.
       - Pure inline SVG matte railway dial renderer (`swiss_analog`) with 60-minute ticks, 12 baton hour indices, `#F4F4F5` hour/minute hands, `#E11D48` Swiss red second hand, and optional date window.
       - Controls: `12-Hour | 24-Hour`, `Seconds`, `Date`, `Fullscreen` (Fullscreen API with fixed overlay fallback + `Esc` exit), plus `role="radiogroup"` keyboard arrow-key support across all 6 skins.
    4. **GitHub Releases Sync:** Renders immediately using baked-in `v0.1.0` fallback links (`website/release-meta.json` + HTML attributes), checks `sessionStorage` (10-minute TTL), then performs a non-blocking `fetch('https://api.github.com/repos/Keith-Poncardas/plokplok/releases/latest')` (`6000ms` timeout). Strictly validates `browser_download_url` / `html_url` against `https://github.com/Keith-Poncardas/plokplok/`, updates DOM via `textContent` and `href` only (zero `innerHTML`), and degrades gracefully on `404`, `403`, or offline.
    5. **Install Tabs & Checksum Copy Helper:** Accessible `role="tablist"` with keyboard arrow navigation, semantic amber warning alert for Windows SmartScreen & macOS Gatekeeper, and clipboard copy helper for the `sha256sum` verification command.
- **GitHub Pages Automation (`.github/workflows/pages.yml`):**
  - Strict LF workflow with least-privilege permissions (`contents: read`, `pages: write`, `id-token: write`) and `concurrency: { group: "pages", cancel-in-progress: false }`.
  - Triggers on `push` to `main` (path-filtered), `release` (`types: [published]`, guarded to skip pre-releases), and `workflow_dispatch`.
  - Stages `website/` into `_site/`, optionally refreshes `_site/release-meta.json` from the latest stable GitHub Release API using `${{ secrets.GITHUB_TOKEN }}` (non-blocking fallback to `Cargo.toml` version), uploads `_site/` via `actions/upload-pages-artifact@v3`, and deploys via `actions/deploy-pages@v4`.

## 2. Planned File Changes

### Create
- `website/.nojekyll` — Disables GitHub Pages Jekyll processing so static files serve verbatim.
- `website/site.webmanifest` — Web app manifest referencing PlokPlok `192×192` and `512×512` PNG icons and `#09090B` theme color.
- `website/release-meta.json` — Baked-in latest stable release fallback metadata (`v0.1.0`, canonical artifact names, repo/release URLs).
- `website/assets/icons/{apple-touch-icon.png,favicon.ico,favicon.svg,icon-192.png,icon-512.png,og-image.png,plokplok.svg}` — Byte-synced web icons and master logo.
- `website/assets/fonts/{Inter-SemiBold.ttf,Oswald-Bold.ttf,OFL.txt}` — Byte-synced SIL OFL 1.1 fonts for authentic offline clock typography.
- `website/assets/media/{gui-main.png,gui-skin-selector.png,fullscreen-preview.png,support-kofi.svg}` — Byte-synced `P5-S2` official screenshots and Ko-fi banner.
- `website/styles.css` — Complete Horological Minimalism stylesheet (Dark + Light parity, 6 skin styles, 2.5D flip keyframes, responsive breakpoints, semantic warning alert, reduced-motion rules).
- `website/index.html` — Semantic HTML5 download website (Header, Hero, Interactive 6-Skin Showcase, Features, Screenshots, 3-OS Download Matrix + Checksums, Tabbed Install Guide + SmartScreen/Gatekeeper Alert, Open Source & Ko-fi Support, Footer).
- `website/app.js` — Zero-dependency vanilla ES6 script (theme toggle, OS detection, live 6-skin clock engine, fullscreen preview, GitHub Releases API sync + caching + fallback, install tabs, checksum copy).
- `.github/workflows/pages.yml` — Automated GitHub Pages build & deployment workflow synced to `main` and stable GitHub Releases.
- `crates/plokplok-core/tests/website_contract.rs` — Automated Rust contract & parity test suite validating all website files, token parity, asset byte parity, canonical filenames, link integrity, jargon audit, and `pages.yml` hygiene.

### Modify
- None (zero changes to Rust production crates, `Cargo.toml`, or `Cargo.lock`).

## 3. Data & Migration Plan
None — PlokPlok is database-free (`workflow.database.enabled: false`). `website/release-meta.json` is a static read-only fallback manifest.

## 4. Verification & Test Strategy

| Acceptance Criterion (`spec.md`) | Verification Method |
|---|---|
| Zero-framework static `website/` layout & zero external CDNs | `crates/plokplok-core/tests/website_contract.rs::website_files_exist_and_have_no_external_cdns` |
| 1:1 Dark/Light UI token & 6-skin palette parity with `tokens.json` | `crates/plokplok-core/tests/website_contract.rs::website_css_tokens_match_design_tokens_json` |
| Byte-for-byte parity of mirrored web icons, fonts, and media + zero broken relative links | `crates/plokplok-core/tests/website_contract.rs::website_assets_match_canonical_sources_and_links_resolve` |
| Canonical `P5-S1` installer filenames, GitHub API/release URLs, Ko-fi link, `noopener noreferrer`, and zero-jargon copy | `crates/plokplok-core/tests/website_contract.rs::website_release_contract_links_and_plain_copy_are_valid` |
| `.github/workflows/pages.yml` LF hygiene, least-privilege permissions, pre-release guard, and official Pages actions | `crates/plokplok-core/tests/website_contract.rs::pages_workflow_enforces_hygiene_permissions_and_release_sync` |
| Interactive 6-skin preview, OS CTA, theme toggle, responsive `360px`/`768px`/`1280px+` rendering, zero console errors & zero horizontal overflow | Live browser inspection via local HTTP server across `360×800`, `768×1024`, and `1280×800` in Dark & Light themes |
| Full workspace lint, typecheck, test, and build gate | `atool verify P5-S3 --json` (`cargo fmt`, `cargo clippy -D warnings`, `cargo check`, `cargo test --workspace`, `cargo build --workspace`) |
