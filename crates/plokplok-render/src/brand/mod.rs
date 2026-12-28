//! Official PlokPlok Horological Minimalism brand mark renderer and multi-OS asset pipeline.

mod draw;
mod encoders;
mod svg;

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use tiny_skia::Pixmap;

use crate::surface::unpremultiply_rgba;

pub use draw::{
    render_app_icon, render_apple_touch_icon, render_macos_thumbnail, render_nsis_header,
    render_nsis_sidebar, render_og_image,
};
pub use encoders::{encode_bmp_24, encode_icns, encode_ico};
pub use svg::{master_svg, simple_svg, wordmark_svg};

/// Optical scaling tiers defined in `docs/design/design-system.md` Section 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpticalTier {
    /// `16x16` to `24x24` px: simplified high-contrast tile, bold hands, no micro-bevels.
    Micro,
    /// `32x32` to `128x128` px: full tile silhouette, crisp rim, recessed hinge & notches.
    Standard,
    /// `256x256` to `1024x1024` px: refined top/bottom sheen, cardinal batons, specular accents.
    Hero,
}

impl OpticalTier {
    /// Selects the optical scaling tier appropriate for a square icon of `size` pixels.
    pub const fn for_size(size: u32) -> Self {
        if size <= 24 {
            Self::Micro
        } else if size <= 128 {
            Self::Standard
        } else {
            Self::Hero
        }
    }
}

/// Errors returned while encoding or writing generated brand assets.
#[derive(Debug)]
pub enum BrandAssetError {
    /// Invalid encoder input parameters.
    InvalidInput(String),
    /// PNG serialization failure from `tiny-skia`.
    PngEncode(String),
    /// Filesystem I/O failure.
    Io(std::io::Error),
}

impl fmt::Display for BrandAssetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "invalid brand asset input: {msg}"),
            Self::PngEncode(msg) => write!(f, "failed to encode PNG: {msg}"),
            Self::Io(err) => write!(f, "brand asset I/O error: {err}"),
        }
    }
}

impl std::error::Error for BrandAssetError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::InvalidInput(_) | Self::PngEncode(_) => None,
        }
    }
}

impl From<std::io::Error> for BrandAssetError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

fn write_bytes(path: &Path, bytes: &[u8]) -> Result<(), BrandAssetError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, bytes)?;
    Ok(())
}

fn encode_png(pixmap: &Pixmap) -> Result<Vec<u8>, BrandAssetError> {
    pixmap
        .encode_png()
        .map_err(|err| BrandAssetError::PngEncode(err.to_string()))
}

/// Renders the official PlokPlok application icon at `size x size` pixels as unpremultiplied
/// straight `[R, G, B, A]` bytes ready for `winit` or `iced` window icons.
pub fn render_app_icon_rgba8(size: u32) -> Vec<u8> {
    let clamped = size.max(1);
    let pixmap = render_app_icon(clamped);
    let src = pixmap.data();
    let mut out = Vec::with_capacity(src.len());
    for px in src.chunks_exact(4) {
        out.extend_from_slice(&unpremultiply_rgba(px[0], px[1], px[2], px[3]));
    }
    out
}

/// Deterministically generates all 31 official PlokPlok brand and multi-OS icon assets under
/// `assets_root` (typically `<workspace_root>/assets`), returning all written paths.
pub fn generate_all_assets(assets_root: &Path) -> Result<Vec<PathBuf>, BrandAssetError> {
    let mut written = Vec::with_capacity(31);

    // 1. Brand master SVGs
    for (rel, content) in [
        ("brand/plokplok.svg", master_svg()),
        ("brand/plokplok-simple.svg", simple_svg()),
        ("brand/plokplok-wordmark.svg", wordmark_svg()),
    ] {
        let path = assets_root.join(rel);
        write_bytes(&path, content.as_bytes())?;
        written.push(path);
    }

    // 2. Master optically scaled PNG matrix (16px..1024px)
    let master_sizes = [16u32, 24, 32, 48, 64, 128, 256, 512, 1024];
    let mut rendered_pngs: Vec<(u32, Pixmap, Vec<u8>)> = Vec::with_capacity(master_sizes.len());
    for size in master_sizes {
        let pm = render_app_icon(size);
        let png = encode_png(&pm)?;
        let path = assets_root.join(format!("brand/png/plokplok-{size}.png"));
        write_bytes(&path, &png)?;
        written.push(path);
        rendered_pngs.push((size, pm, png));
    }

    let png_for = |target: u32| -> Result<Vec<u8>, BrandAssetError> {
        rendered_pngs
            .iter()
            .find(|(s, _, _)| *s == target)
            .map(|(_, _, bytes)| bytes.clone())
            .ok_or_else(|| BrandAssetError::InvalidInput(format!("missing PNG for size {target}")))
    };

    // 3. Windows assets (.ico + NSIS header/sidebar 24-bit BI_RGB BMPs)
    let win_ico_frames: Vec<(u32, Pixmap)> = [16u32, 24, 32, 48, 64, 128, 256]
        .into_iter()
        .map(|s| (s, render_app_icon(s)))
        .collect();
    let win_ico_path = assets_root.join("icons/windows/plokplok.ico");
    write_bytes(&win_ico_path, &encode_ico(&win_ico_frames)?)?;
    written.push(win_ico_path);

    let nsis_header_path = assets_root.join("icons/windows/nsis-header.bmp");
    write_bytes(&nsis_header_path, &encode_bmp_24(&render_nsis_header()))?;
    written.push(nsis_header_path);

    let nsis_sidebar_path = assets_root.join("icons/windows/nsis-sidebar.bmp");
    write_bytes(&nsis_sidebar_path, &encode_bmp_24(&render_nsis_sidebar()))?;
    written.push(nsis_sidebar_path);

    // 4. macOS assets (.icns + .saver thumbnails)
    let icns_spec: [([u8; 4], u32); 11] = [
        (*b"icp4", 16),
        (*b"icp5", 32),
        (*b"icp6", 64),
        (*b"ic07", 128),
        (*b"ic08", 256),
        (*b"ic09", 512),
        (*b"ic10", 1024),
        (*b"ic11", 32),
        (*b"ic12", 64),
        (*b"ic13", 256),
        (*b"ic14", 512),
    ];
    let mut icns_chunks = Vec::with_capacity(icns_spec.len());
    for (ostype, size) in icns_spec {
        icns_chunks.push((ostype, png_for(size)?));
    }
    let icns_path = assets_root.join("icons/macos/PlokPlok.icns");
    write_bytes(&icns_path, &encode_icns(&icns_chunks))?;
    written.push(icns_path);

    let thumb_1x_path = assets_root.join("icons/macos/thumbnail.png");
    write_bytes(&thumb_1x_path, &encode_png(&render_macos_thumbnail(1))?)?;
    written.push(thumb_1x_path);

    let thumb_2x_path = assets_root.join("icons/macos/thumbnail@2x.png");
    write_bytes(&thumb_2x_path, &encode_png(&render_macos_thumbnail(2))?)?;
    written.push(thumb_2x_path);

    // 5. Linux hicolor icon hierarchy
    for size in [16u32, 32, 48, 128, 256, 512] {
        let path = assets_root.join(format!(
            "icons/linux/hicolor/{size}x{size}/apps/plokplok.png"
        ));
        write_bytes(&path, &png_for(size)?)?;
        written.push(path);
    }
    let linux_svg_path = assets_root.join("icons/linux/hicolor/scalable/apps/plokplok.svg");
    write_bytes(&linux_svg_path, master_svg().as_bytes())?;
    written.push(linux_svg_path);

    // 6. Web favicons & social share assets
    let web_ico_frames: Vec<(u32, Pixmap)> = [16u32, 32, 48]
        .into_iter()
        .map(|s| (s, render_app_icon(s)))
        .collect();
    let favicon_ico_path = assets_root.join("icons/web/favicon.ico");
    write_bytes(&favicon_ico_path, &encode_ico(&web_ico_frames)?)?;
    written.push(favicon_ico_path);

    let favicon_svg_path = assets_root.join("icons/web/favicon.svg");
    write_bytes(&favicon_svg_path, simple_svg().as_bytes())?;
    written.push(favicon_svg_path);

    let apple_touch_path = assets_root.join("icons/web/apple-touch-icon.png");
    write_bytes(&apple_touch_path, &encode_png(&render_apple_touch_icon())?)?;
    written.push(apple_touch_path);

    let icon_192_path = assets_root.join("icons/web/icon-192.png");
    write_bytes(&icon_192_path, &encode_png(&render_app_icon(192))?)?;
    written.push(icon_192_path);

    let icon_512_path = assets_root.join("icons/web/icon-512.png");
    write_bytes(&icon_512_path, &png_for(512)?)?;
    written.push(icon_512_path);

    let og_path = assets_root.join("icons/web/og-image.png");
    write_bytes(&og_path, &encode_png(&render_og_image())?)?;
    written.push(og_path);

    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optical_tier_maps_design_system_breakpoints() {
        assert_eq!(OpticalTier::for_size(16), OpticalTier::Micro);
        assert_eq!(OpticalTier::for_size(24), OpticalTier::Micro);
        assert_eq!(OpticalTier::for_size(32), OpticalTier::Standard);
        assert_eq!(OpticalTier::for_size(128), OpticalTier::Standard);
        assert_eq!(OpticalTier::for_size(192), OpticalTier::Hero);
        assert_eq!(OpticalTier::for_size(256), OpticalTier::Hero);
        assert_eq!(OpticalTier::for_size(1024), OpticalTier::Hero);
    }

    #[test]
    fn render_app_icon_rgba8_returns_expected_byte_length_and_opaque_center() {
        let rgba = render_app_icon_rgba8(64);
        assert_eq!(rgba.len(), 64 * 64 * 4);
        let center_idx = (32 * 64 + 32) * 4;
        assert_eq!(rgba[center_idx + 3], 255);
    }
}
