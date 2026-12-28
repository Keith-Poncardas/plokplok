//! Integration tests verifying 1:1 parity between `plokplok-core` skin/motion tokens and
//! `docs/design/tokens.json`, plus end-to-end atomic `config.toml` persistence.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use plokplok_core::{
    ALL_SKINS, AppConfig, CROSSFADE_MS, ConfigLoadStatus, FLIP_HALF_MS, FLIP_TOTAL_MS, MonitorMode,
    RgbColor, SkinId, TimeFormat, TransitionMode, load_config_from_path, reset_config_at_path,
    save_config_to_path,
};

static INTEG_DIR_SEQ: AtomicU64 = AtomicU64::new(0);

fn tokens_json_text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("docs")
        .join("design")
        .join("tokens.json");
    fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()))
}

/// Extracts the `{ ... }` substring for a named JSON object key inside `source`.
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

/// Extracts a string value for `"key": "value"` inside a flat JSON object block.
fn extract_string_field(block: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let key_pos = block.find(&needle)?;
    let rest = block[key_pos + needle.len()..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// Extracts a `u32` number value for `"key": 123` inside a flat JSON object block.
fn extract_u32_field(block: &str, key: &str) -> u32 {
    let needle = format!("\"{key}\"");
    let key_pos = block
        .find(&needle)
        .unwrap_or_else(|| panic!("missing numeric key \"{key}\""));
    let rest = block[key_pos + needle.len()..].trim_start();
    let rest = rest
        .strip_prefix(':')
        .unwrap_or_else(|| panic!("missing ':' after \"{key}\""))
        .trim_start();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits
        .parse::<u32>()
        .unwrap_or_else(|err| panic!("invalid u32 for \"{key}\" ({digits:?}): {err}"))
}

fn assert_optional_color_matches(
    skin_slug: &str,
    field: &str,
    actual: Option<RgbColor>,
    token_value: Option<String>,
) {
    match token_value.as_deref() {
        None | Some("transparent") => assert_eq!(
            actual, None,
            "skin '{skin_slug}' field '{field}' expected None (transparent/absent)"
        ),
        Some(hex) => {
            let color = actual.unwrap_or_else(|| {
                panic!("skin '{skin_slug}' field '{field}' expected {hex}, found None")
            });
            assert_eq!(
                color.to_hex_string(),
                hex,
                "skin '{skin_slug}' field '{field}' mismatch"
            );
        }
    }
}

#[test]
fn skin_catalog_matches_design_tokens_json_verbatim() {
    let raw = tokens_json_text();
    let skins_block = extract_object_block(&raw, "skins");

    assert_eq!(ALL_SKINS.len(), 6);

    for meta in &ALL_SKINS {
        let block = extract_object_block(skins_block, meta.slug);

        let token_name = extract_string_field(block, "name")
            .unwrap_or_else(|| panic!("missing name for skin '{}'", meta.slug));
        assert_eq!(meta.display_name, token_name);

        let token_canvas = extract_string_field(block, "canvas")
            .unwrap_or_else(|| panic!("missing canvas for skin '{}'", meta.slug));
        assert_eq!(meta.palette.canvas.to_hex_string(), token_canvas);

        assert_optional_color_matches(
            meta.slug,
            "tileTop",
            meta.palette.tile_top,
            extract_string_field(block, "tileTop"),
        );
        assert_optional_color_matches(
            meta.slug,
            "tileBottom",
            meta.palette.tile_bottom,
            extract_string_field(block, "tileBottom"),
        );

        let flat_or_dial =
            extract_string_field(block, "tileFlat").or_else(|| extract_string_field(block, "dial"));
        assert_optional_color_matches(
            meta.slug,
            "tileFlat/dial",
            meta.palette.tile_flat,
            flat_or_dial,
        );

        assert_optional_color_matches(
            meta.slug,
            "hinge",
            meta.palette.hinge,
            extract_string_field(block, "hinge"),
        );
        assert_optional_color_matches(
            meta.slug,
            "border",
            meta.palette.border,
            extract_string_field(block, "border"),
        );

        let primary_token = extract_string_field(block, "digit")
            .or_else(|| extract_string_field(block, "hands"))
            .unwrap_or_else(|| panic!("missing digit/hands for skin '{}'", meta.slug));
        assert_eq!(meta.palette.primary.to_hex_string(), primary_token);

        let secondary_token = extract_string_field(block, "secondary")
            .unwrap_or_else(|| panic!("missing secondary for skin '{}'", meta.slug));
        assert_eq!(meta.palette.secondary.to_hex_string(), secondary_token);

        let accent_token = extract_string_field(block, "glow")
            .or_else(|| extract_string_field(block, "secondHand"));
        assert_optional_color_matches(
            meta.slug,
            "glow/secondHand",
            meta.palette.accent,
            accent_token,
        );

        assert_optional_color_matches(
            meta.slug,
            "ghostSegment",
            meta.palette.ghost_segment,
            extract_string_field(block, "ghostSegment"),
        );
    }
}

#[test]
fn motion_constants_match_design_tokens_json() {
    let raw = tokens_json_text();
    let motion = extract_object_block(&raw, "motion");

    assert_eq!(FLIP_TOTAL_MS, extract_u32_field(motion, "flipTotalMs"));
    assert_eq!(FLIP_HALF_MS, extract_u32_field(motion, "flipHalfMs"));
    assert_eq!(CROSSFADE_MS, extract_u32_field(motion, "crossfadeMs"));
    assert_eq!(TransitionMode::Flip.duration_ms(), FLIP_TOTAL_MS);
    assert_eq!(TransitionMode::Fade.duration_ms(), CROSSFADE_MS);
    assert_eq!(TransitionMode::Instant.duration_ms(), 0);
}

#[test]
fn end_to_end_atomic_config_round_trip_and_reset() {
    let seq = INTEG_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir: PathBuf =
        std::env::temp_dir().join(format!("plokplok-core-integ-{}-{seq}", std::process::id()));
    let config_path = dir.join("PlokPlok").join("config.toml");

    let cfg = AppConfig {
        skin_id: SkinId::MidnightOled,
        time_format: TimeFormat::Hour24,
        show_seconds: true,
        show_date: true,
        scale: 85,
        brightness: 45,
        transition_mode: TransitionMode::Fade,
        monitor_mode: MonitorMode::PrimaryOnly,
        oled_pixel_shift: true,
    };

    save_config_to_path(&config_path, &cfg).expect("atomic save");
    let loaded = load_config_from_path(&config_path);
    assert_eq!(loaded.status, ConfigLoadStatus::Loaded);
    assert_eq!(loaded.config, cfg);

    let reset = reset_config_at_path(&config_path).expect("atomic reset");
    assert_eq!(reset, AppConfig::default());
    assert_eq!(
        load_config_from_path(&config_path).config,
        AppConfig::default()
    );

    let _ = fs::remove_dir_all(&dir);
}
