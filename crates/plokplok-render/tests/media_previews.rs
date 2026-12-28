//! Automated verification of official `docs/media/` PNG showcases and the 16-section `README.md`.

use std::fs;
use std::path::{Path, PathBuf};

use plokplok_core::{AppConfig, ClockDateTime, ClockSnapshot, SkinId, TimeFormat, Weekday};
use plokplok_render::showcase::{EXPECTED_MEDIA_ASSETS, render_showcase_png};
use plokplok_render::{ClockRenderer, RenderFrame, RenderSurface};

const PNG_SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .expect("plokplok-render lives under <repo>/crates/plokplok-render")
        .to_path_buf()
}

fn parse_png_ihdr_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || bytes[..8] != PNG_SIGNATURE || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    Some((w, h))
}

#[test]
fn all_eleven_media_previews_exist_with_valid_png_headers_and_dimensions() {
    assert_eq!(
        EXPECTED_MEDIA_ASSETS.len(),
        11,
        "expected exactly 11 official showcase PNGs"
    );

    let media_dir = repo_root().join("docs").join("media");
    for spec in EXPECTED_MEDIA_ASSETS {
        let path = media_dir.join(spec.rel_path);
        let bytes = fs::read(&path)
            .unwrap_or_else(|err| panic!("missing media showcase '{}': {err}", path.display()));
        assert!(
            bytes.len() > 10_000,
            "media showcase '{}' appears unexpectedly small ({} bytes)",
            spec.rel_path,
            bytes.len()
        );
        let (w, h) = parse_png_ihdr_dimensions(&bytes)
            .unwrap_or_else(|| panic!("'{}' is not a valid PNG with IHDR header", spec.rel_path));
        assert_eq!(
            (w, h),
            (spec.width, spec.height),
            "media showcase '{}' dimensions mismatch",
            spec.rel_path
        );
    }
}

#[test]
fn generated_media_assets_match_deterministic_in_memory_renders() {
    let media_dir = repo_root().join("docs").join("media");
    for spec in EXPECTED_MEDIA_ASSETS {
        let on_disk = fs::read(media_dir.join(spec.rel_path))
            .unwrap_or_else(|err| panic!("failed reading '{}': {err}", spec.rel_path));
        let regenerated = render_showcase_png(spec.rel_path)
            .unwrap_or_else(|err| panic!("failed rendering '{}': {err}", spec.rel_path));
        assert_eq!(
            on_disk, regenerated,
            "docs/media/{} drifted from deterministic showcase renderer; re-run `cargo run -p plokplok-render --example generate_media_previews`",
            spec.rel_path
        );
    }
}

#[test]
fn midnight_oled_preview_preserves_pure_black_background() {
    let dt = ClockDateTime::new(2026, 12, 28, Weekday::Mon, 10, 9, 36, 0);
    let cfg = AppConfig {
        skin_id: SkinId::MidnightOled,
        time_format: TimeFormat::Hour24,
        show_seconds: false,
        show_date: true,
        scale: 100,
        brightness: 100,
        ..AppConfig::default()
    };
    let snap = ClockSnapshot::from_datetime(dt, &cfg);
    let frame = RenderFrame::static_frame(snap, cfg);
    let mut surface = RenderSurface::new(1280, 720).expect("allocate surface");
    ClockRenderer::render(&mut surface, &frame).expect("render MidnightOled");

    let mut rgba = vec![0_u8; 1280 * 720 * 4];
    surface.copy_rgba8(&mut rgba).expect("copy rgba8");
    let sample_coords = [(0, 0), (1279, 0), (0, 719), (1279, 719), (40, 40)];
    for (x, y) in sample_coords {
        let idx = ((y * 1280 + x) * 4) as usize;
        assert_eq!(
            &rgba[idx..idx + 3],
            &[0, 0, 0],
            "Midnight OLED corner pixel ({x}, {y}) must remain strictly #000000"
        );
    }
}

#[test]
fn readme_contains_all_sixteen_required_sections() {
    let readme = fs::read_to_string(repo_root().join("README.md")).expect("read README.md");

    let required_headings = [
        "## Overview",
        "## Features",
        "## Application Mockups & Screenshots",
        "## Clock Variant Previews",
        "## Tech Stack & Architecture",
        "## Project Structure",
        "## Installation",
        "## Usage & Configuration",
        "## Development Setup",
        "## Building from Source",
        "## Testing",
        "## Contributing",
        "## Git & Pull Request Workflow",
        "## Releases & Versioning",
        "## OS Compatibility",
        "## License",
    ];

    let mut last_pos = 0_usize;
    for heading in required_headings {
        let pos = readme
            .find(heading)
            .unwrap_or_else(|| panic!("README.md is missing required section '{heading}'"));
        assert!(
            pos >= last_pos,
            "README.md section '{heading}' appears out of expected order"
        );
        last_pos = pos;
    }
}

/// Extracts relative link/image paths from Markdown `[text](target)` and HTML `src="..."`/`href="..."`
/// outside fenced code blocks.
fn extract_relative_targets(markdown: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let mut in_fence = false;

    for line in markdown.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }

        // Markdown links/images: ](target)
        let bytes = line.as_bytes();
        let mut i = 0;
        while i + 1 < bytes.len() {
            if bytes[i] == b']' && bytes[i + 1] == b'(' {
                let start = i + 2;
                if let Some(rel_end) = line[start..].find(')') {
                    let raw = line[start..start + rel_end].trim();
                    let target = raw.split_whitespace().next().unwrap_or("");
                    push_if_relative(&mut targets, target);
                    i = start + rel_end + 1;
                    continue;
                }
            }
            i += 1;
        }

        // HTML src="..." and href="..."
        for attr in ["src=\"", "href=\""] {
            let mut search_from = 0;
            while let Some(offset) = line[search_from..].find(attr) {
                let val_start = search_from + offset + attr.len();
                if let Some(end_rel) = line[val_start..].find('"') {
                    let target = line[val_start..val_start + end_rel].trim();
                    push_if_relative(&mut targets, target);
                    search_from = val_start + end_rel + 1;
                } else {
                    break;
                }
            }
        }
    }

    targets
}

fn push_if_relative(out: &mut Vec<String>, raw: &str) {
    if raw.is_empty()
        || raw.starts_with('#')
        || raw.starts_with("http://")
        || raw.starts_with("https://")
        || raw.starts_with("mailto:")
    {
        return;
    }
    let clean = raw.split('#').next().unwrap_or("").trim();
    if !clean.is_empty() {
        out.push(clean.to_owned());
    }
}

#[test]
fn readme_relative_links_and_images_resolve_cleanly() {
    let root = repo_root();
    let readme = fs::read_to_string(root.join("README.md")).expect("read README.md");
    let targets = extract_relative_targets(&readme);

    assert!(
        !targets.is_empty(),
        "expected README.md to contain relative media and documentation links"
    );

    for target in &targets {
        let resolved = root.join(target);
        assert!(
            resolved.exists(),
            "broken relative link/image in README.md: '{target}' (resolved '{}')",
            resolved.display()
        );
    }

    // Ensure every single one of the 11 official media assets is embedded in README.md.
    for spec in EXPECTED_MEDIA_ASSETS {
        let expected_rel = format!("docs/media/{}", spec.rel_path);
        assert!(
            targets.iter().any(|t| t == &expected_rel),
            "README.md must embed official visual showcase '{expected_rel}'"
        );
    }
}
