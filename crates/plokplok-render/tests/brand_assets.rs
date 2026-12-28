//! Automated verification suite validating all official PlokPlok brand and multi-OS icon assets.

use std::fs;
use std::path::{Path, PathBuf};

use plokplok_render::brand::{
    OpticalTier, encode_bmp_24, encode_icns, encode_ico, render_app_icon, render_nsis_header,
    render_nsis_sidebar,
};

fn assets_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .join("assets")
}

/// Parses a PNG byte buffer and returns `(width, height, bit_depth, color_type)`.
fn parse_png_ihdr(bytes: &[u8], label: &str) -> (u32, u32, u8, u8) {
    assert!(
        bytes.len() >= 33,
        "{label}: PNG too short ({} bytes)",
        bytes.len()
    );
    assert_eq!(
        &bytes[0..8],
        b"\x89PNG\r\n\x1a\n",
        "{label}: invalid PNG signature"
    );
    let ihdr_len = u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
    assert_eq!(ihdr_len, 13, "{label}: invalid IHDR length {ihdr_len}");
    assert_eq!(&bytes[12..16], b"IHDR", "{label}: missing IHDR chunk");
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    let bit_depth = bytes[24];
    let color_type = bytes[25];
    assert!(
        bytes.windows(4).any(|w| w == b"IDAT"),
        "{label}: missing IDAT chunk"
    );
    assert!(
        bytes.windows(4).any(|w| w == b"IEND"),
        "{label}: missing IEND chunk"
    );
    (width, height, bit_depth, color_type)
}

fn assert_png_file(path: &Path, expected_w: u32, expected_h: u32) {
    let label = path.display().to_string();
    let bytes = fs::read(path).unwrap_or_else(|e| panic!("failed to read {label}: {e}"));
    let (w, h, bit_depth, color_type) = parse_png_ihdr(&bytes, &label);
    assert_eq!(
        (w, h),
        (expected_w, expected_h),
        "{label}: unexpected PNG dimensions"
    );
    assert_eq!(bit_depth, 8, "{label}: expected 8-bit PNG depth");
    assert!(
        color_type == 6 || color_type == 2,
        "{label}: expected RGB(2) or RGBA(6), got {color_type}"
    );
}

fn assert_svg_file(path: &Path, expected_viewbox: &str, required_tokens: &[&str]) {
    let label = path.display().to_string();
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("failed to read {label}: {e}"));
    assert!(
        text.starts_with("<svg "),
        "{label}: SVG must start with <svg"
    );
    assert!(
        text.trim_end().ends_with("</svg>"),
        "{label}: SVG must end with </svg>"
    );
    assert!(
        text.contains("xmlns=\"http://www.w3.org/2000/svg\""),
        "{label}: missing SVG xmlns"
    );
    assert!(
        text.contains(&format!("viewBox=\"{expected_viewbox}\"")),
        "{label}: expected viewBox=\"{expected_viewbox}\""
    );
    assert!(
        !text.contains("\r\n"),
        "{label}: SVG must use LF line endings"
    );
    assert!(
        !text.to_ascii_lowercase().contains("<script"),
        "{label}: SVG must not contain <script>"
    );
    assert!(
        !text.contains("http://") || text.matches("http://").count() == 1,
        "{label}: SVG must not contain external http:// references outside xmlns"
    );
    assert!(
        !text.contains("https://"),
        "{label}: SVG must not contain external https:// references"
    );
    for token in required_tokens {
        assert!(
            text.contains(token),
            "{label}: missing expected brand token {token}"
        );
    }
}

fn assert_ico_file(path: &Path, expected_sizes: &[u32]) {
    let label = path.display().to_string();
    let bytes = fs::read(path).unwrap_or_else(|e| panic!("failed to read {label}: {e}"));
    assert!(bytes.len() >= 6, "{label}: ICO too short");
    let reserved = u16::from_le_bytes([bytes[0], bytes[1]]);
    let ico_type = u16::from_le_bytes([bytes[2], bytes[3]]);
    let count = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
    assert_eq!(reserved, 0, "{label}: invalid ICO reserved field");
    assert_eq!(ico_type, 1, "{label}: invalid ICO image type");
    assert_eq!(
        count,
        expected_sizes.len(),
        "{label}: unexpected ICO frame count"
    );

    for (idx, expected) in expected_sizes.iter().enumerate() {
        let entry = 6 + idx * 16;
        let w = if bytes[entry] == 0 {
            256
        } else {
            u32::from(bytes[entry])
        };
        let h = if bytes[entry + 1] == 0 {
            256
        } else {
            u32::from(bytes[entry + 1])
        };
        assert_eq!(
            (w, h),
            (*expected, *expected),
            "{label}: frame {idx} dimension mismatch"
        );

        let size_in_res = u32::from_le_bytes([
            bytes[entry + 8],
            bytes[entry + 9],
            bytes[entry + 10],
            bytes[entry + 11],
        ]) as usize;
        let offset = u32::from_le_bytes([
            bytes[entry + 12],
            bytes[entry + 13],
            bytes[entry + 14],
            bytes[entry + 15],
        ]) as usize;
        assert!(
            offset + size_in_res <= bytes.len(),
            "{label}: frame {idx} payload out of bounds"
        );
        let payload = &bytes[offset..offset + size_in_res];

        if *expected <= 64 {
            // 32-bit BGRA DIB payload
            assert!(payload.len() >= 40, "{label}: DIB frame {idx} too short");
            let dib_hdr = u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]);
            let dib_w = i32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]);
            let dib_h = i32::from_le_bytes([payload[8], payload[9], payload[10], payload[11]]);
            let bpp = u16::from_le_bytes([payload[14], payload[15]]);
            assert_eq!(dib_hdr, 40, "{label}: frame {idx} invalid DIB header size");
            assert_eq!(
                dib_w, *expected as i32,
                "{label}: frame {idx} DIB width mismatch"
            );
            assert_eq!(
                dib_h,
                (*expected * 2) as i32,
                "{label}: frame {idx} DIB doubled height mismatch"
            );
            assert_eq!(bpp, 32, "{label}: frame {idx} expected 32-bit BGRA DIB");
        } else {
            // Embedded PNG payload
            let (pw, ph, _, _) = parse_png_ihdr(payload, &format!("{label}[{expected}]"));
            assert_eq!((pw, ph), (*expected, *expected));
        }
    }
}

fn assert_bmp_24_file(path: &Path, expected_w: u32, expected_h: u32) {
    let label = path.display().to_string();
    let bytes = fs::read(path).unwrap_or_else(|e| panic!("failed to read {label}: {e}"));
    assert!(bytes.len() >= 54, "{label}: BMP too short");
    assert_eq!(&bytes[0..2], b"BM", "{label}: invalid BMP signature");
    let file_size = u32::from_le_bytes([bytes[2], bytes[3], bytes[4], bytes[5]]) as usize;
    let pixel_offset = u32::from_le_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]);
    let dib_size = u32::from_le_bytes([bytes[14], bytes[15], bytes[16], bytes[17]]);
    let width = i32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]);
    let height = i32::from_le_bytes([bytes[22], bytes[23], bytes[24], bytes[25]]);
    let planes = u16::from_le_bytes([bytes[26], bytes[27]]);
    let bpp = u16::from_le_bytes([bytes[28], bytes[29]]);
    let compression = u32::from_le_bytes([bytes[30], bytes[31], bytes[32], bytes[33]]);

    let expected_stride = ((expected_w * 3) + 3) & !3;
    let expected_size = 54 + (expected_stride * expected_h) as usize;

    assert_eq!(file_size, bytes.len(), "{label}: BMP file size mismatch");
    assert_eq!(
        bytes.len(),
        expected_size,
        "{label}: BMP exact stride/length mismatch"
    );
    assert_eq!(pixel_offset, 54, "{label}: unexpected BMP pixel offset");
    assert_eq!(
        dib_size, 40,
        "{label}: expected BITMAPINFOHEADER (40 bytes)"
    );
    assert_eq!(width, expected_w as i32, "{label}: BMP width mismatch");
    assert_eq!(
        height, expected_h as i32,
        "{label}: BMP height must be positive bottom-up"
    );
    assert_eq!(planes, 1, "{label}: BMP planes must be 1");
    assert_eq!(bpp, 24, "{label}: NSIS BMP must be 24-bit");
    assert_eq!(
        compression, 0,
        "{label}: NSIS BMP must be uncompressed BI_RGB"
    );

    // Ensure non-blank / multi-color visual content
    let pixels = &bytes[54..];
    let first = &pixels[0..3];
    assert!(
        pixels.chunks_exact(3).any(|px| px != first),
        "{label}: BMP appears uniformly solid / blank"
    );
}

#[test]
fn all_31_required_brand_and_platform_assets_exist_with_valid_dimensions() {
    let root = assets_root();

    // 1. Brand SVGs
    assert_svg_file(
        &root.join("brand/plokplok.svg"),
        "0 0 512 512",
        &["#141416", "#050506", "#E4E4E7", "#F59E0B"],
    );
    assert_svg_file(
        &root.join("brand/plokplok-simple.svg"),
        "0 0 64 64",
        &["#141416", "#050506", "#F4F4F5", "#F59E0B"],
    );
    assert_svg_file(
        &root.join("brand/plokplok-wordmark.svg"),
        "0 0 360 96",
        &["PlokPlok", "#141416", "#F59E0B"],
    );

    // 2. Master PNG matrix
    for size in [16u32, 24, 32, 48, 64, 128, 256, 512, 1024] {
        assert_png_file(
            &root.join(format!("brand/png/plokplok-{size}.png")),
            size,
            size,
        );
    }

    // 3. Linux hicolor hierarchy
    for size in [16u32, 32, 48, 128, 256, 512] {
        assert_png_file(
            &root.join(format!(
                "icons/linux/hicolor/{size}x{size}/apps/plokplok.png"
            )),
            size,
            size,
        );
    }
    assert_svg_file(
        &root.join("icons/linux/hicolor/scalable/apps/plokplok.svg"),
        "0 0 512 512",
        &["#141416", "#050506", "#E4E4E7", "#F59E0B"],
    );

    // 4. Web icons & OG preview
    assert_ico_file(&root.join("icons/web/favicon.ico"), &[16, 32, 48]);
    assert_svg_file(
        &root.join("icons/web/favicon.svg"),
        "0 0 64 64",
        &["#141416", "#050506", "#F59E0B"],
    );
    assert_png_file(&root.join("icons/web/apple-touch-icon.png"), 180, 180);
    assert_png_file(&root.join("icons/web/icon-192.png"), 192, 192);
    assert_png_file(&root.join("icons/web/icon-512.png"), 512, 512);
    assert_png_file(&root.join("icons/web/og-image.png"), 1200, 630);
}

#[test]
fn windows_ico_and_nsis_bmps_are_valid() {
    let win = assets_root().join("icons/windows");
    assert_ico_file(&win.join("plokplok.ico"), &[16, 24, 32, 48, 64, 128, 256]);
    assert_bmp_24_file(&win.join("nsis-header.bmp"), 150, 57);
    assert_bmp_24_file(&win.join("nsis-sidebar.bmp"), 164, 314);
}

#[test]
fn macos_icns_and_thumbnails_are_valid() {
    let mac = assets_root().join("icons/macos");
    assert_png_file(&mac.join("thumbnail.png"), 180, 116);
    assert_png_file(&mac.join("thumbnail@2x.png"), 360, 232);

    let icns_path = mac.join("PlokPlok.icns");
    let bytes = fs::read(&icns_path).expect("read PlokPlok.icns");
    assert!(bytes.len() >= 8, "ICNS file too short");
    assert_eq!(&bytes[0..4], b"icns", "invalid ICNS magic");
    let total_len = u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
    assert_eq!(total_len, bytes.len(), "ICNS total length mismatch");

    let expected_chunks: [(&[u8; 4], u32); 11] = [
        (b"icp4", 16),
        (b"icp5", 32),
        (b"icp6", 64),
        (b"ic07", 128),
        (b"ic08", 256),
        (b"ic09", 512),
        (b"ic10", 1024),
        (b"ic11", 32),
        (b"ic12", 64),
        (b"ic13", 256),
        (b"ic14", 512),
    ];

    let mut cursor = 8usize;
    let mut seen: Vec<([u8; 4], u32)> = Vec::new();
    while cursor < bytes.len() {
        assert!(cursor + 8 <= bytes.len(), "truncated ICNS chunk header");
        let ostype = [
            bytes[cursor],
            bytes[cursor + 1],
            bytes[cursor + 2],
            bytes[cursor + 3],
        ];
        let chunk_len = u32::from_be_bytes([
            bytes[cursor + 4],
            bytes[cursor + 5],
            bytes[cursor + 6],
            bytes[cursor + 7],
        ]) as usize;
        assert!(chunk_len > 8 && cursor + chunk_len <= bytes.len());
        let payload = &bytes[cursor + 8..cursor + chunk_len];
        let (w, h, _, _) = parse_png_ihdr(payload, &String::from_utf8_lossy(&ostype));
        assert_eq!(w, h, "ICNS icon chunk must be square");
        seen.push((ostype, w));
        cursor += chunk_len;
    }

    assert_eq!(seen.len(), expected_chunks.len());
    for ((ostype, dim), (exp_type, exp_dim)) in seen.iter().zip(expected_chunks.iter()) {
        assert_eq!(ostype, *exp_type);
        assert_eq!(dim, exp_dim);
    }
}

#[test]
fn rendered_icons_have_non_blank_contrast_and_byte_level_determinism() {
    // Verify non-blank pixel presence and amber focal dot across all 3 optical tiers
    for size in [16u32, 64, 256] {
        let pm = render_app_icon(size);
        let center = pm
            .pixel(size / 2, size / 2)
            .expect("center pixel")
            .demultiply();
        // Center pixel must contain warm horological amber (R >> B)
        assert!(
            center.red() > 200 && center.green() > 130 && center.blue() < 160,
            "size {size}: center pivot should be amber/specular, got {:?}",
            center
        );
        // Must have bright clock hand pixels (near #E4E4E7 / #F4F4F5)
        let has_bright_hand = pm.pixels().iter().any(|p| {
            let c = p.demultiply();
            c.alpha() > 200 && c.red() > 210 && c.green() > 210 && c.blue() > 210
        });
        assert!(
            has_bright_hand,
            "size {size}: missing high-contrast off-white clock hands"
        );
        // Corner pixel should be transparent outside rounded tile
        let corner = pm.pixel(0, 0).expect("corner pixel");
        assert_eq!(
            corner.alpha(),
            0,
            "size {size}: outer corner should remain transparent"
        );
    }

    assert_eq!(OpticalTier::for_size(16), OpticalTier::Micro);
    assert_eq!(OpticalTier::for_size(64), OpticalTier::Standard);
    assert_eq!(OpticalTier::for_size(256), OpticalTier::Hero);

    // Byte-for-byte determinism check against committed disk artifacts
    let root = assets_root();
    let expected_png = render_app_icon(256).encode_png().expect("encode 256 PNG");
    let disk_png = fs::read(root.join("brand/png/plokplok-256.png")).expect("read 256 PNG");
    assert_eq!(
        expected_png, disk_png,
        "committed 256px PNG drifted from generator"
    );

    let expected_header = encode_bmp_24(&render_nsis_header());
    let disk_header = fs::read(root.join("icons/windows/nsis-header.bmp")).expect("read header");
    assert_eq!(
        expected_header, disk_header,
        "committed NSIS header BMP drifted from generator"
    );

    let expected_sidebar = encode_bmp_24(&render_nsis_sidebar());
    let disk_sidebar = fs::read(root.join("icons/windows/nsis-sidebar.bmp")).expect("read sidebar");
    assert_eq!(
        expected_sidebar, disk_sidebar,
        "committed NSIS sidebar BMP drifted from generator"
    );

    let win_frames: Vec<(u32, _)> = [16u32, 24, 32, 48, 64, 128, 256]
        .into_iter()
        .map(|s| (s, render_app_icon(s)))
        .collect();
    let expected_ico = encode_ico(&win_frames).expect("encode ICO");
    let disk_ico = fs::read(root.join("icons/windows/plokplok.ico")).expect("read ICO");
    assert_eq!(
        expected_ico, disk_ico,
        "committed Windows ICO drifted from generator"
    );

    let p16 = render_app_icon(16).encode_png().expect("16 PNG");
    assert_eq!(
        encode_icns(&[(*b"icp4", p16.clone())]),
        encode_icns(&[(*b"icp4", p16)])
    );
}
