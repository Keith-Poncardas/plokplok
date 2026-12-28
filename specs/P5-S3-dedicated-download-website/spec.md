---
artifact: spec
status: approved
version: 2
updated_at: '2026-12-28T15:07:25Z'
upstream_hashes:
  project_context: 705b3c337820bd253650c309d12f93022b0499e3d272978c94fe56841cea9f7c
  design: 34f4b2cfdb63e3fa9758247347aa5909a238792d65da98c13c007830defadd1b
---

# Specification: P5-S3 — Dedicated Static Download Website & GitHub Pages Release Sync

## 1. Traceability
- **Roadmap Phase:** `PHASE-5` (*CI/CD, Branded Installers, Visual Documentation & Download Website*)
- **Specification ID:** `P5-S3`
- **Depends On:** `P5-S1` (`IMPLEMENTED`), `P5-S2` (`IMPLEMENTED`)
- **Project Context References:** Section 3 (*Target Users*), Section 4.4 (*Official Branding*), Section 4.5 (*Releases & Signing Posture*), Section 4.6 (*Mandatory Final Deliverables*), Section 5 (*Distribution Website*), Section 6 (*GitHub Ecosystem*), Section 7 (*Non-Functional Requirements*)
- **Design System References:** Section 1 (*Horological Minimalism*), Section 2 (*Brand Mark & Web Favicons*), Section 3.1 & 3.2 (*UI & Clock Skin Tokens*), Section 4 (*Typography*), Section 5.1 & 5.4 (*Layout & Breakpoints*), Section 6 (*Component Patterns & Release Fetch States*), Section 7 (*Accessibility & Plain Business Copy*), Section 8 (*Motion & Reduced-Motion*), Section 9 (*Anti-Patterns*)

## 2. Objective & Scope

Deliver a fast, responsive, zero-framework static download website under `website/` deployed to GitHub Pages (`https://keith-poncardas.github.io/plokplok`), enabling everyday non-technical desktop users to preview all six PlokPlok clock styles interactively, identify the right installer for their operating system automatically, read clear installation guidance (including unsigned SmartScreen/Gatekeeper steps), and download releases synchronized automatically with GitHub Releases—without ever needing to navigate GitHub's release UI.

### In Scope
- Self-contained static website inside `website/`:
  - `website/index.html` — semantic HTML5 single-page download & showcase site with Open Graph / Twitter social metadata, official PlokPlok web favicons, `manifest.webmanifest`, and accessible landmark structure.
  - `website/styles.css` — Horological Minimalism CSS custom properties mapped 1:1 from `docs/design/tokens.json` with full Dark (default) and Light theme parity, `prefers-color-scheme` + manual toggle support, responsive `<640px` / `640px–1023px` / `≥1024px` layouts (`1120px` max container), `prefers-reduced-motion` support, and zero external CSS frameworks or CDNs.
  - `website/app.js` — lightweight vanilla ES6 JavaScript (zero third-party runtime dependencies) implementing:
    1. Live-ticking interactive 6-skin clock showcase (Classic Dark, Light Edition, Midnight OLED Minimal, Warm Paper, Retro Amber Digital vector 7-segment, Swiss Analog live hands) with 12h/24h toggle, Show Seconds toggle, Show Date toggle, and 2.5D split-flap / calm transition motion honoring `prefers-reduced-motion`.
    2. Automatic visitor OS detection (Windows, macOS, Linux, with safe generic fallback on mobile/unknown agents) dynamically adapting the hero primary Download CTA while always keeping the full 3-OS download matrix visible below.
    3. Client-side GitHub Releases API synchronization (`https://api.github.com/repos/Keith-Poncardas/plokplok/releases/latest`) with instant baked-in fallback (`website/release-meta.json` + inline default `0.1.0`), `sessionStorage` short-TTL caching (preventing rate-limit exhaustion), zero-layout-shift DOM updates, and graceful offline / `404` / rate-limit fallback.
    4. Dark/Light theme switcher with zero-flash initial theme resolution (`localStorage` + `prefers-color-scheme`), accessible keyboard navigation (arrow keys across skin cards and platform install tabs), and copy-to-clipboard checksum verification command helper.
  - `website/release-meta.json` — machine-readable baked-in latest stable release fallback metadata (`version`, `tag`, `published_at`, `release_url`, canonical artifact filenames).
  - `website/site.webmanifest` — PWA/web icon manifest referencing PlokPlok's `192×192` and `512×512` PNG brand icons.
  - `website/.nojekyll` — disables Jekyll processing on GitHub Pages so static files serve verbatim.
  - `website/assets/` — self-hosted copies synced directly from canonical repo assets (`assets/icons/web/*`, `assets/brand/plokplok.svg`, `assets/fonts/{Oswald-Bold.ttf,Inter-SemiBold.ttf,OFL.txt}`, `docs/media/{gui-main.png,gui-skin-selector.png,fullscreen-preview.png,support-kofi.svg}`) so GitHub Pages (serving `website/` as root) and local previewing work 100% offline with zero external CDN requests and zero broken paths.
- GitHub Pages deployment workflow `.github/workflows/pages.yml`:
  - Uses official GitHub Pages Actions (`actions/configure-pages`, `actions/upload-pages-artifact`, `actions/deploy-pages`) with least-privilege permissions (`contents: read`, `pages: write`, `id-token: write`) and `concurrency` cancellation-safe Pages group.
  - Triggers on `push` to `main` (website/media/brand/version changes), `release` (`published`, skipping pre-releases), and `workflow_dispatch`.
  - Automatically refreshes staged `release-meta.json` with the latest stable GitHub Release tag/date/URL (when available) prior to uploading the Pages artifact, without mutating git history.
- Automated contract verification test (`crates/plokplok-core/tests/website_contract.rs`):
  - Verifies 1:1 token parity between `website/styles.css` and `docs/design/tokens.json` (all 15 Dark + 15 Light UI tokens and all 6 skin palettes).
  - Verifies canonical release artifact filenames (`PlokPlok-<v>-windows-x64-setup.exe`, `PlokPlok-<v>-macos-universal.dmg`, `PlokPlok-<v>-macos-universal.pkg`, `PlokPlok-<v>-linux-x86_64.AppImage`, `plokplok_<v>_amd64.deb`, `SHA256SUMS.txt`), Ko-fi support link (`https://ko-fi.com/dev_keith_io`), and repository URLs.
  - Verifies all relative asset references in `website/index.html`, `website/styles.css`, and `website/site.webmanifest` resolve to existing files inside `website/` and match canonical source bytes in `assets/` and `docs/media/`.
  - Verifies zero external JS/CSS framework CDN references, zero technical jargon in user-facing HTML copy, and strict LF line endings + structural integrity of `.github/workflows/pages.yml`.

### Out of Scope
- Node.js, npm, Vite, React, Next.js, Tailwind build steps, or third-party JS/CSS frameworks.
- Backend servers, telemetry, analytics trackers, cookie consent banners, or external font CDNs.
- Changes to the Rust desktop binaries (`plokplok-gui`, `plokplok-screensaver`, `plokplok-macos-saver`) or release installer scripts shipped in `P5-S1`.
- Custom domain DNS (`CNAME`) configuration beyond the canonical GitHub Pages URL (`https://keith-poncardas.github.io/plokplok`).

## 3. Functional Requirements

### FR-1: Official Branding, Metadata & Theme Parity
1. The page `<head>` MUST include the official PlokPlok favicons (`favicon.svg`, `favicon.ico`, `apple-touch-icon.png`), `site.webmanifest`, canonical URL (`https://keith-poncardas.github.io/plokplok`), descriptive `<title>` (`PlokPlok — Minimalist Clock Screensaver`), and Open Graph / Twitter meta tags referencing `assets/icons/og-image.png`.
2. A tiny inline script in `<head>` (before first paint) MUST apply the stored `localStorage` theme preference (`dark` or `light`) or fall back to `prefers-color-scheme` (defaulting to Horological Minimalism **Dark Mode** when no preference is stored) so visitors never experience a light/dark flash on load.
3. The sticky top header MUST display the official PlokPlok tile mark + wordmark, concise navigation anchors (`Styles`, `Features`, `Screenshots`, `Download`, `Install`), a GitHub repository link, and an accessible Dark/Light theme toggle button with crisp icon state and `aria-pressed` / `aria-label` updates.
4. All 15 Dark and 15 Light UI tokens plus all 6 clock skin palettes in `website/styles.css` MUST match `docs/design/tokens.json` 1:1.

### FR-2: Hero Section & OS-Auto-Detected Primary Download CTA
1. The Hero section (`≥ 1024px` 2-column split; stacked on tablet/mobile) MUST present a clear plain-language headline, concise value proposition (free, open-source, ultra-lightweight desktop clock screensaver for Windows, macOS, and Linux), a live version status pill (e.g., `Latest Stable · v0.1.0`), a primary OS-auto-detected Download CTA button (`44px` height), and a secondary `Try Live Styles` / `All Downloads` action (`44px` height).
2. Automatic OS detection MUST inspect `navigator.userAgentData?.platform` (with fallback to `navigator.platform` / `navigator.userAgent`) to classify visitors into:
   - **Windows** → Primary CTA downloads `PlokPlok-<version>-windows-x64-setup.exe` (`Download for Windows`, helper note: `Windows 10 & 11 · Quick per-user installer`).
   - **macOS** → Primary CTA downloads `PlokPlok-<version>-macos-universal.dmg` (`Download for macOS`, helper note: `macOS 11+ · Apple Silicon & Intel Universal`).
   - **Linux** → Primary CTA downloads `PlokPlok-<version>-linux-x86_64.AppImage` (`Download for Linux`, helper note: `Universal AppImage · .deb package also available`).
   - **Mobile / Unknown** → Primary CTA smoothly scrolls to `#download` (`Choose Your Platform`, helper note: `Available for Windows, macOS, and Linux`).
3. The Hero MUST pair the messaging and CTA with a live, interactive mini-stage preview (or seamlessly connect to the interactive clock canvas) so visitors immediately experience PlokPlok's clock aesthetic above the fold.

### FR-3: Interactive Live 6-Skin Clock Showcase
1. The interactive showcase section (`#styles`) MUST render a real-time ticking clock stage supporting all 6 built-in PlokPlok skins in canonical order:
   1. `classic_dark` — **Classic Dark** (split-flap cards, condensed `Oswald-Bold` numerals, horizontal hinge seam, top-left `AM`/`PM` badge in 12h mode, 2.5D top/bottom fold motion).
   2. `light_edition` — **Light Edition** (crisp studio-white split-flap cards on soft gray canvas).
   3. `midnight_oled` — **Midnight OLED Minimal** (pure `#000000` canvas, borderless geometric `Inter-SemiBold` numerals).
   4. `warm_paper` — **Warm Paper** (soft editorial paper split-flap tiles and warm ink numerals).
   5. `retro_amber` — **Retro Amber Digital** (crisp inline SVG 7-segment chamfered digits with dim ghost segments and warm amber glow).
   6. `swiss_analog` — **Swiss Analog** (crisp inline SVG matte dial, 60-minute indices, bold baton hour markers, hour/minute hands, signature `#E11D48` Swiss red second hand, and subtle date window).
2. Visitors MUST be able to switch skins via a responsive `3 × 2` (desktop) / `2 × 3` (tablet) / `2 × 3` or single-column (`360px`) accessible selector (`role="tablist"` or `role="radiogroup"` with arrow-key navigation and `#F59E0B` active selection ring) AND toggle:
   - `12-Hour` / `24-Hour` segmented control
   - `Seconds` toggle
   - `Date` toggle
   - `Fullscreen Stage` toggle (uses browser Fullscreen API with graceful overlay fallback + `Esc` to exit)
3. Flip transitions MUST animate cleanly when digits change (280ms 2.5D fold on split-flap skins, 180ms calm crossfade on OLED/Retro, smooth ticking hands on Swiss Analog), and MUST automatically switch to instant updates when `prefers-reduced-motion: reduce` is active.
4. Timer updates MUST use lightweight whole-second/visibility-aware scheduling (pausing when `document.hidden` is true) so the website itself reflects PlokPlok's low-CPU philosophy.

### FR-4: Feature Highlights & Official Application Screenshots
1. A clean **Features** section (`#features`) MUST highlight PlokPlok's core user benefits in plain, jargon-free language: 6 curated styles, ultra-low battery/CPU usage, multi-monitor & portrait orientation support, OLED screen care (dimming + subtle pixel shift), live preview before saving, and 100% free & private (no ads, no accounts, no tracking).
2. A **Screenshots** section (`#screenshots`) MUST showcase the official deterministic previews from `P5-S2` (`gui-main.png`, `gui-skin-selector.png`, `fullscreen-preview.png`) inside clean framed cards with descriptive `alt` text and concise captions (Dark management window, Light theme & skin picker, Fullscreen & portrait monitor preview).

### FR-5: Complete Download Matrix & GitHub Releases Live Sync
1. The **Download** section (`#download`) MUST display a 3-column desktop (stacked mobile/tablet) OS card matrix covering all canonical `P5-S1` installers:
   - **Windows (x64):** Primary button `PlokPlok-<version>-windows-x64-setup.exe` (Windows 10 & 11, runs without administrator approval; best-effort Windows 7/8.1 support).
   - **macOS (Apple Silicon & Intel):** Primary button `PlokPlok-<version>-macos-universal.dmg` + Secondary button `PlokPlok-<version>-macos-universal.pkg` (macOS 11 Big Sur or later, installs both the settings app and Screen Saver).
   - **Linux (x86_64):** Primary button `PlokPlok-<version>-linux-x86_64.AppImage` + Secondary button `plokplok_<version>_amd64.deb` (Ubuntu 20.04+ and modern X11/Wayland desktops).
2. Below the OS matrix, a compact **Release Verification & Checksums** strip MUST link directly to `SHA256SUMS.txt`, the GitHub Release notes page, and all historical releases, plus offer a copyable verification command.
3. **Zero-Layout-Shift Live Sync Protocol:**
   - Page loads immediately with baked-in fallback version (`0.1.0`, synchronized via `release-meta.json` during Pages builds) so download links work instantaneously even with JavaScript disabled or offline.
   - `app.js` checks `sessionStorage` for a cached release payload (`< 10 minutes` old); if absent, fetches `https://api.github.com/repos/Keith-Poncardas/plokplok/releases/latest` with an `AbortController` timeout (`6000ms`).
   - On valid stable response (`200 OK`, `!data.prerelease`, valid SemVer `tag_name`), `app.js` resolves each canonical artifact's exact `browser_download_url` from `data.assets` (falling back to the tag's canonical release URL if a specific filename is absent), updates the version badge, release date, release-notes link, and all download hrefs/labels seamlessly with zero layout shift.
   - On `404` (pre-first-release), `403` (API rate limit), network error, or timeout, `app.js` keeps the baked-in fallback links intact and displays a calm, non-alarming status caption (`Showing v0.1.0 · View all releases on GitHub`) without error popups or broken buttons.

### FR-6: Plain-Language Install Guide, Unsigned Release Notice & Community Footer
1. The **Install Guide** section (`#install`) MUST provide tabbed/segmented platform steps (**Windows**, **macOS**, **Linux**) automatically pre-selected to the visitor's detected OS, written in clear non-technical steps (install → open PlokPlok → pick & preview a style → click **Save & Apply**).
2. A clearly styled **semantic warning alert** (amber border/tint + warning icon + high-contrast text, never a plain white box) MUST explain the unsigned open-source installer prompt clearly:
   - **Windows SmartScreen:** Click **More info** → **Run anyway** after verifying the file checksum.
   - **macOS Gatekeeper:** Right-click **PlokPlok** → **Open** (or allow in **System Settings → Privacy & Security**).
3. A subtle, tasteful **Open Source & Support** section / footer MUST include:
   - Links to GitHub Repository, Documentation (`README.md`), Contributing Guide (`CONTRIBUTING.md`), Issue Tracker, Releases, and Dual License (`MIT` / `Apache-2.0`).
   - Optional Ko-fi coffee support card/CTA linking to `https://ko-fi.com/dev_keith_io` styled in Horological Minimalism dark/amber tokens (matching `README.md` and `.agents/rules/packaging-and-brand-assets.md`).

### FR-7: GitHub Pages Deployment Workflow (`.github/workflows/pages.yml`)
1. `.github/workflows/pages.yml` MUST use strict LF line endings and declare least-privilege permissions (`contents: read`, `pages: write`, `id-token: write`) and concurrency (`group: "pages"`, `cancel-in-progress: false`).
2. Triggers MUST include:
   - `push` to `main` on path filters (`website/**`, `assets/icons/web/**`, `assets/brand/**`, `docs/media/**`, `Cargo.toml`, `.github/workflows/pages.yml`)
   - `release` with `types: [published]`
   - `workflow_dispatch`
3. When triggered by a pre-release (`github.event_name == 'release' && github.event.release.prerelease == true`), the workflow MUST skip deployment cleanly so pre-releases never overwrite the stable download site.
4. During the `build` job, the workflow MUST stage `website/` into a clean `_site/` artifact directory, query the GitHub API (using `${{ secrets.GITHUB_TOKEN }}`, ignoring failures gracefully when no stable release exists yet) to stamp the latest stable release metadata into `_site/release-meta.json` and update fallback version strings, and upload `_site/` via `actions/upload-pages-artifact@v3` for `actions/deploy-pages@v4`.

## 4. Data & Interface Contracts

### `website/release-meta.json` Schema
```json
{
  "version": "0.1.0",
  "tag": "v0.1.0",
  "publishedAt": null,
  "releaseUrl": "https://github.com/Keith-Poncardas/plokplok/releases",
  "repo": "Keith-Poncardas/plokplok",
  "artifacts": {
    "windowsExe": "PlokPlok-0.1.0-windows-x64-setup.exe",
    "macosDmg": "PlokPlok-0.1.0-macos-universal.dmg",
    "macosPkg": "PlokPlok-0.1.0-macos-universal.pkg",
    "linuxAppImage": "PlokPlok-0.1.0-linux-x86_64.AppImage",
    "linuxDeb": "plokplok_0.1.0_amd64.deb",
    "checksums": "SHA256SUMS.txt"
  }
}
```

### Canonical Download URL Contract
- **Live GitHub Release Asset URL (when API resolves asset):** `asset.browser_download_url`
- **Canonical Fallback Download URL:** `https://github.com/Keith-Poncardas/plokplok/releases/latest/download/<canonical-filename>`
- **Canonical Artifact Filenames (exact parity with `P5-S1`):**
  1. `PlokPlok-<version>-windows-x64-setup.exe`
  2. `PlokPlok-<version>-macos-universal.dmg`
  3. `PlokPlok-<version>-macos-universal.pkg`
  4. `PlokPlok-<version>-linux-x86_64.AppImage`
  5. `plokplok_<version>_amd64.deb`
  6. `SHA256SUMS.txt`

### Website Asset Directory Contract (`website/`)
```text
website/
├── .nojekyll
├── index.html
├── styles.css
├── app.js
├── release-meta.json
├── site.webmanifest
└── assets/
    ├── fonts/
    │   ├── Inter-SemiBold.ttf
    │   ├── OFL.txt
    │   └── Oswald-Bold.ttf
    ├── icons/
    │   ├── apple-touch-icon.png
    │   ├── favicon.ico
    │   ├── favicon.svg
    │   ├── icon-192.png
    │   ├── icon-512.png
    │   ├── og-image.png
    │   └── plokplok.svg
    └── media/
        ├── fullscreen-preview.png
        ├── gui-main.png
        ├── gui-skin-selector.png
        └── support-kofi.svg
```

## 5. Edge Cases, Error Handling & Security

- **JavaScript Disabled / Progressive Enhancement:** Static HTML ships with complete semantic content, baked-in fallback download links (`v0.1.0`), readable screenshots, and visible install instructions so the page remains usable even without JavaScript.
- **No Published GitHub Release Yet (`404`) or Rate-Limited (`403`):** `app.js` treats non-200 responses and network timeouts cleanly as fallback state—never displaying broken `undefined` strings, error modals, or disabled download buttons.
- **XSS / Untrusted API Payload Defense:** `app.js` MUST NEVER inject GitHub API response fields via `innerHTML`; use `textContent` and validate `browser_download_url` / `html_url` strictly against `https://github.com/Keith-Poncardas/plokplok/` before assigning `href`.
- **External Links Hardening:** All `target="_blank"` external links MUST carry `rel="noopener noreferrer"`.
- **Mobile Narrow Viewport (`360px`) & Touch Targets:** No horizontal overflow (`scrollWidth <= clientWidth`), single-line badges (`white-space: nowrap`), touch targets `≥ 44px`, and responsive wrapping on navigation/controls without accidental scrollbars.
- **Zero Technical Jargon in Everyday Copy:** User-facing sections (Hero, Styles, Features, Screenshots, Download, Install) MUST NOT expose internal Rust/OS terms (`tiny-skia`, `winit`, `softbuffer`, `objc2`, `HWND`, `SPI_SETSCREENSAVEACTIVE`, `config.toml`, `TOML`, `NSIS`). Contributor/architecture details are linked cleanly via `GitHub` and `README.md`.
- **Reduced Motion & Battery Friendliness:** Honor `@media (prefers-reduced-motion: reduce)` in CSS and JS; pause live preview tick timers when `document.hidden === true` and resume immediately on `visibilitychange`.
- **No External CDN Tracking / Privacy:** Zero Google Fonts, zero analytics scripts, zero third-party CDNs—100% self-hosted assets inside `website/`.

## 6. Acceptance Criteria

- [ ] `website/` contains complete, zero-framework static files (`index.html`, `styles.css`, `app.js`, `release-meta.json`, `site.webmanifest`, `.nojekyll`, and synced `assets/` icons, fonts, and media) with zero external JS/CSS framework or CDN dependencies.
- [ ] All 15 Dark UI tokens, 15 Light UI tokens, and all 6 clock skin palettes in `website/styles.css` match `docs/design/tokens.json` 1:1, verified automatically by `crates/plokplok-core/tests/website_contract.rs`.
- [ ] The interactive live clock showcase accurately renders and animates all 6 built-in skins (`Classic Dark`, `Light Edition`, `Midnight OLED Minimal`, `Warm Paper`, `Retro Amber Digital`, `Swiss Analog`) with working 12h/24h, Seconds, Date, and Fullscreen controls, keyboard navigation, and `prefers-reduced-motion` support.
- [ ] OS auto-detection adapts the hero primary Download CTA and default Install Guide tab across Windows, macOS, and Linux (with graceful fallback on mobile/unknown agents), while the full 3-OS download matrix exposes all 5 canonical `P5-S1` installers and `SHA256SUMS.txt`.
- [ ] Client-side GitHub Releases API sync (`https://api.github.com/repos/Keith-Poncardas/plokplok/releases/latest`) updates version and asset URLs seamlessly with zero layout shift, validates URLs against `https://github.com/Keith-Poncardas/plokplok/`, caches cleanly in `sessionStorage`, and falls back gracefully offline or on `404`/`403`.
- [ ] Plain-language installation steps include a semantic amber warning alert for unsigned Windows SmartScreen and macOS Gatekeeper prompts, and user-facing copy contains zero technical jargon.
- [ ] Official PlokPlok branding/favicons, screenshots (`gui-main.png`, `gui-skin-selector.png`, `fullscreen-preview.png`), Ko-fi support link (`https://ko-fi.com/dev_keith_io`), and all GitHub/README/Contributing/License links resolve cleanly with zero broken relative assets.
- [ ] Visual and responsive verification confirms clean rendering across mobile (`360px`), tablet (`768px`), and desktop (`1280px+`) viewports in both Dark and Light themes with zero console errors and zero horizontal overflow.
- [ ] `.github/workflows/pages.yml` validates structurally with strict LF line endings, least-privilege permissions, pre-release exclusion, release metadata refresh, and official GitHub Pages deployment actions.
- [ ] `atool verify P5-S3 --json` passes cleanly (`cargo fmt`, `cargo clippy -D warnings`, `cargo check`, `cargo test --workspace`, `cargo build --workspace`).

## 7. Open Questions & Ambiguities

None — all ambiguities resolved.
