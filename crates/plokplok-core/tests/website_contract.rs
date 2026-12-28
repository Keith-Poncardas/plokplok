//! Contract, token-parity, asset-parity, copy-hygiene, and GitHub Pages workflow tests
//! for the dedicated static download website (`website/`).

use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .expect("plokplok-core lives under <repo>/crates/plokplok-core")
        .to_path_buf()
}

fn read_repo_text(rel: &str) -> String {
    let path = repo_root().join(rel);
    fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read '{}': {err}", path.display()))
}

fn read_repo_bytes(rel: &str) -> Vec<u8> {
    let path = repo_root().join(rel);
    fs::read(&path).unwrap_or_else(|err| panic!("failed to read bytes '{}': {err}", path.display()))
}

fn extract_object_block<'a>(source: &'a str, key: &str) -> &'a str {
    let needle = format!("\"{key}\"");
    let key_pos = source
        .find(&needle)
        .unwrap_or_else(|| panic!("missing JSON key \"{key}\""));
    let after_key = &source[key_pos + needle.len()..];
    let open_rel = after_key
        .find('{')
        .unwrap_or_else(|| panic!("missing opening '{{' for \"{key}\""));
    let start = key_pos + needle.len() + open_rel;

    let bytes = source.as_bytes();
    let mut depth = 0_usize;
    let mut in_string = false;
    let mut escape = false;

    for (offset, &b) in bytes[start..].iter().enumerate() {
        if in_string {
            if escape {
                escape = false;
            } else if b == b'\\' {
                escape = true;
            } else if b == b'"' {
                in_string = false;
            }
            continue;
        }
        match b {
            b'"' => in_string = true,
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return &source[start..=start + offset];
                }
            }
            _ => {}
        }
    }

    panic!("unterminated JSON object for \"{key}\"");
}

fn extract_string_field(block: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let key_pos = block.find(&needle)?;
    let rest = block[key_pos + needle.len()..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn extract_css_block<'a>(css: &'a str, selector: &str) -> &'a str {
    let start_sel = css
        .find(selector)
        .unwrap_or_else(|| panic!("missing CSS selector '{selector}'"));
    let after_sel = &css[start_sel + selector.len()..];
    let open_rel = after_sel
        .find('{')
        .unwrap_or_else(|| panic!("missing '{{' after CSS selector '{selector}'"));
    let start = start_sel + selector.len() + open_rel;
    let end_rel = css[start..]
        .find('}')
        .unwrap_or_else(|| panic!("missing '}}' for CSS selector '{selector}'"));
    &css[start..=start + end_rel]
}

fn assert_css_var(block: &str, var_name: &str, expected_value: &str) {
    let expected = format!("{var_name}: {expected_value};");
    assert!(
        block.contains(&expected),
        "expected CSS declaration '{expected}' inside block"
    );
}

#[test]
fn website_files_exist_and_have_no_external_cdns() {
    let root = repo_root();
    assert!(
        root.join("website/.nojekyll").is_file(),
        "website/.nojekyll must exist"
    );

    for rel in [
        "website/index.html",
        "website/styles.css",
        "website/app.js",
        "website/release-meta.json",
        "website/site.webmanifest",
    ] {
        let content = read_repo_text(rel);
        assert!(!content.trim().is_empty(), "'{rel}' must not be empty");
    }

    let html = read_repo_text("website/index.html");
    let css = read_repo_text("website/styles.css");
    let js = read_repo_text("website/app.js");

    for forbidden_cdn in [
        "fonts.googleapis.com",
        "fonts.gstatic.com",
        "cdn.jsdelivr.net",
        "unpkg.com",
        "cdnjs.cloudflare.com",
        "cdn.tailwindcss.com",
        "googletagmanager.com",
        "google-analytics.com",
    ] {
        assert!(
            !html.contains(forbidden_cdn)
                && !css.contains(forbidden_cdn)
                && !js.contains(forbidden_cdn),
            "website must not load external CDN or tracker '{forbidden_cdn}'"
        );
    }

    assert!(
        !js.contains("innerHTML"),
        "website/app.js must not use innerHTML (XSS defense)"
    );
}

#[test]
fn website_css_tokens_match_design_tokens_json() {
    let tokens = read_repo_text("docs/design/tokens.json");
    let css = read_repo_text("website/styles.css");

    let ui_block = extract_object_block(&tokens, "ui");
    let dark_json = extract_object_block(ui_block, "dark");
    let light_json = extract_object_block(ui_block, "light");

    let dark_css = extract_css_block(&css, "[data-theme=\"dark\"]");
    let light_css = extract_css_block(&css, "[data-theme=\"light\"]");

    for (theme_name, json_block, css_block) in [
        ("dark", dark_json, dark_css),
        ("light", light_json, light_css),
    ] {
        let surface = extract_object_block(json_block, "surface");
        let border = extract_object_block(json_block, "border");
        let text = extract_object_block(json_block, "text");
        let accent = extract_object_block(json_block, "accent");
        let action = extract_object_block(json_block, "action");
        let status = extract_object_block(json_block, "status");

        let pairs = [
            (
                "--surface-canvas",
                extract_string_field(surface, "canvas").unwrap(),
            ),
            (
                "--surface-card",
                extract_string_field(surface, "card").unwrap(),
            ),
            (
                "--surface-elevated",
                extract_string_field(surface, "elevated").unwrap(),
            ),
            (
                "--border-subtle",
                extract_string_field(border, "subtle").unwrap(),
            ),
            (
                "--border-strong",
                extract_string_field(border, "strong").unwrap(),
            ),
            (
                "--text-primary",
                extract_string_field(text, "primary").unwrap(),
            ),
            (
                "--text-secondary",
                extract_string_field(text, "secondary").unwrap(),
            ),
            ("--text-muted", extract_string_field(text, "muted").unwrap()),
            (
                "--accent-primary",
                extract_string_field(accent, "primary").unwrap(),
            ),
            (
                "--accent-primary-fg",
                extract_string_field(accent, "primaryFg").unwrap(),
            ),
            (
                "--action-primary-bg",
                extract_string_field(action, "primaryBg").unwrap(),
            ),
            (
                "--action-primary-fg",
                extract_string_field(action, "primaryFg").unwrap(),
            ),
            (
                "--status-success",
                extract_string_field(status, "success").unwrap(),
            ),
            (
                "--status-warning",
                extract_string_field(status, "warning").unwrap(),
            ),
            (
                "--status-danger",
                extract_string_field(status, "danger").unwrap(),
            ),
        ];

        for (var_name, expected) in pairs {
            assert_css_var(css_block, var_name, &expected);
        }
        assert!(
            !theme_name.is_empty(),
            "validated all 15 UI tokens for {theme_name}"
        );
    }

    // Verify all 6 skin palettes match docs/design/tokens.json verbatim.
    let skins = extract_object_block(&tokens, "skins");
    let classic = extract_object_block(skins, "classic_dark");
    assert_css_var(
        dark_css,
        "--skin-classic-dark-canvas",
        &extract_string_field(classic, "canvas").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-classic-dark-tile-top",
        &extract_string_field(classic, "tileTop").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-classic-dark-tile-bottom",
        &extract_string_field(classic, "tileBottom").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-classic-dark-tile-flat",
        &extract_string_field(classic, "tileFlat").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-classic-dark-hinge",
        &extract_string_field(classic, "hinge").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-classic-dark-border",
        &extract_string_field(classic, "border").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-classic-dark-digit",
        &extract_string_field(classic, "digit").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-classic-dark-secondary",
        &extract_string_field(classic, "secondary").unwrap(),
    );

    let light_ed = extract_object_block(skins, "light_edition");
    assert_css_var(
        dark_css,
        "--skin-light-edition-canvas",
        &extract_string_field(light_ed, "canvas").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-light-edition-tile-top",
        &extract_string_field(light_ed, "tileTop").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-light-edition-tile-bottom",
        &extract_string_field(light_ed, "tileBottom").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-light-edition-tile-flat",
        &extract_string_field(light_ed, "tileFlat").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-light-edition-hinge",
        &extract_string_field(light_ed, "hinge").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-light-edition-border",
        &extract_string_field(light_ed, "border").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-light-edition-digit",
        &extract_string_field(light_ed, "digit").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-light-edition-secondary",
        &extract_string_field(light_ed, "secondary").unwrap(),
    );

    let oled = extract_object_block(skins, "midnight_oled");
    assert_css_var(
        dark_css,
        "--skin-midnight-oled-canvas",
        &extract_string_field(oled, "canvas").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-midnight-oled-digit",
        &extract_string_field(oled, "digit").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-midnight-oled-secondary",
        &extract_string_field(oled, "secondary").unwrap(),
    );

    let paper = extract_object_block(skins, "warm_paper");
    assert_css_var(
        dark_css,
        "--skin-warm-paper-canvas",
        &extract_string_field(paper, "canvas").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-warm-paper-tile-top",
        &extract_string_field(paper, "tileTop").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-warm-paper-tile-bottom",
        &extract_string_field(paper, "tileBottom").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-warm-paper-tile-flat",
        &extract_string_field(paper, "tileFlat").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-warm-paper-hinge",
        &extract_string_field(paper, "hinge").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-warm-paper-border",
        &extract_string_field(paper, "border").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-warm-paper-digit",
        &extract_string_field(paper, "digit").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-warm-paper-secondary",
        &extract_string_field(paper, "secondary").unwrap(),
    );

    let amber = extract_object_block(skins, "retro_amber");
    assert_css_var(
        dark_css,
        "--skin-retro-amber-canvas",
        &extract_string_field(amber, "canvas").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-retro-amber-tile-flat",
        &extract_string_field(amber, "tileFlat").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-retro-amber-ghost",
        &extract_string_field(amber, "ghostSegment").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-retro-amber-border",
        &extract_string_field(amber, "border").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-retro-amber-digit",
        &extract_string_field(amber, "digit").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-retro-amber-glow",
        &extract_string_field(amber, "glow").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-retro-amber-secondary",
        &extract_string_field(amber, "secondary").unwrap(),
    );

    let swiss = extract_object_block(skins, "swiss_analog");
    assert_css_var(
        dark_css,
        "--skin-swiss-analog-canvas",
        &extract_string_field(swiss, "canvas").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-swiss-analog-dial",
        &extract_string_field(swiss, "dial").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-swiss-analog-border",
        &extract_string_field(swiss, "border").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-swiss-analog-hands",
        &extract_string_field(swiss, "hands").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-swiss-analog-second-hand",
        &extract_string_field(swiss, "secondHand").unwrap(),
    );
    assert_css_var(
        dark_css,
        "--skin-swiss-analog-secondary",
        &extract_string_field(swiss, "secondary").unwrap(),
    );
}

#[test]
fn website_assets_match_canonical_sources_and_links_resolve() {
    let mirrors = [
        (
            "assets/icons/web/apple-touch-icon.png",
            "website/assets/icons/apple-touch-icon.png",
        ),
        (
            "assets/icons/web/favicon.ico",
            "website/assets/icons/favicon.ico",
        ),
        (
            "assets/icons/web/favicon.svg",
            "website/assets/icons/favicon.svg",
        ),
        (
            "assets/icons/web/icon-192.png",
            "website/assets/icons/icon-192.png",
        ),
        (
            "assets/icons/web/icon-512.png",
            "website/assets/icons/icon-512.png",
        ),
        (
            "assets/icons/web/og-image.png",
            "website/assets/icons/og-image.png",
        ),
        (
            "assets/brand/plokplok.svg",
            "website/assets/icons/plokplok.svg",
        ),
        (
            "assets/fonts/Inter-SemiBold.ttf",
            "website/assets/fonts/Inter-SemiBold.ttf",
        ),
        (
            "assets/fonts/Oswald-Bold.ttf",
            "website/assets/fonts/Oswald-Bold.ttf",
        ),
        ("assets/fonts/OFL.txt", "website/assets/fonts/OFL.txt"),
        (
            "docs/media/gui-main.png",
            "website/assets/media/gui-main.png",
        ),
        (
            "docs/media/gui-skin-selector.png",
            "website/assets/media/gui-skin-selector.png",
        ),
        (
            "docs/media/fullscreen-preview.png",
            "website/assets/media/fullscreen-preview.png",
        ),
        (
            "docs/media/support-kofi.svg",
            "website/assets/media/support-kofi.svg",
        ),
    ];

    for (src, dst) in mirrors {
        let src_bytes = read_repo_bytes(src);
        let dst_bytes = read_repo_bytes(dst);
        assert_eq!(
            src_bytes, dst_bytes,
            "website asset '{dst}' has drifted from canonical source '{src}'"
        );
    }

    // Verify all local href/src references in website/index.html resolve inside website/.
    let website_dir = repo_root().join("website");
    let html = read_repo_text("website/index.html");
    for attr in ["href=\"", "src=\""] {
        let mut rest = html.as_str();
        while let Some(pos) = rest.find(attr) {
            let after = &rest[pos + attr.len()..];
            let end = after.find('"').expect("unterminated HTML attribute");
            let target = &after[..end];
            rest = &after[end + 1..];

            if target.is_empty()
                || target.starts_with('#')
                || target.starts_with("http://")
                || target.starts_with("https://")
                || target.starts_with("mailto:")
            {
                continue;
            }
            assert!(
                website_dir.join(target).is_file(),
                "website/index.html references missing relative file: {target}"
            );
        }
    }

    // Verify site.webmanifest icon paths resolve inside website/.
    let manifest = read_repo_text("website/site.webmanifest");
    for expected in [
        "assets/icons/icon-192.png",
        "assets/icons/icon-512.png",
        "assets/icons/favicon.svg",
    ] {
        assert!(
            manifest.contains(expected),
            "site.webmanifest missing '{expected}'"
        );
        assert!(website_dir.join(expected).is_file());
    }
}

#[test]
fn website_release_contract_links_and_plain_copy_are_valid() {
    let cargo = read_repo_text("Cargo.toml");
    let version = cargo
        .lines()
        .find_map(|line| {
            line.trim()
                .strip_prefix("version = \"")
                .and_then(|s| s.strip_suffix('"'))
        })
        .expect("workspace version in Cargo.toml");

    let html = read_repo_text("website/index.html");
    let js = read_repo_text("website/app.js");
    let meta = read_repo_text("website/release-meta.json");

    // Canonical artifact parity with P5-S1 across index.html and release-meta.json
    let canonical = [
        format!("PlokPlok-{version}-windows-x64-setup.exe"),
        format!("PlokPlok-{version}-macos-universal.dmg"),
        format!("PlokPlok-{version}-macos-universal.pkg"),
        format!("PlokPlok-{version}-linux-x86_64.AppImage"),
        format!("plokplok_{version}_amd64.deb"),
        "SHA256SUMS.txt".to_string(),
    ];

    for file in &canonical {
        assert!(
            html.contains(file),
            "website/index.html missing canonical release artifact '{file}'"
        );
        assert!(
            meta.contains(file),
            "website/release-meta.json missing canonical release artifact '{file}'"
        );
    }

    // All 6 built-in skins present in showcase selector
    for skin_id in [
        "classic_dark",
        "light_edition",
        "midnight_oled",
        "warm_paper",
        "retro_amber",
        "swiss_analog",
    ] {
        assert!(
            html.contains(&format!("data-skin-option=\"{skin_id}\"")),
            "website/index.html missing skin selector option '{skin_id}'"
        );
    }

    // Required community, release, and Ko-fi URLs
    for required_url in [
        "https://keith-poncardas.github.io/plokplok",
        "https://github.com/Keith-Poncardas/plokplok",
        "https://github.com/Keith-Poncardas/plokplok/releases",
        "https://github.com/Keith-Poncardas/plokplok/blob/main/CONTRIBUTING.md",
        "https://github.com/Keith-Poncardas/plokplok/blob/main/LICENSE-MIT",
        "https://github.com/Keith-Poncardas/plokplok/blob/main/LICENSE-APACHE",
        "https://ko-fi.com/dev_keith_io",
    ] {
        assert!(
            html.contains(required_url),
            "website/index.html missing required URL '{required_url}'"
        );
    }

    // Unsigned SmartScreen & Gatekeeper semantic alert copy
    assert!(html.contains("alert-warning"));
    assert!(html.contains("Windows SmartScreen"));
    assert!(html.contains("macOS Gatekeeper"));
    assert!(
        html.contains("class=\"icon-btn icon-btn-coffee\""),
        "website/index.html top navbar must include the Ko-fi coffee icon button"
    );

    // GitHub Releases API sync & URL prefix hardening in app.js
    assert!(js.contains("https://api.github.com/repos/"));
    assert!(js.contains("/releases/latest"));
    assert!(js.contains("isTrustedGithubUrl"));
    assert!(js.contains("sessionStorage"));

    // Every target="_blank" link must include rel="noopener noreferrer"
    let mut rest = html.as_str();
    while let Some(pos) = rest.find("target=\"_blank\"") {
        let tag_end = rest[pos..].find('>').expect("unclosed anchor tag");
        let snippet = &rest[pos..pos + tag_end];
        assert!(
            snippet.contains("rel=\"noopener noreferrer\""),
            "target=\"_blank\" link missing rel=\"noopener noreferrer\": {snippet}"
        );
        rest = &rest[pos + tag_end + 1..];
    }

    // Zero internal Rust/OS technical jargon in user-facing website HTML
    let lower_html = html.to_ascii_lowercase();
    for jargon in [
        "tiny-skia",
        "softbuffer",
        "winit",
        "objc2",
        "hwnd",
        "spi_setscreensaveactive",
        "config.toml",
        "cdylib",
        "xscreensaver",
        "swayidle",
        "hypridle",
    ] {
        assert!(
            !lower_html.contains(jargon),
            "website/index.html must not leak technical jargon '{jargon}'"
        );
    }
}

#[test]
fn pages_workflow_enforces_hygiene_permissions_and_release_sync() {
    let wf = read_repo_text(".github/workflows/pages.yml");
    assert!(
        !wf.contains('\r'),
        ".github/workflows/pages.yml must use strict LF line endings"
    );
    for (idx, line) in wf.lines().enumerate() {
        assert!(
            !line.contains('\t'),
            ".github/workflows/pages.yml line {} contains a tab character",
            idx + 1
        );
    }

    for required in [
        "branches:\n      - main",
        "release:\n    types:\n      - published",
        "workflow_dispatch:",
        "contents: read",
        "pages: write",
        "id-token: write",
        "group: pages",
        "github.event.release.prerelease == false",
        "actions/configure-pages@v5",
        "actions/upload-pages-artifact@v3",
        "actions/deploy-pages@v4",
        "PlokPlok-\" + $version + \"-windows-x64-setup.exe",
        "PlokPlok-\" + $version + \"-macos-universal.dmg",
        "PlokPlok-\" + $version + \"-macos-universal.pkg",
        "PlokPlok-\" + $version + \"-linux-x86_64.AppImage",
        "plokplok_\" + $version + \"_amd64.deb",
        "SHA256SUMS.txt",
    ] {
        assert!(
            wf.contains(required),
            ".github/workflows/pages.yml missing required directive: {required}"
        );
    }
}
