//! Reusable CPU-first `tiny-skia` framebuffer and zero-GPU pixel export utilities.

use std::fmt;

use plokplok_core::{Meridiem, SkinId};
use tiny_skia::{Color, Mask, Pixmap};

use crate::shapes::{create_path_mask, create_rect_mask, rounded_rect_path};

/// Maximum single dimension allowed for a CPU framebuffer to guard against accidental OOM.
const MAX_SURFACE_DIM: u32 = 16_384;

/// Error returned by framebuffer allocation, export, or clock rendering operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    /// Requested width or height was zero or exceeded safe allocation bounds.
    InvalidDimensions { width: u32, height: u32 },
    /// `tiny-skia` failed to allocate the requested RGBA framebuffer.
    AllocationFailed { width: u32, height: u32 },
    /// Caller-provided destination slice length did not match framebuffer size.
    BufferLengthMismatch { expected: usize, actual: usize },
    /// Encoding the framebuffer (e.g. PNG) failed.
    EncodeError(String),
    /// Requested skin is not yet registered in the active renderer.
    UnsupportedSkin(SkinId),
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDimensions { width, height } => {
                write!(f, "invalid render surface dimensions: {width}x{height}")
            }
            Self::AllocationFailed { width, height } => {
                write!(f, "failed to allocate render surface: {width}x{height}")
            }
            Self::BufferLengthMismatch { expected, actual } => write!(
                f,
                "destination buffer length mismatch: expected {expected}, got {actual}"
            ),
            Self::EncodeError(msg) => write!(f, "failed to encode rendered frame: {msg}"),
            Self::UnsupportedSkin(id) => {
                write!(f, "skin '{}' is not supported by this renderer", id.slug())
            }
        }
    }
}

impl std::error::Error for RenderError {}

/// Cache key identifying a pre-rendered static split-flap tile face (without hinge seam).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TileFaceKey {
    pub skin_id: SkinId,
    pub digits: String,
    pub meridiem: Option<Meridiem>,
    pub brightness_bits: u32,
    pub width: u32,
    pub height: u32,
}

/// Reusable offscreen pixmaps and masks for animating a single split-flap tile with zero
/// per-frame allocations across the entire `280ms` fold/unfold transition.
#[derive(Debug, Clone)]
pub(crate) struct FlipTileScratch {
    pub width: u32,
    pub height: u32,
    pub corner_radius_bits: u32,
    pub old_tile: Pixmap,
    pub new_tile: Pixmap,
    pub composed: Pixmap,
    pub flap: Pixmap,
    pub top_mask: Option<Mask>,
    pub bot_mask: Option<Mask>,
    pub tile_mask: Option<Mask>,
    pub cached_old_key: Option<TileFaceKey>,
    pub cached_new_key: Option<TileFaceKey>,
}

impl FlipTileScratch {
    fn new(width: u32, height: u32, corner_radius: f32) -> Option<Self> {
        let old_tile = Pixmap::new(width, height)?;
        let new_tile = Pixmap::new(width, height)?;
        let composed = Pixmap::new(width, height)?;
        let flap = Pixmap::new(width, height)?;
        let half_h = (height as f32) * 0.5;
        let top_mask = create_rect_mask(width, height, 0.0, 0.0, width as f32, half_h);
        let bot_mask = create_rect_mask(
            width,
            height,
            0.0,
            half_h,
            width as f32,
            (height as f32) - half_h,
        );
        let tile_mask = rounded_rect_path(0.0, 0.0, width as f32, height as f32, corner_radius)
            .and_then(|p| create_path_mask(width, height, &p));

        Some(Self {
            width,
            height,
            corner_radius_bits: corner_radius.to_bits(),
            old_tile,
            new_tile,
            composed,
            flap,
            top_mask,
            bot_mask,
            tile_mask,
            cached_old_key: None,
            cached_new_key: None,
        })
    }

    fn matches(&self, width: u32, height: u32, corner_radius: f32) -> bool {
        self.width == width
            && self.height == height
            && self.corner_radius_bits == corner_radius.to_bits()
    }
}

/// Reusable CPU-backed RGBA framebuffer wrapping `tiny_skia::Pixmap`.
///
/// Designed for zero-reallocation frame updates across `softbuffer` (`0x00RRGGBB` `u32`),
/// `iced` (`RGBA8`), native Win32/macOS (`BGRA8`), and PNG preview exports, with lazily
/// allocated animation scratch buffers reused across consecutive transition frames.
#[derive(Debug, Clone)]
pub struct RenderSurface {
    pixmap: Pixmap,
    crossfade_scratch: Option<Pixmap>,
    crossfade_scratch_allocations: u64,
    flip_scratches: [Option<FlipTileScratch>; 3],
    flip_scratch_allocations: u64,
}

impl RenderSurface {
    /// Allocates a new CPU render surface with the given non-zero pixel dimensions.
    pub fn new(width: u32, height: u32) -> Result<Self, RenderError> {
        let pixmap = allocate_pixmap(width, height)?;
        Ok(Self {
            pixmap,
            crossfade_scratch: None,
            crossfade_scratch_allocations: 0,
            flip_scratches: [None, None, None],
            flip_scratch_allocations: 0,
        })
    }

    /// Resizes the surface only if `(width, height)` differs from its current dimensions.
    ///
    /// When dimensions match, this is a zero-allocation no-op.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), RenderError> {
        if width == 0 || height == 0 || width > MAX_SURFACE_DIM || height > MAX_SURFACE_DIM {
            return Err(RenderError::InvalidDimensions { width, height });
        }
        if self.width() == width && self.height() == height {
            return Ok(());
        }
        self.pixmap = allocate_pixmap(width, height)?;
        self.crossfade_scratch = None;
        self.flip_scratches = [None, None, None];
        Ok(())
    }

    /// Returns the number of times the reusable crossfade scratch surface was allocated.
    pub const fn crossfade_scratch_allocations(&self) -> u64 {
        self.crossfade_scratch_allocations
    }

    /// Returns the number of times a split-flap tile scratch cache was allocated.
    pub const fn flip_scratch_allocations(&self) -> u64 {
        self.flip_scratch_allocations
    }

    /// Ensures a same-size scratch `Pixmap` exists and returns mutable handles to both the main
    /// framebuffer and scratch buffer without per-frame allocations.
    pub(crate) fn crossfade_buffers(&mut self) -> (&mut Pixmap, Option<&mut Pixmap>) {
        let w = self.pixmap.width();
        let h = self.pixmap.height();
        let needs_alloc = self
            .crossfade_scratch
            .as_ref()
            .is_none_or(|s| s.width() != w || s.height() != h);
        if needs_alloc {
            self.crossfade_scratch = Pixmap::new(w, h);
            if self.crossfade_scratch.is_some() {
                self.crossfade_scratch_allocations =
                    self.crossfade_scratch_allocations.saturating_add(1);
            }
        }
        (&mut self.pixmap, self.crossfade_scratch.as_mut())
    }

    /// Ensures a reusable [`FlipTileScratch`] exists for `slot` (`0..3` for HH/MM/SS) matching
    /// `(width, height, corner_radius)` and returns both the destination `Pixmap` and scratch slot.
    pub(crate) fn split_flap_buffers(
        &mut self,
        slot: usize,
        width: u32,
        height: u32,
        corner_radius: f32,
    ) -> (&mut Pixmap, Option<&mut FlipTileScratch>) {
        let idx = slot.min(self.flip_scratches.len() - 1);
        let needs_alloc = self.flip_scratches[idx]
            .as_ref()
            .is_none_or(|s| !s.matches(width, height, corner_radius));
        if needs_alloc {
            self.flip_scratches[idx] = FlipTileScratch::new(width, height, corner_radius);
            if self.flip_scratches[idx].is_some() {
                self.flip_scratch_allocations = self.flip_scratch_allocations.saturating_add(1);
            }
        }
        (&mut self.pixmap, self.flip_scratches[idx].as_mut())
    }

    /// Returns the surface width in physical pixels.
    pub fn width(&self) -> u32 {
        self.pixmap.width()
    }

    /// Returns the surface height in physical pixels.
    pub fn height(&self) -> u32 {
        self.pixmap.height()
    }

    /// Returns a shared reference to the underlying `tiny_skia::Pixmap`.
    pub fn pixmap(&self) -> &Pixmap {
        &self.pixmap
    }

    /// Returns a mutable reference to the underlying `tiny_skia::Pixmap`.
    pub fn pixmap_mut(&mut self) -> &mut Pixmap {
        &mut self.pixmap
    }

    /// Fills the entire surface with a solid `tiny_skia::Color`.
    pub fn fill(&mut self, color: Color) {
        self.pixmap.fill(color);
    }

    /// Reads a single pixel at `(x, y)` as unpremultiplied straight `[R, G, B, A]`.
    pub fn pixel_rgba(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        let p = self.pixmap.pixel(x, y)?;
        Some(unpremultiply_rgba(p.red(), p.green(), p.blue(), p.alpha()))
    }

    /// Writes the framebuffer into `dst` as packed `0x00RRGGBB` `u32` pixels for `softbuffer`.
    pub fn copy_xrgb_u32(&self, dst: &mut [u32]) -> Result<(), RenderError> {
        let expected = (self.width() as usize) * (self.height() as usize);
        if dst.len() != expected {
            return Err(RenderError::BufferLengthMismatch {
                expected,
                actual: dst.len(),
            });
        }

        let src = self.pixmap.data();
        for (out, px) in dst.iter_mut().zip(src.chunks_exact(4)) {
            let [r, g, b, _a] = unpremultiply_rgba(px[0], px[1], px[2], px[3]);
            *out = (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b);
        }
        Ok(())
    }

    /// Writes the framebuffer into `dst` as unpremultiplied straight `[R, G, B, A]` bytes for `iced`.
    pub fn copy_rgba8(&self, dst: &mut [u8]) -> Result<(), RenderError> {
        let expected = (self.width() as usize) * (self.height() as usize) * 4;
        if dst.len() != expected {
            return Err(RenderError::BufferLengthMismatch {
                expected,
                actual: dst.len(),
            });
        }

        let src = self.pixmap.data();
        for (out, px) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
            out.copy_from_slice(&unpremultiply_rgba(px[0], px[1], px[2], px[3]));
        }
        Ok(())
    }

    /// Writes the framebuffer into `dst` as unpremultiplied `[B, G, R, A]` bytes for native Win32/macOS.
    pub fn copy_bgra8(&self, dst: &mut [u8]) -> Result<(), RenderError> {
        let expected = (self.width() as usize) * (self.height() as usize) * 4;
        if dst.len() != expected {
            return Err(RenderError::BufferLengthMismatch {
                expected,
                actual: dst.len(),
            });
        }

        let src = self.pixmap.data();
        for (out, px) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
            let [r, g, b, a] = unpremultiply_rgba(px[0], px[1], px[2], px[3]);
            out[0] = b;
            out[1] = g;
            out[2] = r;
            out[3] = a;
        }
        Ok(())
    }

    /// Encodes the current framebuffer as PNG bytes.
    pub fn encode_png(&self) -> Result<Vec<u8>, RenderError> {
        self.pixmap
            .encode_png()
            .map_err(|err| RenderError::EncodeError(err.to_string()))
    }
}

fn allocate_pixmap(width: u32, height: u32) -> Result<Pixmap, RenderError> {
    if width == 0 || height == 0 || width > MAX_SURFACE_DIM || height > MAX_SURFACE_DIM {
        return Err(RenderError::InvalidDimensions { width, height });
    }
    Pixmap::new(width, height).ok_or(RenderError::AllocationFailed { width, height })
}

/// Converts a `tiny-skia` premultiplied RGBA pixel into straight unpremultiplied `[R, G, B, A]`.
#[inline]
pub(crate) fn unpremultiply_rgba(r: u8, g: u8, b: u8, a: u8) -> [u8; 4] {
    match a {
        255 => [r, g, b, 255],
        0 => [0, 0, 0, 0],
        alpha => {
            let a_u32 = u32::from(alpha);
            let unpremul =
                |c: u8| -> u8 { ((u32::from(c) * 255 + a_u32 / 2) / a_u32).min(255) as u8 };
            [unpremul(r), unpremul(g), unpremul(b), alpha]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_or_excessive_dimensions() {
        assert_eq!(
            RenderSurface::new(0, 100).unwrap_err(),
            RenderError::InvalidDimensions {
                width: 0,
                height: 100
            }
        );
        assert_eq!(
            RenderSurface::new(100, 0).unwrap_err(),
            RenderError::InvalidDimensions {
                width: 100,
                height: 0
            }
        );
        assert_eq!(
            RenderSurface::new(MAX_SURFACE_DIM + 1, 100).unwrap_err(),
            RenderError::InvalidDimensions {
                width: MAX_SURFACE_DIM + 1,
                height: 100
            }
        );
    }

    #[test]
    fn resize_is_noop_when_unchanged_and_reallocates_when_changed() {
        let mut surface = RenderSurface::new(16, 12).expect("valid surface");
        surface.fill(Color::from_rgba8(0x12, 0x34, 0x56, 0xFF));
        let ptr_before = surface.pixmap().data().as_ptr();

        surface.resize(16, 12).expect("same-size resize");
        assert_eq!(surface.pixmap().data().as_ptr(), ptr_before);
        assert_eq!(surface.pixel_rgba(0, 0), Some([0x12, 0x34, 0x56, 0xFF]));

        surface.resize(24, 10).expect("changed-size resize");
        assert_eq!((surface.width(), surface.height()), (24, 10));
        assert!(surface.resize(0, 10).is_err());
    }

    #[test]
    fn xrgb_rgba_bgra_and_png_exports_match_exact_channels() {
        let mut surface = RenderSurface::new(2, 2).expect("2x2 surface");
        surface.fill(Color::from_rgba8(0xF5, 0x9E, 0x0B, 0xFF));

        let mut xrgb = vec![0_u32; 4];
        surface.copy_xrgb_u32(&mut xrgb).expect("xrgb export");
        assert_eq!(xrgb, vec![0x00F5_9E0B; 4]);

        let mut rgba = vec![0_u8; 16];
        surface.copy_rgba8(&mut rgba).expect("rgba export");
        assert_eq!(&rgba[0..4], &[0xF5, 0x9E, 0x0B, 0xFF]);

        let mut bgra = vec![0_u8; 16];
        surface.copy_bgra8(&mut bgra).expect("bgra export");
        assert_eq!(&bgra[0..4], &[0x0B, 0x9E, 0xF5, 0xFF]);

        // Semi-transparent pixel unpremultiplication check
        let mut semi = RenderSurface::new(1, 1).expect("1x1 surface");
        semi.fill(Color::from_rgba8(200, 100, 50, 128));
        let mut out_rgba = [0_u8; 4];
        semi.copy_rgba8(&mut out_rgba).expect("semi rgba");
        assert_eq!(out_rgba[3], 128);
        assert!((i16::from(out_rgba[0]) - 200).abs() <= 2);
        assert!((i16::from(out_rgba[1]) - 100).abs() <= 2);
        assert!((i16::from(out_rgba[2]) - 50).abs() <= 2);

        // PNG magic header
        let png = surface.encode_png().expect("png export");
        assert!(png.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]));

        // Buffer length validation returns Err rather than panicking
        let mut short_u32 = vec![0_u32; 3];
        assert!(matches!(
            surface.copy_xrgb_u32(&mut short_u32),
            Err(RenderError::BufferLengthMismatch {
                expected: 4,
                actual: 3
            })
        ));
        let mut short_u8 = vec![0_u8; 12];
        assert!(matches!(
            surface.copy_rgba8(&mut short_u8),
            Err(RenderError::BufferLengthMismatch {
                expected: 16,
                actual: 12
            })
        ));
        assert!(matches!(
            surface.copy_bgra8(&mut short_u8),
            Err(RenderError::BufferLengthMismatch {
                expected: 16,
                actual: 12
            })
        ));
    }
}
