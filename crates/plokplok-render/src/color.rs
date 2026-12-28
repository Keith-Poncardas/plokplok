//! Color conversion, uniform brightness dimming, and hinge shading helpers.

use plokplok_core::RgbColor;
use tiny_skia::Color;

/// Converts an `RgbColor` plus alpha byte into a `tiny_skia::Color`.
#[inline]
pub fn rgb_to_skia(rgb: RgbColor, alpha: u8) -> Color {
    Color::from_rgba8(rgb.r, rgb.g, rgb.b, alpha)
}

/// Scales `rgb` luminance uniformly toward `#000000` by `brightness_factor` and converts to `tiny_skia::Color`.
///
/// Pure black (`#000000`) always remains strictly `#000000` at every brightness level.
#[inline]
pub fn dimmed_skia(rgb: RgbColor, brightness_factor: f32, alpha: u8) -> Color {
    rgb_to_skia(rgb.dimmed(brightness_factor), alpha)
}

/// Applies both user brightness dimming and dynamic hinge lighting/darkening (`shade_factor` in `0.0..=1.0`).
#[inline]
pub fn shaded_skia(rgb: RgbColor, brightness_factor: f32, shade_factor: f32, alpha: u8) -> Color {
    let b = if brightness_factor.is_finite() {
        brightness_factor.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let s = if shade_factor.is_finite() {
        shade_factor.clamp(0.0, 1.0)
    } else {
        1.0
    };
    rgb_to_skia(rgb.dimmed(b * s), alpha)
}

/// Computes perceptual sRGB luma (`0.0..=255.0`) for automated brightness/contrast assertions.
#[inline]
pub fn perceptual_luma(rgb: [u8; 3]) -> f32 {
    0.2126 * f32::from(rgb[0]) + 0.7152 * f32::from(rgb[1]) + 0.0722 * f32::from(rgb[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dimmed_skia_preserves_pure_black_and_scales_uniformly() {
        let black = dimmed_skia(RgbColor::BLACK, 0.2, 255);
        assert_eq!(black, Color::from_rgba8(0, 0, 0, 255));

        let half_white = dimmed_skia(RgbColor::WHITE, 0.5, 255);
        assert_eq!(half_white, Color::from_rgba8(128, 128, 128, 255));

        let shaded = shaded_skia(RgbColor::WHITE, 0.8, 0.5, 255);
        assert_eq!(shaded, Color::from_rgba8(102, 102, 102, 255));
    }
}
