//! Renderable clock skin trait, all 6 curated built-in skins, and unified [`SkinRegistry`].

pub mod midnight_oled;
pub mod retro_amber;
pub mod split_flap;
pub mod swiss_analog;

use plokplok_core::{
    ALL_SKIN_IDS, AppConfig, ClockSkin, ClockSnapshot, SkinId, SkinMetadata, TransitionPhase,
};
use tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};

use crate::engine::RenderFrame;
use crate::surface::RenderSurface;

pub use midnight_oled::MidnightOledSkin;
pub use retro_amber::{RetroAmberSkin, segment_mask_for_digit};
pub use split_flap::{ClassicDarkSkin, LightEditionSkin, WarmPaperSkin};
pub use swiss_analog::{SwissAnalogSkin, interpolate_clockwise_angle_deg};

/// Extension of `plokplok_core::ClockSkin` providing pure-Rust CPU 2D rendering onto a [`RenderSurface`].
pub trait RenderableClockSkin: ClockSkin {
    /// Renders `frame` completely into `surface` (clearing the canvas and drawing all clock elements).
    fn render(&self, surface: &mut RenderSurface, frame: &RenderFrame);
}

static CLASSIC_DARK: ClassicDarkSkin = ClassicDarkSkin;
static LIGHT_EDITION: LightEditionSkin = LightEditionSkin;
static MIDNIGHT_OLED: MidnightOledSkin = MidnightOledSkin;
static WARM_PAPER: WarmPaperSkin = WarmPaperSkin;
static RETRO_AMBER: RetroAmberSkin = RetroAmberSkin;
static SWISS_ANALOG: SwissAnalogSkin = SwissAnalogSkin;

/// Canonical ordered array of all 6 curated built-in renderable skins matching `docs/design/tokens.json`.
static ALL_RENDERABLE_SKINS: [&'static dyn RenderableClockSkin; 6] = [
    &CLASSIC_DARK,
    &LIGHT_EDITION,
    &MIDNIGHT_OLED,
    &WARM_PAPER,
    &RETRO_AMBER,
    &SWISS_ANALOG,
];

/// Unified registry enumerating all six curated v1 built-in PlokPlok clock skins.
#[derive(Debug, Clone, Copy, Default)]
pub struct SkinRegistry;

impl SkinRegistry {
    /// Returns all six built-in skins in canonical display order matching `docs/design/tokens.json`.
    pub fn all() -> &'static [&'static dyn RenderableClockSkin] {
        &ALL_RENDERABLE_SKINS
    }

    /// Returns all six built-in [`SkinId`]s in canonical display order.
    pub fn ids() -> &'static [SkinId] {
        &ALL_SKIN_IDS
    }

    /// Total, infallible lookup returning the built-in renderer for `id`.
    pub fn get(id: SkinId) -> &'static dyn RenderableClockSkin {
        match id {
            SkinId::ClassicDark => &CLASSIC_DARK,
            SkinId::LightEdition => &LIGHT_EDITION,
            SkinId::MidnightOled => &MIDNIGHT_OLED,
            SkinId::WarmPaper => &WARM_PAPER,
            SkinId::RetroAmber => &RETRO_AMBER,
            SkinId::SwissAnalog => &SWISS_ANALOG,
        }
    }

    /// Resolves a built-in skin by its snake_case `config.toml` / `tokens.json` slug.
    pub fn by_slug(slug: &str) -> Option<&'static dyn RenderableClockSkin> {
        SkinId::from_slug(slug).map(Self::get)
    }

    /// Returns static metadata for `id`.
    pub const fn metadata(id: SkinId) -> &'static SkinMetadata {
        id.metadata()
    }
}

/// Resolves a built-in [`RenderableClockSkin`] by [`SkinId`].
pub fn builtin_skin(id: SkinId) -> Option<&'static dyn RenderableClockSkin> {
    Some(SkinRegistry::get(id))
}

/// Smooth ease-in-out curve (`smoothstep`) for calm digital crossfade transitions (`0.5` at `0.5`).
#[inline]
pub(crate) fn smoothstep(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Shared transition compositor for non-flip digital skins (`MidnightOled`, `RetroAmber`).
///
/// Draws directly onto `surface` when settled/instant (zero intermediate allocation and bit-for-bit
/// static equivalence), and blends `current` over `previous` with smooth ease-in-out opacity using
/// `RenderSurface`'s reusable scratch buffer (zero per-frame heap allocation).
pub(crate) fn render_with_crossfade<F>(
    surface: &mut RenderSurface,
    frame: &RenderFrame,
    draw_static: F,
) where
    F: Fn(&mut Pixmap, &ClockSnapshot, &AppConfig),
{
    match frame.transition.phase {
        TransitionPhase::Crossfade { opacity } if opacity <= 0.0 => {
            draw_static(surface.pixmap_mut(), &frame.previous, &frame.config);
        }
        TransitionPhase::Crossfade { opacity } if opacity < 1.0 => {
            let eased_opacity = smoothstep(opacity);
            let (main_pixmap, scratch_opt) = surface.crossfade_buffers();
            if let Some(next_pixmap) = scratch_opt {
                draw_static(main_pixmap, &frame.previous, &frame.config);
                draw_static(next_pixmap, &frame.current, &frame.config);
                let paint = PixmapPaint {
                    opacity: eased_opacity,
                    quality: FilterQuality::Nearest,
                    ..PixmapPaint::default()
                };
                main_pixmap.draw_pixmap(
                    0,
                    0,
                    next_pixmap.as_ref(),
                    &paint,
                    Transform::identity(),
                    None,
                );
            } else {
                draw_static(main_pixmap, &frame.current, &frame.config);
            }
        }
        _ => {
            draw_static(surface.pixmap_mut(), &frame.current, &frame.config);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skin_registry_enumerates_all_six_skins_in_canonical_order() {
        let skins = SkinRegistry::all();
        assert_eq!(skins.len(), 6);
        assert_eq!(SkinRegistry::ids(), &ALL_SKIN_IDS);

        for (idx, expected_id) in ALL_SKIN_IDS.iter().enumerate() {
            assert_eq!(skins[idx].id(), *expected_id);
            assert_eq!(SkinRegistry::get(*expected_id).id(), *expected_id);
            assert_eq!(
                SkinRegistry::by_slug(expected_id.slug()).map(|s| s.id()),
                Some(*expected_id)
            );
            assert_eq!(SkinRegistry::metadata(*expected_id).id, *expected_id);
        }

        assert!(SkinRegistry::by_slug("unknown_skin").is_none());
    }
}
