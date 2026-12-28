//! Shared split-flap clock skin renderer with 2.5D fold/unfold animation, crossfade, and instant modes.
//!
//! Implements **Classic Dark** (anchored on `docs/design/references/fliqlo-reference.jpg`),
//! **Light Edition**, and **Warm Paper** using canonical `plokplok-core` palette tokens.

use plokplok_core::{ClockSkin, Meridiem, RgbColor, SkinId, SkinPalette, TransitionPhase};
use tiny_skia::{
    BlendMode, Color, FilterQuality, GradientStop, LinearGradient, Mask, Paint, Pixmap,
    PixmapPaint, Point, Rect, SpreadMode, Transform,
};

use crate::color::dimmed_skia;
use crate::engine::RenderFrame;
use crate::fonts::{
    FontRole, TabularDigitsStyle, TextStyle, draw_tabular_digits_centered, draw_text_centered,
    draw_text_top_left,
};
use crate::layout::{RectF, SplitFlapLayout, compute_split_flap_layout};
use crate::shapes::{
    create_path_mask, fill_path_solid, fill_rect_solid, half_rounded_rect_path, rounded_rect_path,
    stroke_path_solid,
};
use crate::skins::RenderableClockSkin;
use crate::surface::{RenderSurface, TileFaceKey};

/// Subtle surface-finish parameters distinguishing dark vs. light matte split-flap skins.
#[derive(Debug, Clone, Copy)]
struct SplitFlapChrome {
    /// Subtle ambient elevation shadow alpha beneath light cards (`0` for pure-black OLED Classic Dark).
    ambient_shadow_alpha: u8,
    /// Subtle catchlight alpha directly below the hinge seam for tactile depth.
    hinge_catchlight_alpha: u8,
    /// Maximum cast-shadow darkness on the lower half while the upper flap folds downward.
    fold_cast_shadow_alpha: f32,
    /// Maximum darkening applied to the folding upper flap at 90° (`eased = 1.0`).
    top_flap_shade_alpha: f32,
    /// Maximum darkening applied to the unfolding lower flap at 90° (`eased = 0.0`).
    bottom_flap_shade_alpha: f32,
}

const CLASSIC_DARK_CHROME: SplitFlapChrome = SplitFlapChrome {
    ambient_shadow_alpha: 0,
    hinge_catchlight_alpha: 12,
    fold_cast_shadow_alpha: 90.0,
    top_flap_shade_alpha: 105.0,
    bottom_flap_shade_alpha: 80.0,
};

const LIGHT_EDITION_CHROME: SplitFlapChrome = SplitFlapChrome {
    ambient_shadow_alpha: 20,
    hinge_catchlight_alpha: 0,
    fold_cast_shadow_alpha: 55.0,
    top_flap_shade_alpha: 68.0,
    bottom_flap_shade_alpha: 52.0,
};

const WARM_PAPER_CHROME: SplitFlapChrome = SplitFlapChrome {
    ambient_shadow_alpha: 22,
    hinge_catchlight_alpha: 0,
    fold_cast_shadow_alpha: 64.0,
    top_flap_shade_alpha: 76.0,
    bottom_flap_shade_alpha: 58.0,
};

/// **Classic Dark** split-flap skin anchored on `docs/design/references/fliqlo-reference.jpg`.
#[derive(Debug, Clone, Copy, Default)]
pub struct ClassicDarkSkin;

impl ClockSkin for ClassicDarkSkin {
    fn id(&self) -> SkinId {
        SkinId::ClassicDark
    }
}

impl RenderableClockSkin for ClassicDarkSkin {
    fn render(&self, surface: &mut RenderSurface, frame: &RenderFrame) {
        render_split_flap(surface, frame, self.palette(), CLASSIC_DARK_CHROME);
    }
}

/// **Light Edition** split-flap skin with crisp studio-white cards on `#F4F4F5`.
#[derive(Debug, Clone, Copy, Default)]
pub struct LightEditionSkin;

impl ClockSkin for LightEditionSkin {
    fn id(&self) -> SkinId {
        SkinId::LightEdition
    }
}

impl RenderableClockSkin for LightEditionSkin {
    fn render(&self, surface: &mut RenderSurface, frame: &RenderFrame) {
        render_split_flap(surface, frame, self.palette(), LIGHT_EDITION_CHROME);
    }
}

/// **Warm Paper** split-flap skin with editorial paper-tone cards and charcoal ink numerals.
#[derive(Debug, Clone, Copy, Default)]
pub struct WarmPaperSkin;

impl ClockSkin for WarmPaperSkin {
    fn id(&self) -> SkinId {
        SkinId::WarmPaper
    }
}

impl RenderableClockSkin for WarmPaperSkin {
    fn render(&self, surface: &mut RenderSurface, frame: &RenderFrame) {
        render_split_flap(surface, frame, self.palette(), WARM_PAPER_CHROME);
    }
}

struct TileDrawSpec<'a> {
    skin_id: SkinId,
    palette: &'static SkinPalette,
    chrome: SplitFlapChrome,
    digits: &'a str,
    meridiem: Option<Meridiem>,
    corner_radius: f32,
    hinge_height: f32,
    border_width: f32,
    digit_cap_height: f32,
    digit_max_width: f32,
    meridiem_inset: (f32, f32),
    meridiem_cap_height: f32,
    brightness: f32,
}

struct TileDescriptor<'a> {
    prev_digits: &'a str,
    curr_digits: &'a str,
    prev_meridiem: Option<Meridiem>,
    curr_meridiem: Option<Meridiem>,
    changed: bool,
}

fn render_split_flap(
    surface: &mut RenderSurface,
    frame: &RenderFrame,
    palette: &'static SkinPalette,
    chrome: SplitFlapChrome,
) {
    let brightness = frame.config.brightness_factor();
    let canvas_color = dimmed_skia(palette.canvas, brightness, 255);
    surface.fill(canvas_color);

    let layout = compute_split_flap_layout(
        surface.width(),
        surface.height(),
        &frame.current,
        &frame.config,
    );

    let meridiem_inset = layout.meridiem_origin.map_or((0.0, 0.0), |(mx, my)| {
        (mx - layout.tiles[0].x, my - layout.tiles[0].y)
    });

    let prev_meridiem = frame.previous.meridiem;
    let curr_meridiem = frame.current.meridiem;

    // Build tile descriptors: [Hour, Minute] plus optional [Second]
    let mut tile_descriptors = vec![
        TileDescriptor {
            prev_digits: frame.previous.hour_text.as_str(),
            curr_digits: frame.current.hour_text.as_str(),
            prev_meridiem,
            curr_meridiem,
            changed: frame.transition.changed.hours || frame.transition.changed.meridiem,
        },
        TileDescriptor {
            prev_digits: frame.previous.minute_text.as_str(),
            curr_digits: frame.current.minute_text.as_str(),
            prev_meridiem: None,
            curr_meridiem: None,
            changed: frame.transition.changed.minutes,
        },
    ];
    if frame.current.seconds_visible && layout.tiles.len() >= 3 {
        tile_descriptors.push(TileDescriptor {
            prev_digits: frame.previous.second_text.as_str(),
            curr_digits: frame.current.second_text.as_str(),
            prev_meridiem: None,
            curr_meridiem: None,
            changed: frame.transition.changed.seconds,
        });
    }

    for (tile_idx, (tile_rect, desc)) in layout
        .tiles
        .iter()
        .copied()
        .zip(tile_descriptors)
        .enumerate()
    {
        draw_tile_ambient_shadow(
            surface.pixmap_mut(),
            tile_rect,
            layout.corner_radius,
            chrome.ambient_shadow_alpha,
            brightness,
        );

        let curr_spec = TileDrawSpec {
            skin_id: frame.config.skin_id,
            palette,
            chrome,
            digits: desc.curr_digits,
            meridiem: desc.curr_meridiem,
            corner_radius: layout.corner_radius,
            hinge_height: layout.hinge_height,
            border_width: layout.border_width,
            digit_cap_height: layout.digit_cap_height,
            digit_max_width: layout.digit_max_width,
            meridiem_inset,
            meridiem_cap_height: layout.meridiem_cap_height,
            brightness,
        };

        if !desc.changed || matches!(frame.transition.phase, TransitionPhase::Idle) {
            draw_static_tile(surface.pixmap_mut(), tile_rect, &curr_spec, true);
        } else {
            let prev_spec = TileDrawSpec {
                digits: desc.prev_digits,
                meridiem: desc.prev_meridiem,
                ..curr_spec
            };
            draw_animated_tile(
                surface,
                tile_idx,
                tile_rect,
                &prev_spec,
                &curr_spec,
                frame.transition.phase,
            );
        }
    }

    draw_date_caption(surface.pixmap_mut(), &layout, frame, palette, brightness);
}

fn draw_tile_ambient_shadow(
    pixmap: &mut Pixmap,
    rect: RectF,
    corner_radius: f32,
    base_alpha: u8,
    brightness: f32,
) {
    if base_alpha == 0 {
        return;
    }
    let alpha = (f32::from(base_alpha) * brightness)
        .round()
        .clamp(0.0, 255.0) as u8;
    if alpha == 0 {
        return;
    }
    let offset_y = (rect.height * 0.012).clamp(1.0, 6.0);
    let spread = (rect.width * 0.004).clamp(0.5, 2.5);
    if let Some(path) = rounded_rect_path(
        rect.x - spread,
        rect.y + offset_y,
        rect.width + spread * 2.0,
        rect.height + spread,
        corner_radius + spread,
    ) {
        fill_path_solid(pixmap, &path, Color::from_rgba8(0, 0, 0, alpha), None);
    }
}

/// Renders a static split-flap tile directly into `pixmap` at `rect`.
///
/// When `include_hinge` is `false` (used for cached folding faces), the center hinge seam is
/// omitted so it is drawn once crisply atop the composed animated card with zero double-hinge pulse.
fn draw_static_tile(
    pixmap: &mut Pixmap,
    rect: RectF,
    spec: &TileDrawSpec<'_>,
    include_hinge: bool,
) {
    let top_rgb = spec
        .palette
        .tile_top
        .or(spec.palette.tile_flat)
        .unwrap_or(RgbColor::BLACK);
    let bottom_rgb = spec
        .palette
        .tile_bottom
        .or(spec.palette.tile_flat)
        .unwrap_or(RgbColor::BLACK);
    let hinge_rgb = spec.palette.hinge.unwrap_or(spec.palette.canvas);

    let top_color = dimmed_skia(top_rgb, spec.brightness, 255);
    let bottom_color = dimmed_skia(bottom_rgb, spec.brightness, 255);
    let digit_color = dimmed_skia(spec.palette.primary, spec.brightness, 255);
    let secondary_color = dimmed_skia(spec.palette.secondary, spec.brightness, 255);
    let hinge_color = dimmed_skia(hinge_rgb, spec.brightness, 255);

    let half_h = rect.height * 0.5;
    let mid_y = rect.y + half_h;

    if let Some(top_path) =
        half_rounded_rect_path(rect.x, rect.y, rect.width, half_h, spec.corner_radius, true)
    {
        fill_path_solid(pixmap, &top_path, top_color, None);
    }
    if let Some(bot_path) =
        half_rounded_rect_path(rect.x, mid_y, rect.width, half_h, spec.corner_radius, false)
    {
        fill_path_solid(pixmap, &bot_path, bottom_color, None);
    }

    let tile_mask = rounded_rect_path(rect.x, rect.y, rect.width, rect.height, spec.corner_radius)
        .and_then(|p| create_path_mask(pixmap.width(), pixmap.height(), &p));

    // Subtle outer hairline border
    if let Some(border_rgb) = spec.palette.border {
        let inset = spec.border_width * 0.5;
        if let Some(border_path) = rounded_rect_path(
            rect.x + inset,
            rect.y + inset,
            (rect.width - spec.border_width).max(1.0),
            (rect.height - spec.border_width).max(1.0),
            (spec.corner_radius - inset).max(0.5),
        ) {
            let border_color = dimmed_skia(border_rgb, spec.brightness, 255);
            stroke_path_solid(pixmap, &border_path, spec.border_width, border_color, None);
        }
    }

    // Bold condensed tabular numerals optically centered across the hinge
    draw_tabular_digits_centered(
        pixmap,
        spec.digits,
        TabularDigitsStyle {
            role: FontRole::DisplayCondensed,
            center_x: rect.center_x(),
            center_y: rect.center_y(),
            target_cap_height: spec.digit_cap_height,
            max_width: spec.digit_max_width,
            reference_digits: 2,
            color: digit_color,
        },
        tile_mask.as_ref(),
    );

    // Optional compact uppercase AM/PM badge in the top-left of the hour card
    if let Some(meridiem) = spec.meridiem {
        draw_text_top_left(
            pixmap,
            meridiem.as_str(),
            rect.x + spec.meridiem_inset.0,
            rect.y + spec.meridiem_inset.1,
            TextStyle {
                role: FontRole::UiSans,
                cap_height: spec.meridiem_cap_height,
                tracking_ratio: 0.06,
                max_width: Some(rect.width * 0.25),
                color: secondary_color,
            },
            tile_mask.as_ref(),
        );
    }

    if include_hinge {
        draw_hinge_seam(pixmap, rect, spec, hinge_color, tile_mask.as_ref());
    }
}

fn draw_hinge_seam(
    pixmap: &mut Pixmap,
    rect: RectF,
    spec: &TileDrawSpec<'_>,
    hinge_color: Color,
    tile_mask: Option<&Mask>,
) {
    let mid_y = rect.center_y();
    let hinge_y = mid_y - spec.hinge_height * 0.5;
    fill_rect_solid(
        pixmap,
        rect.x,
        hinge_y,
        rect.width,
        spec.hinge_height,
        hinge_color,
        tile_mask,
    );

    if spec.chrome.hinge_catchlight_alpha > 0 && rect.height >= 80.0 {
        let alpha = (f32::from(spec.chrome.hinge_catchlight_alpha) * spec.brightness)
            .round()
            .clamp(0.0, 255.0) as u8;
        if alpha > 0 {
            fill_rect_solid(
                pixmap,
                rect.x,
                hinge_y + spec.hinge_height,
                rect.width,
                1.0,
                Color::from_rgba8(255, 255, 255, alpha),
                tile_mask,
            );
        }
    }
}

/// Renders an animated tile (`FlipTopFolding`, `FlipBottomUnfolding`, or `Crossfade`) via
/// cached local offscreen tile pixmaps on [`RenderSurface`] for zero per-frame allocations,
/// pixel-exact alignment with static tiles, and continuous shadow/lighting across the `140ms` fold.
fn draw_animated_tile(
    surface: &mut RenderSurface,
    tile_idx: usize,
    rect: RectF,
    prev_spec: &TileDrawSpec<'_>,
    curr_spec: &TileDrawSpec<'_>,
    phase: TransitionPhase,
) {
    if matches!(phase, TransitionPhase::Idle) {
        draw_static_tile(surface.pixmap_mut(), rect, curr_spec, true);
        return;
    }

    let local_w = rect.width.round().max(2.0) as u32;
    let local_h = rect.height.round().max(2.0) as u32;
    let local_rect = RectF::new(0.0, 0.0, local_w as f32, local_h as f32);

    let (dst, scratch_opt) =
        surface.split_flap_buffers(tile_idx, local_w, local_h, curr_spec.corner_radius);
    let Some(scratch) = scratch_opt else {
        draw_static_tile(dst, rect, curr_spec, true);
        return;
    };

    let old_key = TileFaceKey {
        skin_id: prev_spec.skin_id,
        digits: prev_spec.digits.to_owned(),
        meridiem: prev_spec.meridiem,
        brightness_bits: prev_spec.brightness.to_bits(),
        width: local_w,
        height: local_h,
    };
    if scratch.cached_old_key.as_ref() != Some(&old_key) {
        scratch.old_tile.fill(Color::TRANSPARENT);
        draw_static_tile(&mut scratch.old_tile, local_rect, prev_spec, false);
        scratch.cached_old_key = Some(old_key);
    }

    let new_key = TileFaceKey {
        skin_id: curr_spec.skin_id,
        digits: curr_spec.digits.to_owned(),
        meridiem: curr_spec.meridiem,
        brightness_bits: curr_spec.brightness.to_bits(),
        width: local_w,
        height: local_h,
    };
    if scratch.cached_new_key.as_ref() != Some(&new_key) {
        scratch.new_tile.fill(Color::TRANSPARENT);
        draw_static_tile(&mut scratch.new_tile, local_rect, curr_spec, false);
        scratch.cached_new_key = Some(new_key);
    }

    let dst_x = rect.x.round() as i32;
    let dst_y = rect.y.round() as i32;
    let half_h = local_rect.height * 0.5;
    let hinge_rgb = curr_spec.palette.hinge.unwrap_or(curr_spec.palette.canvas);
    let hinge_color = dimmed_skia(hinge_rgb, curr_spec.brightness, 255);

    scratch.composed.fill(Color::TRANSPARENT);

    match phase {
        TransitionPhase::Idle => {
            draw_static_tile(dst, rect, curr_spec, true);
            return;
        }
        TransitionPhase::Crossfade { opacity } => {
            let alpha = crate::skins::smoothstep(opacity);
            scratch.composed.draw_pixmap(
                0,
                0,
                scratch.old_tile.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
            if alpha > 0.0 {
                let paint = PixmapPaint {
                    opacity: alpha,
                    quality: FilterQuality::Nearest,
                    ..PixmapPaint::default()
                };
                scratch.composed.draw_pixmap(
                    0,
                    0,
                    scratch.new_tile.as_ref(),
                    &paint,
                    Transform::identity(),
                    None,
                );
            }
            draw_hinge_seam(
                &mut scratch.composed,
                local_rect,
                curr_spec,
                hinge_color,
                scratch.tile_mask.as_ref(),
            );
        }
        TransitionPhase::FlipTopFolding { eased, .. } => {
            // Static background: NEW top half revealed behind falling flap + OLD bottom half below
            scratch.composed.draw_pixmap(
                0,
                0,
                scratch.new_tile.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                scratch.top_mask.as_ref(),
            );
            scratch.composed.draw_pixmap(
                0,
                0,
                scratch.old_tile.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                scratch.bot_mask.as_ref(),
            );

            // Subtle cast shadow falling onto lower half near the center hinge (peaks at 140ms)
            let cast_h = (half_h * 0.44 * eased).max(1.0);
            let cast_alpha =
                (curr_spec.chrome.fold_cast_shadow_alpha * eased * curr_spec.brightness)
                    .round()
                    .clamp(0.0, 255.0) as u8;
            if cast_alpha > 0 {
                draw_hinge_cast_shadow(
                    &mut scratch.composed,
                    local_rect,
                    half_h,
                    cast_h,
                    cast_alpha,
                    scratch.tile_mask.as_ref(),
                );
            }

            // Active falling upper flap: OLD top half foreshortened smoothly into the center hinge
            let scale_y = (1.0 - eased).clamp(0.0, 1.0);
            if scale_y > 0.002 {
                scratch.flap.fill(Color::TRANSPARENT);
                scratch.flap.draw_pixmap(
                    0,
                    0,
                    scratch.old_tile.as_ref(),
                    &PixmapPaint::default(),
                    Transform::identity(),
                    scratch.top_mask.as_ref(),
                );
                let shade_alpha = (curr_spec.chrome.top_flap_shade_alpha * eased)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                tint_flap_source_atop(&mut scratch.flap, shade_alpha);

                let flap_xform =
                    Transform::from_row(1.0, 0.0, 0.0, scale_y, 0.0, half_h * (1.0 - scale_y));
                let flap_paint = PixmapPaint {
                    quality: FilterQuality::Bilinear,
                    ..PixmapPaint::default()
                };
                scratch.composed.draw_pixmap(
                    0,
                    0,
                    scratch.flap.as_ref(),
                    &flap_paint,
                    flap_xform,
                    None,
                );

                // Subtle rim catchlight along the top leading edge as the flap tilts toward 90°
                let edge_y = half_h * (1.0 - scale_y);
                let rim_alpha = (22.0 * (eased * (1.0 - eased) * 4.0) * curr_spec.brightness)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                if rim_alpha > 0 {
                    fill_rect_solid(
                        &mut scratch.composed,
                        0.0,
                        edge_y,
                        local_rect.width,
                        1.0,
                        Color::from_rgba8(255, 255, 255, rim_alpha),
                        scratch.tile_mask.as_ref(),
                    );
                }
            }

            draw_hinge_seam(
                &mut scratch.composed,
                local_rect,
                curr_spec,
                hinge_color,
                scratch.tile_mask.as_ref(),
            );
        }
        TransitionPhase::FlipBottomUnfolding { eased, .. } => {
            // Static background: NEW top half + OLD bottom half being covered by unfolding new flap
            scratch.composed.draw_pixmap(
                0,
                0,
                scratch.new_tile.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                scratch.top_mask.as_ref(),
            );
            scratch.composed.draw_pixmap(
                0,
                0,
                scratch.old_tile.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                scratch.bot_mask.as_ref(),
            );

            // Continue and smoothly decay the lower-half cast shadow across the 140ms midpoint
            // so the lower half never flashes bright when switching from folding to unfolding.
            let remaining = (1.0 - eased).clamp(0.0, 1.0);
            let cast_h = (half_h * 0.44 * (0.35 + 0.65 * remaining)).max(1.0);
            let cast_alpha =
                (curr_spec.chrome.fold_cast_shadow_alpha * remaining * curr_spec.brightness)
                    .round()
                    .clamp(0.0, 255.0) as u8;
            if cast_alpha > 0 {
                draw_hinge_cast_shadow(
                    &mut scratch.composed,
                    local_rect,
                    half_h,
                    cast_h,
                    cast_alpha,
                    scratch.tile_mask.as_ref(),
                );
            }

            // Active unfolding lower flap: NEW bottom half expanding downward from center hinge
            let scale_y = eased.clamp(0.0, 1.0);
            if scale_y > 0.002 {
                // Soft trailing shadow immediately beneath the descending lower flap edge
                let flap_bottom_y = half_h + half_h * scale_y;
                let trail_h = (half_h * 0.16 * remaining).max(1.0);
                let trail_alpha = (curr_spec.chrome.fold_cast_shadow_alpha
                    * 0.55
                    * remaining
                    * curr_spec.brightness)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                if trail_alpha > 0 && flap_bottom_y < local_rect.height {
                    draw_hinge_cast_shadow(
                        &mut scratch.composed,
                        local_rect,
                        flap_bottom_y,
                        trail_h.min(local_rect.height - flap_bottom_y),
                        trail_alpha,
                        scratch.tile_mask.as_ref(),
                    );
                }

                scratch.flap.fill(Color::TRANSPARENT);
                scratch.flap.draw_pixmap(
                    0,
                    0,
                    scratch.new_tile.as_ref(),
                    &PixmapPaint::default(),
                    Transform::identity(),
                    scratch.bot_mask.as_ref(),
                );
                let shade_alpha = (curr_spec.chrome.bottom_flap_shade_alpha * remaining)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                tint_flap_source_atop(&mut scratch.flap, shade_alpha);

                let flap_xform =
                    Transform::from_row(1.0, 0.0, 0.0, scale_y, 0.0, half_h * (1.0 - scale_y));
                let flap_paint = PixmapPaint {
                    quality: FilterQuality::Bilinear,
                    ..PixmapPaint::default()
                };
                scratch.composed.draw_pixmap(
                    0,
                    0,
                    scratch.flap.as_ref(),
                    &flap_paint,
                    flap_xform,
                    None,
                );
            }

            draw_hinge_seam(
                &mut scratch.composed,
                local_rect,
                curr_spec,
                hinge_color,
                scratch.tile_mask.as_ref(),
            );
        }
    }

    dst.draw_pixmap(
        dst_x,
        dst_y,
        scratch.composed.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );
}

/// Darkens only the opaque pixels of a flap pixmap using `BlendMode::SourceAtop`.
fn tint_flap_source_atop(flap: &mut Pixmap, darkness_alpha: u8) {
    if darkness_alpha == 0 {
        return;
    }
    if let Some(rect) = Rect::from_xywh(0.0, 0.0, flap.width() as f32, flap.height() as f32) {
        let mut paint = Paint {
            blend_mode: BlendMode::SourceAtop,
            ..Paint::default()
        };
        paint.set_color(Color::from_rgba8(0, 0, 0, darkness_alpha));
        flap.fill_rect(rect, &paint, Transform::identity(), None);
    }
}

/// Draws a soft vertical shadow gradient immediately beneath the hinge line during top-flap fold.
fn draw_hinge_cast_shadow(
    pixmap: &mut Pixmap,
    rect: RectF,
    hinge_y: f32,
    height: f32,
    top_alpha: u8,
    mask: Option<&Mask>,
) {
    let Some(band) = Rect::from_xywh(rect.x, hinge_y, rect.width, height) else {
        return;
    };
    let mut paint = Paint::default();
    if let Some(grad) = LinearGradient::new(
        Point::from_xy(rect.x, hinge_y),
        Point::from_xy(rect.x, hinge_y + height),
        vec![
            GradientStop::new(0.0, Color::from_rgba8(0, 0, 0, top_alpha)),
            GradientStop::new(1.0, Color::from_rgba8(0, 0, 0, 0)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        paint.shader = grad;
        pixmap.fill_rect(band, &paint, Transform::identity(), mask);
    }
}

fn draw_date_caption(
    pixmap: &mut Pixmap,
    layout: &SplitFlapLayout,
    frame: &RenderFrame,
    palette: &SkinPalette,
    brightness: f32,
) {
    let (Some(date_text), Some((cx, cy))) =
        (frame.current.date_text.as_deref(), layout.date_center)
    else {
        return;
    };

    let max_width = layout.date_bounds.map(|b| b.width);
    let date_color = dimmed_skia(palette.secondary, brightness, 230);
    draw_text_centered(
        pixmap,
        date_text,
        cx,
        cy,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: layout.date_cap_height,
            tracking_ratio: 0.04,
            max_width,
            color: date_color,
        },
        None,
    );
}
