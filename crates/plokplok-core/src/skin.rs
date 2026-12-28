//! Shared `ClockSkin` metadata contract, color primitives, and canonical 6-skin catalog.
//!
//! All palette hex values map 1:1 to `docs/design/tokens.json`.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::config::TransitionMode;

/// Immutable 24-bit sRGB color value shared across core, render, and GUI crates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl RgbColor {
    /// Pure black (`#000000`), preserved across all brightness levels for OLED displays.
    pub const BLACK: Self = Self::new(0, 0, 0);

    /// Pure white (`#FFFFFF`).
    pub const WHITE: Self = Self::new(255, 255, 255);

    /// Constructs a color from explicit RGB channel bytes.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Constructs a color from a 24-bit `0xRRGGBB` integer literal.
    pub const fn from_hex(hex: u32) -> Self {
        Self {
            r: ((hex >> 16) & 0xFF) as u8,
            g: ((hex >> 8) & 0xFF) as u8,
            b: (hex & 0xFF) as u8,
        }
    }

    /// Returns the uppercase `#RRGGBB` hex string representation.
    pub fn to_hex_string(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    /// Returns an `[r, g, b, alpha]` byte array suitable for 2D renderers.
    pub const fn to_rgba_bytes(self, alpha: u8) -> [u8; 4] {
        [self.r, self.g, self.b, alpha]
    }

    /// Scales RGB luminance uniformly toward pure black (`#000000`) by `brightness_factor`.
    ///
    /// Non-finite inputs default to `1.0`; finite inputs clamp to `0.0..=1.0`.
    /// Pure black (`#000000`) always remains strictly `#000000`.
    pub fn dimmed(self, brightness_factor: f32) -> Self {
        let factor = if brightness_factor.is_finite() {
            brightness_factor.clamp(0.0, 1.0)
        } else {
            1.0
        };
        Self {
            r: scale_channel(self.r, factor),
            g: scale_channel(self.g, factor),
            b: scale_channel(self.b, factor),
        }
    }
}

fn scale_channel(channel: u8, factor: f32) -> u8 {
    (f32::from(channel) * factor).round().clamp(0.0, 255.0) as u8
}

impl fmt::Display for RgbColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

/// Stable identifier for each curated v1 built-in clock skin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkinId {
    #[default]
    ClassicDark,
    LightEdition,
    MidnightOled,
    WarmPaper,
    RetroAmber,
    SwissAnalog,
}

impl SkinId {
    /// All six v1 skins in canonical display order.
    pub const ALL: [Self; 6] = [
        Self::ClassicDark,
        Self::LightEdition,
        Self::MidnightOled,
        Self::WarmPaper,
        Self::RetroAmber,
        Self::SwissAnalog,
    ];

    /// Stable snake_case identifier matching `docs/design/tokens.json` and `config.toml`.
    pub const fn slug(self) -> &'static str {
        self.metadata().slug
    }

    /// Parses a snake_case skin identifier from configuration or CLI input.
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug.trim() {
            "classic_dark" => Some(Self::ClassicDark),
            "light_edition" => Some(Self::LightEdition),
            "midnight_oled" => Some(Self::MidnightOled),
            "warm_paper" => Some(Self::WarmPaper),
            "retro_amber" => Some(Self::RetroAmber),
            "swiss_analog" => Some(Self::SwissAnalog),
            _ => None,
        }
    }

    /// Plain-language display name shown in the management interface and website.
    pub const fn display_name(self) -> &'static str {
        self.metadata().display_name
    }

    /// Returns the static metadata record for this skin.
    pub const fn metadata(self) -> &'static SkinMetadata {
        match self {
            Self::ClassicDark => &ALL_SKINS[0],
            Self::LightEdition => &ALL_SKINS[1],
            Self::MidnightOled => &ALL_SKINS[2],
            Self::WarmPaper => &ALL_SKINS[3],
            Self::RetroAmber => &ALL_SKINS[4],
            Self::SwissAnalog => &ALL_SKINS[5],
        }
    }

    /// Returns the color palette for this skin.
    pub const fn palette(self) -> &'static SkinPalette {
        &self.metadata().palette
    }
}

impl fmt::Display for SkinId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.slug())
    }
}

/// High-level visual family describing how a skin draws time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SkinKind {
    /// Mechanical split-flap cards with horizontal center hinge.
    SplitFlap,
    /// Frameless pure-black OLED typographic clock.
    MinimalOled,
    /// Vector 7-segment retro digital desk display.
    RetroDigital,
    /// Minimalist railway-inspired analog dial and hands.
    Analog,
}

/// Color token palette for a built-in clock skin, mapped 1:1 to `docs/design/tokens.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkinPalette {
    /// Full-screen background canvas color.
    pub canvas: RgbColor,
    /// Optional upper split-flap tile fill color.
    pub tile_top: Option<RgbColor>,
    /// Optional lower split-flap tile fill color.
    pub tile_bottom: Option<RgbColor>,
    /// Flat tile or analog dial background color (`None` when transparent).
    pub tile_flat: Option<RgbColor>,
    /// Horizontal split-flap center hinge color (`None` when absent/transparent).
    pub hinge: Option<RgbColor>,
    /// Tile bezel, card border, or analog rim tick color (`None` when absent/transparent).
    pub border: Option<RgbColor>,
    /// Primary numeral or analog hand color.
    pub primary: RgbColor,
    /// Secondary color for `AM`/`PM` indicator, date caption, or subtle markings.
    pub secondary: RgbColor,
    /// Optional accent color (amber glow halo or Swiss red second hand).
    pub accent: Option<RgbColor>,
    /// Optional unlit 7-segment ghost color (`retro_amber`).
    pub ghost_segment: Option<RgbColor>,
}

/// Static metadata and design tokens describing a built-in clock skin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkinMetadata {
    pub id: SkinId,
    pub slug: &'static str,
    pub display_name: &'static str,
    pub tagline: &'static str,
    pub kind: SkinKind,
    pub supports_flip_animation: bool,
    pub is_oled_pure_black: bool,
    pub palette: SkinPalette,
}

/// Canonical ordered list of all six v1 skin IDs.
pub const ALL_SKIN_IDS: [SkinId; 6] = SkinId::ALL;

/// Canonical ordered catalog of all six built-in v1 skins mapped to `docs/design/tokens.json`.
pub const ALL_SKINS: [SkinMetadata; 6] = [
    SkinMetadata {
        id: SkinId::ClassicDark,
        slug: "classic_dark",
        display_name: "Classic Dark",
        tagline: "Matte charcoal split-flap tiles on pure black",
        kind: SkinKind::SplitFlap,
        supports_flip_animation: true,
        is_oled_pure_black: true,
        palette: SkinPalette {
            canvas: RgbColor::from_hex(0x000000),
            tile_top: Some(RgbColor::from_hex(0x18181B)),
            tile_bottom: Some(RgbColor::from_hex(0x121214)),
            tile_flat: Some(RgbColor::from_hex(0x141416)),
            hinge: Some(RgbColor::from_hex(0x000000)),
            border: Some(RgbColor::from_hex(0x1F1F23)),
            primary: RgbColor::from_hex(0xD4D4D8),
            secondary: RgbColor::from_hex(0xB4B4BC),
            accent: None,
            ghost_segment: None,
        },
    },
    SkinMetadata {
        id: SkinId::LightEdition,
        slug: "light_edition",
        display_name: "Light Edition",
        tagline: "Crisp studio-white split-flap cards with dark numerals",
        kind: SkinKind::SplitFlap,
        supports_flip_animation: true,
        is_oled_pure_black: false,
        palette: SkinPalette {
            canvas: RgbColor::from_hex(0xF4F4F5),
            tile_top: Some(RgbColor::from_hex(0xFFFFFF)),
            tile_bottom: Some(RgbColor::from_hex(0xFAFAFA)),
            tile_flat: Some(RgbColor::from_hex(0xFFFFFF)),
            hinge: Some(RgbColor::from_hex(0xE4E4E7)),
            border: Some(RgbColor::from_hex(0xE4E4E7)),
            primary: RgbColor::from_hex(0x18181B),
            secondary: RgbColor::from_hex(0x52525B),
            accent: None,
            ghost_segment: None,
        },
    },
    SkinMetadata {
        id: SkinId::MidnightOled,
        slug: "midnight_oled",
        display_name: "Midnight OLED Minimal",
        tagline: "Frameless clean numerals on true pure-black OLED canvas",
        kind: SkinKind::MinimalOled,
        supports_flip_animation: false,
        is_oled_pure_black: true,
        palette: SkinPalette {
            canvas: RgbColor::from_hex(0x000000),
            tile_top: None,
            tile_bottom: None,
            tile_flat: None,
            hinge: None,
            border: None,
            primary: RgbColor::from_hex(0xE4E4E7),
            secondary: RgbColor::from_hex(0x71717A),
            accent: None,
            ghost_segment: None,
        },
    },
    SkinMetadata {
        id: SkinId::WarmPaper,
        slug: "warm_paper",
        display_name: "Warm Paper",
        tagline: "Soft editorial paper tones for bright desk setups",
        kind: SkinKind::SplitFlap,
        supports_flip_animation: true,
        is_oled_pure_black: false,
        palette: SkinPalette {
            canvas: RgbColor::from_hex(0xF6F1E7),
            tile_top: Some(RgbColor::from_hex(0xF2ECE0)),
            tile_bottom: Some(RgbColor::from_hex(0xEBE3D3)),
            tile_flat: Some(RgbColor::from_hex(0xEFE8DA)),
            hinge: Some(RgbColor::from_hex(0xD4C8B4)),
            border: Some(RgbColor::from_hex(0xDFD5C3)),
            primary: RgbColor::from_hex(0x26211B),
            secondary: RgbColor::from_hex(0x6B5E4F),
            accent: None,
            ghost_segment: None,
        },
    },
    SkinMetadata {
        id: SkinId::RetroAmber,
        slug: "retro_amber",
        display_name: "Retro Amber Digital",
        tagline: "Warm vintage amber digital segments on dark glass",
        kind: SkinKind::RetroDigital,
        supports_flip_animation: false,
        is_oled_pure_black: false,
        palette: SkinPalette {
            canvas: RgbColor::from_hex(0x0A0805),
            tile_top: None,
            tile_bottom: None,
            tile_flat: Some(RgbColor::from_hex(0x14100A)),
            hinge: None,
            border: Some(RgbColor::from_hex(0x231B0E)),
            primary: RgbColor::from_hex(0xFFB000),
            secondary: RgbColor::from_hex(0xC27803),
            accent: Some(RgbColor::from_hex(0xF59E0B)),
            ghost_segment: Some(RgbColor::from_hex(0x2A1E0A)),
        },
    },
    SkinMetadata {
        id: SkinId::SwissAnalog,
        slug: "swiss_analog",
        display_name: "Swiss Analog",
        tagline: "Minimalist matte dial with signature red second hand",
        kind: SkinKind::Analog,
        supports_flip_animation: false,
        is_oled_pure_black: false,
        palette: SkinPalette {
            canvas: RgbColor::from_hex(0x0E0E10),
            tile_top: None,
            tile_bottom: None,
            tile_flat: Some(RgbColor::from_hex(0x161619)),
            hinge: None,
            border: Some(RgbColor::from_hex(0x2C2C32)),
            primary: RgbColor::from_hex(0xF4F4F5),
            secondary: RgbColor::from_hex(0xA1A1AA),
            accent: Some(RgbColor::from_hex(0xE11D48)),
            ghost_segment: None,
        },
    },
];

/// Shared metadata and behavior contract implemented by every PlokPlok clock skin.
///
/// Rendering crates extend this trait with pixel-drawing capabilities while keeping
/// `plokplok-core` free of graphics dependencies.
pub trait ClockSkin: Send + Sync {
    /// Returns the unique skin identifier.
    fn id(&self) -> SkinId;

    /// Returns static metadata for this skin.
    fn metadata(&self) -> &'static SkinMetadata {
        self.id().metadata()
    }

    /// Returns the color palette for this skin.
    fn palette(&self) -> &'static SkinPalette {
        &self.metadata().palette
    }

    /// Resolves the effective transition mode for this skin.
    ///
    /// Skins that do not use split-flap tiles gracefully degrade `TransitionMode::Flip`
    /// to `TransitionMode::Fade` while honoring `Fade` and `Instant` verbatim.
    fn effective_transition(&self, requested: TransitionMode) -> TransitionMode {
        if requested == TransitionMode::Flip && !self.metadata().supports_flip_animation {
            TransitionMode::Fade
        } else {
            requested
        }
    }
}

impl ClockSkin for SkinId {
    fn id(&self) -> SkinId {
        *self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_skins_in_canonical_order() {
        let slugs: Vec<&str> = ALL_SKINS.iter().map(|s| s.slug).collect();
        assert_eq!(
            slugs,
            vec![
                "classic_dark",
                "light_edition",
                "midnight_oled",
                "warm_paper",
                "retro_amber",
                "swiss_analog",
            ]
        );
        for (idx, id) in ALL_SKIN_IDS.iter().enumerate() {
            assert_eq!(ALL_SKINS[idx].id, *id);
            assert_eq!(SkinId::from_slug(id.slug()), Some(*id));
            assert_eq!(id.metadata().slug, id.slug());
        }
        assert_eq!(SkinId::from_slug("unknown_skin"), None);
    }

    #[test]
    fn dimmed_preserves_pure_black_oled_invariant() {
        for factor in [0.0, 0.2, 0.5, 1.0, -0.5, 2.0, f32::NAN] {
            assert_eq!(RgbColor::BLACK.dimmed(factor), RgbColor::BLACK);
        }

        let white = RgbColor::WHITE;
        assert_eq!(white.dimmed(1.0), RgbColor::WHITE);
        assert_eq!(white.dimmed(0.0), RgbColor::BLACK);
        assert_eq!(white.dimmed(0.5), RgbColor::new(128, 128, 128));
        assert_eq!(white.dimmed(0.2), RgbColor::new(51, 51, 51));
        assert_eq!(white.dimmed(f32::NAN), RgbColor::WHITE);
    }

    #[test]
    fn non_flip_skins_degrade_flip_to_fade() {
        assert_eq!(
            SkinId::ClassicDark.effective_transition(TransitionMode::Flip),
            TransitionMode::Flip
        );
        assert_eq!(
            SkinId::LightEdition.effective_transition(TransitionMode::Flip),
            TransitionMode::Flip
        );
        assert_eq!(
            SkinId::WarmPaper.effective_transition(TransitionMode::Flip),
            TransitionMode::Flip
        );

        for non_flip in [
            SkinId::MidnightOled,
            SkinId::RetroAmber,
            SkinId::SwissAnalog,
        ] {
            assert_eq!(
                non_flip.effective_transition(TransitionMode::Flip),
                TransitionMode::Fade
            );
            assert_eq!(
                non_flip.effective_transition(TransitionMode::Fade),
                TransitionMode::Fade
            );
            assert_eq!(
                non_flip.effective_transition(TransitionMode::Instant),
                TransitionMode::Instant
            );
        }
    }

    #[test]
    fn rgb_hex_formatting_and_rgba_bytes() {
        let amber = RgbColor::from_hex(0xFFB000);
        assert_eq!(amber.to_hex_string(), "#FFB000");
        assert_eq!(amber.to_string(), "#FFB000");
        assert_eq!(amber.to_rgba_bytes(255), [0xFF, 0xB0, 0x00, 0xFF]);
    }
}
