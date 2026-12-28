//! **Retro Amber Digital** clock skin (`retro_amber`).
//!
//! Custom pure-Rust vector-drawn chamfered 7-segment display rendered directly in `tiny-skia`
//! with unlit ghost segments (`#2A1E0A`), subtle amber phosphor halo (`#F59E0B`), bright active
//! segments (`#FFB000`), and a recessed dark-glass bezel (`#14100A` / `#231B0E`).

use plokplok_core::{
    AppConfig, ClockSkin, ClockSnapshot, RgbColor, SkinId, TimeFormat, TransitionPhase,
};
use tiny_skia::{LineCap, LineJoin, Mask, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

use crate::color::dimmed_skia;
use crate::engine::RenderFrame;
use crate::fonts::{FontRole, TextStyle, draw_text_centered, draw_text_top_left};
use crate::layout::{
    BASE_VIEWPORT_FILL_RATIO, Orientation, RectF, clamp_oled_shift, viewport_and_safe_bounds,
};
use crate::shapes::{
    create_path_mask, fill_circle_solid, fill_path_solid, rounded_rect_path, stroke_path_solid,
};
use crate::skins::{RenderableClockSkin, smoothstep};
use crate::surface::RenderSurface;

// 7-segment bit positions:
//   --A--
//  |     |
//  F     B
//  |     |
//   --G--
//  |     |
//  E     C
//  |     |
//   --D--
const SEG_A: u8 = 1 << 0;
const SEG_B: u8 = 1 << 1;
const SEG_C: u8 = 1 << 2;
const SEG_D: u8 = 1 << 3;
const SEG_E: u8 = 1 << 4;
const SEG_F: u8 = 1 << 5;
const SEG_G: u8 = 1 << 6;
const ALL_SEGMENTS: u8 = SEG_A | SEG_B | SEG_C | SEG_D | SEG_E | SEG_F | SEG_G;

const DIGIT_ASPECT: f32 = 0.56;
const DIGIT_PAIR_GAP: f32 = 0.14;
const COLON_SLOT_W: f32 = 0.26;

/// Returns the canonical 7-segment bitmask for ASCII digit `'0'..='9'` (`0` for blank/space).
pub const fn segment_mask_for_digit(ch: char) -> u8 {
    match ch {
        '0' => SEG_A | SEG_B | SEG_C | SEG_D | SEG_E | SEG_F,
        '1' => SEG_B | SEG_C,
        '2' => SEG_A | SEG_B | SEG_G | SEG_E | SEG_D,
        '3' => SEG_A | SEG_B | SEG_G | SEG_C | SEG_D,
        '4' => SEG_F | SEG_G | SEG_B | SEG_C,
        '5' => SEG_A | SEG_F | SEG_G | SEG_C | SEG_D,
        '6' => SEG_A | SEG_F | SEG_G | SEG_E | SEG_D | SEG_C,
        '7' => SEG_A | SEG_B | SEG_C,
        '8' => ALL_SEGMENTS,
        '9' => SEG_A | SEG_B | SEG_C | SEG_D | SEG_F | SEG_G,
        _ => 0,
    }
}

/// Builds a crisp chamfered hexagonal vector path for segment `seg_idx` (`0..=6`) inside `cell`.
fn build_segment_path(cell: RectF, seg_idx: usize) -> Option<Path> {
    let x0 = cell.x;
    let y0 = cell.y;
    let x1 = cell.right();
    let y1 = cell.bottom();
    let mid_y = cell.center_y();

    let t = (cell.width * 0.19).clamp(1.2, cell.height * 0.14);
    let half_t = t * 0.5;
    let g = (t * 0.16).max(0.5);
    let c = t * 0.18;
    let bevel = t * 0.88;

    let mut pb = PathBuilder::new();
    match seg_idx {
        // A: top horizontal bar
        0 => {
            pb.move_to(x0 + g + c, y0);
            pb.line_to(x1 - g - c, y0);
            pb.line_to(x1 - g - bevel, y0 + t);
            pb.line_to(x0 + g + bevel, y0 + t);
        }
        // B: upper-right vertical bar
        1 => {
            pb.move_to(x1, y0 + g + c);
            pb.line_to(x1, mid_y - g - half_t * 0.7);
            pb.line_to(x1 - half_t, mid_y - g * 0.4);
            pb.line_to(x1 - t, mid_y - g - half_t);
            pb.line_to(x1 - t, y0 + g + bevel);
        }
        // C: lower-right vertical bar
        2 => {
            pb.move_to(x1 - half_t, mid_y + g * 0.4);
            pb.line_to(x1, mid_y + g + half_t * 0.7);
            pb.line_to(x1, y1 - g - c);
            pb.line_to(x1 - t, y1 - g - bevel);
            pb.line_to(x1 - t, mid_y + g + half_t);
        }
        // D: bottom horizontal bar
        3 => {
            pb.move_to(x0 + g + bevel, y1 - t);
            pb.line_to(x1 - g - bevel, y1 - t);
            pb.line_to(x1 - g - c, y1);
            pb.line_to(x0 + g + c, y1);
        }
        // E: lower-left vertical bar
        4 => {
            pb.move_to(x0 + half_t, mid_y + g * 0.4);
            pb.line_to(x0 + t, mid_y + g + half_t);
            pb.line_to(x0 + t, y1 - g - bevel);
            pb.line_to(x0, y1 - g - c);
            pb.line_to(x0, mid_y + g + half_t * 0.7);
        }
        // F: upper-left vertical bar
        5 => {
            pb.move_to(x0, y0 + g + c);
            pb.line_to(x0 + t, y0 + g + bevel);
            pb.line_to(x0 + t, mid_y - g - half_t);
            pb.line_to(x0 + half_t, mid_y - g * 0.4);
            pb.line_to(x0, mid_y - g - half_t * 0.7);
        }
        // G: center horizontal hexagon bar
        6 => {
            pb.move_to(x0 + g + half_t * 0.85, mid_y);
            pb.line_to(x0 + g + t, mid_y - half_t);
            pb.line_to(x1 - g - t, mid_y - half_t);
            pb.line_to(x1 - g - half_t * 0.85, mid_y);
            pb.line_to(x1 - g - t, mid_y + half_t);
            pb.line_to(x0 + g + t, mid_y + half_t);
        }
        _ => return None,
    }
    pb.close();
    pb.finish()
}

/// **Retro Amber Digital** 7-segment desk clock skin.
#[derive(Debug, Clone, Copy, Default)]
pub struct RetroAmberSkin;

impl ClockSkin for RetroAmberSkin {
    fn id(&self) -> SkinId {
        SkinId::RetroAmber
    }
}

impl RenderableClockSkin for RetroAmberSkin {
    fn render(&self, surface: &mut RenderSurface, frame: &RenderFrame) {
        let blend = match frame.transition.phase {
            TransitionPhase::Crossfade { opacity } if opacity <= 0.0 => 0.0,
            TransitionPhase::Crossfade { opacity } if opacity < 1.0 => smoothstep(opacity),
            _ => 1.0,
        };
        draw_retro_amber_interpolated(
            surface.pixmap_mut(),
            &frame.previous,
            &frame.current,
            &frame.config,
            blend,
        );
    }
}

struct AmberColors {
    ghost_rgb: RgbColor,
    lit_rgb: RgbColor,
    glow_rgb: RgbColor,
    brightness: f32,
    ghost: tiny_skia::Color,
    lit: tiny_skia::Color,
    glow_outer: tiny_skia::Color,
    glow_inner: tiny_skia::Color,
    secondary: tiny_skia::Color,
}

#[inline]
fn lerp_rgb(a: RgbColor, b: RgbColor, t: f32) -> RgbColor {
    let k = t.clamp(0.0, 1.0);
    let blend = |c0: u8, c1: u8| -> u8 {
        (f32::from(c0) + (f32::from(c1) - f32::from(c0)) * k)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    RgbColor::new(blend(a.r, b.r), blend(a.g, b.g), blend(a.b, b.b))
}

/// Renders a single 7-segment digit cell with smooth per-segment phosphor intensity interpolation.
///
/// Segments that remain lit across `prev_ch -> curr_ch` stay locked at `1.0` intensity (zero
/// dimming or flicker), while turning-on/off segments transition smoothly between unlit ghost
/// and bright amber phosphor in a single pass with zero intermediate pixmap allocations.
fn draw_seven_seg_digit(
    pixmap: &mut Pixmap,
    cell: RectF,
    prev_ch: Option<char>,
    curr_ch: Option<char>,
    blend: f32,
    colors: &AmberColors,
    bezel_mask: Option<&Mask>,
) {
    let prev_mask = prev_ch.map_or(0, segment_mask_for_digit);
    let curr_mask = curr_ch.map_or(0, segment_mask_for_digit);
    let seg_t = (cell.width * 0.19).clamp(1.2, cell.height * 0.14);

    let mut intensities = [0.0_f32; 7];
    let mut any_lit = false;
    for (seg_idx, slot) in intensities.iter_mut().enumerate() {
        let bit = 1 << seg_idx;
        let prev_lit = (prev_mask & bit) != 0;
        let curr_lit = (curr_mask & bit) != 0;
        let intensity = match (prev_lit, curr_lit) {
            (false, false) => 0.0,
            (true, true) => 1.0,
            (true, false) => 1.0 - blend,
            (false, true) => blend,
        };
        *slot = intensity;
        if intensity > 0.005 {
            any_lit = true;
        }
    }

    // 1. Always render all 7 unlit ghost segments first.
    for seg_idx in 0..7 {
        if let Some(path) = build_segment_path(cell, seg_idx) {
            fill_path_solid(pixmap, &path, colors.ghost, bezel_mask);
        }
    }

    if !any_lit {
        return;
    }

    // 2. Subtle two-pass phosphor amber halo scaled smoothly by each segment's intensity.
    let outer_stroke = Stroke {
        width: (seg_t * 1.10).max(1.2),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    let inner_stroke = Stroke {
        width: (seg_t * 0.50).max(0.8),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };

    for (seg_idx, &intensity) in intensities.iter().enumerate() {
        if intensity <= 0.005 {
            continue;
        }
        let Some(path) = build_segment_path(cell, seg_idx) else {
            continue;
        };

        let outer_alpha = (22.0 * intensity).round().clamp(0.0, 255.0) as u8;
        if outer_alpha > 0 {
            let mut outer_paint = Paint {
                anti_alias: true,
                ..Paint::default()
            };
            outer_paint.set_color(dimmed_skia(colors.glow_rgb, colors.brightness, outer_alpha));
            pixmap.stroke_path(
                &path,
                &outer_paint,
                &outer_stroke,
                Transform::identity(),
                bezel_mask,
            );
        }

        let inner_alpha = (44.0 * intensity).round().clamp(0.0, 255.0) as u8;
        if inner_alpha > 0 {
            let mut inner_paint = Paint {
                anti_alias: true,
                ..Paint::default()
            };
            inner_paint.set_color(dimmed_skia(colors.glow_rgb, colors.brightness, inner_alpha));
            pixmap.stroke_path(
                &path,
                &inner_paint,
                &inner_stroke,
                Transform::identity(),
                bezel_mask,
            );
        }
    }

    // 3. Crisp bright chamfered amber segments on top (interpolating cleanly from ghost to lit).
    for (seg_idx, &intensity) in intensities.iter().enumerate() {
        if intensity <= 0.005 {
            continue;
        }
        if let Some(path) = build_segment_path(cell, seg_idx) {
            let seg_color = if intensity >= 0.995 {
                colors.lit
            } else {
                dimmed_skia(
                    lerp_rgb(colors.ghost_rgb, colors.lit_rgb, intensity),
                    colors.brightness,
                    255,
                )
            };
            fill_path_solid(pixmap, &path, seg_color, bezel_mask);
        }
    }
}

fn draw_glowing_pip(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    r: f32,
    colors: &AmberColors,
    mask: Option<&Mask>,
) {
    fill_circle_solid(pixmap, cx, cy, r * 2.1, colors.glow_outer, mask);
    fill_circle_solid(pixmap, cx, cy, r * 1.45, colors.glow_inner, mask);
    fill_circle_solid(pixmap, cx, cy, r, colors.lit, mask);
}

type DigitPair = [Option<char>; 2];

fn hour_pair_chars(snapshot: &ClockSnapshot, format: TimeFormat) -> DigitPair {
    match format {
        TimeFormat::Hour12 if snapshot.hour_display < 10 => {
            // Blank leading tens slot shows unlit ghost 8 (authentic vintage digital desk clock).
            [None, snapshot.hour_text.chars().next()]
        }
        _ => {
            let mut it = snapshot.hour_padded.chars();
            [it.next(), it.next()]
        }
    }
}

fn two_digit_chars(text: &str) -> DigitPair {
    let mut it = text.chars();
    [it.next(), it.next()]
}

fn draw_retro_amber_interpolated(
    pixmap: &mut Pixmap,
    previous: &ClockSnapshot,
    current: &ClockSnapshot,
    config: &AppConfig,
    blend: f32,
) {
    let blend = blend.clamp(0.0, 1.0);
    let snapshot = if blend <= 0.0 { previous } else { current };
    let palette = SkinId::RetroAmber.palette();
    let brightness = config.brightness_factor();

    pixmap.fill(dimmed_skia(palette.canvas, brightness, 255));

    let bezel_fill = dimmed_skia(
        palette.tile_flat.unwrap_or(RgbColor::from_hex(0x14100A)),
        brightness,
        255,
    );
    let bezel_border = dimmed_skia(
        palette.border.unwrap_or(RgbColor::from_hex(0x231B0E)),
        brightness,
        255,
    );
    let ghost_rgb = palette
        .ghost_segment
        .unwrap_or(RgbColor::from_hex(0x2A1E0A));
    let glow_rgb = palette.accent.unwrap_or(RgbColor::from_hex(0xF59E0B));

    let colors = AmberColors {
        ghost_rgb,
        lit_rgb: palette.primary,
        glow_rgb,
        brightness,
        ghost: dimmed_skia(ghost_rgb, brightness, 255),
        lit: dimmed_skia(palette.primary, brightness, 255),
        glow_outer: dimmed_skia(glow_rgb, brightness, 22),
        glow_inner: dimmed_skia(glow_rgb, brightness, 44),
        secondary: dimmed_skia(palette.secondary, brightness, 255),
    };

    let (viewport, safe_bounds) = viewport_and_safe_bounds(pixmap.width(), pixmap.height());
    let orientation = Orientation::from_dimensions(pixmap.width(), pixmap.height());
    let has_seconds = snapshot.seconds_visible;
    let has_date = snapshot.date_text.is_some();

    let prev_hour_chars = hour_pair_chars(previous, config.time_format);
    let prev_min_chars = two_digit_chars(&previous.minute_text);
    let prev_sec_chars = two_digit_chars(&previous.second_text);

    let curr_hour_chars = hour_pair_chars(current, config.time_format);
    let curr_min_chars = two_digit_chars(&current.minute_text);
    let curr_sec_chars = two_digit_chars(&current.second_text);

    let pairs: Vec<(DigitPair, DigitPair)> = if has_seconds {
        vec![
            (prev_hour_chars, curr_hour_chars),
            (prev_min_chars, curr_min_chars),
            (prev_sec_chars, curr_sec_chars),
        ]
    } else {
        vec![
            (prev_hour_chars, curr_hour_chars),
            (prev_min_chars, curr_min_chars),
        ]
    };

    let unit_pair_w = 2.0 * DIGIT_ASPECT + DIGIT_PAIR_GAP;
    let unit_pad_x = 0.28;
    let unit_pad_y = 0.30;
    let unit_date_gap = 0.14;
    let unit_date_h = 0.16;

    match orientation {
        Orientation::Landscape => {
            let pair_count = pairs.len() as f32;
            let colon_count = (pairs.len() - 1) as f32;
            let unit_bezel_w =
                pair_count * unit_pair_w + colon_count * COLON_SLOT_W + 2.0 * unit_pad_x;
            let unit_bezel_h = 1.0 + 2.0 * unit_pad_y;
            let unit_cluster_h = unit_bezel_h
                + if has_date {
                    unit_date_gap + unit_date_h
                } else {
                    0.0
                };

            let base_dh = ((viewport.width * BASE_VIEWPORT_FILL_RATIO) / unit_bezel_w)
                .min((viewport.height * BASE_VIEWPORT_FILL_RATIO) / unit_cluster_h);
            let max_safe_dh =
                (safe_bounds.width / unit_bezel_w).min(safe_bounds.height / unit_cluster_h);
            let digit_h = (base_dh * config.scale_factor()).min(max_safe_dh).max(12.0);
            let digit_w = digit_h * DIGIT_ASPECT;
            let pair_gap = digit_h * DIGIT_PAIR_GAP;
            let colon_w = digit_h * COLON_SLOT_W;
            let pad_x = digit_h * unit_pad_x;
            let pad_y = digit_h * unit_pad_y;

            let bezel_w = unit_bezel_w * digit_h;
            let bezel_h = unit_bezel_h * digit_h;
            let date_gap = if has_date {
                digit_h * unit_date_gap
            } else {
                0.0
            };
            let date_cap_h = (digit_h * unit_date_h).max(6.0);
            let cluster_h = bezel_h + if has_date { date_gap + date_cap_h } else { 0.0 };

            let (shift_x, shift_y) = clamp_oled_shift(
                viewport,
                safe_bounds,
                bezel_w,
                cluster_h,
                snapshot.pixel_shift,
            );

            let bezel_x = safe_bounds.center_x() - bezel_w * 0.5 + shift_x;
            let bezel_y = safe_bounds.center_y() - cluster_h * 0.5 + shift_y;
            let bezel_rect = RectF::new(bezel_x, bezel_y, bezel_w, bezel_h);
            let bezel_r = (bezel_h * 0.10).max(2.0);
            let border_w = (bezel_h * 0.008).clamp(1.0, 2.5);

            let bezel_mask = draw_glass_bezel(
                pixmap,
                bezel_rect,
                bezel_r,
                border_w,
                bezel_fill,
                bezel_border,
            );

            // Optional AM/PM indicator in top-left inside glass bezel
            if let Some(meridiem) = snapshot.meridiem {
                let m_cap = (digit_h * 0.11).max(4.5);
                draw_text_top_left(
                    pixmap,
                    meridiem.as_str(),
                    bezel_rect.x + pad_x * 0.42,
                    bezel_rect.y + pad_y * 0.28,
                    TextStyle {
                        role: FontRole::UiSans,
                        cap_height: m_cap,
                        tracking_ratio: 0.08,
                        max_width: Some(bezel_w * 0.20),
                        color: colors.secondary,
                    },
                    bezel_mask.as_ref(),
                );
            }

            let mut cursor_x = bezel_rect.x + pad_x;
            let digit_y = bezel_rect.y + pad_y;
            for (idx, (prev_pair, curr_pair)) in pairs.iter().enumerate() {
                let left_cell = RectF::new(cursor_x, digit_y, digit_w, digit_h);
                let right_cell =
                    RectF::new(cursor_x + digit_w + pair_gap, digit_y, digit_w, digit_h);
                draw_seven_seg_digit(
                    pixmap,
                    left_cell,
                    prev_pair[0],
                    curr_pair[0],
                    blend,
                    &colors,
                    bezel_mask.as_ref(),
                );
                draw_seven_seg_digit(
                    pixmap,
                    right_cell,
                    prev_pair[1],
                    curr_pair[1],
                    blend,
                    &colors,
                    bezel_mask.as_ref(),
                );
                cursor_x += 2.0 * digit_w + pair_gap;

                if idx + 1 < pairs.len() {
                    let colon_cx = cursor_x + colon_w * 0.5;
                    let cy = digit_y + digit_h * 0.5;
                    let pip_r = (digit_w * 0.095).max(1.2);
                    let pip_off = digit_h * 0.21;
                    draw_glowing_pip(
                        pixmap,
                        colon_cx,
                        cy - pip_off,
                        pip_r,
                        &colors,
                        bezel_mask.as_ref(),
                    );
                    draw_glowing_pip(
                        pixmap,
                        colon_cx,
                        cy + pip_off,
                        pip_r,
                        &colors,
                        bezel_mask.as_ref(),
                    );
                    cursor_x += colon_w;
                }
            }

            if let Some(date_text) = snapshot.date_text.as_deref() {
                let date_cy = bezel_rect.bottom() + date_gap + date_cap_h * 0.5;
                draw_text_centered(
                    pixmap,
                    date_text,
                    bezel_rect.center_x(),
                    date_cy,
                    TextStyle {
                        role: FontRole::UiSans,
                        cap_height: date_cap_h,
                        tracking_ratio: 0.06,
                        max_width: Some(bezel_w),
                        color: colors.secondary,
                    },
                    None,
                );
            }
        }
        Orientation::Portrait => {
            let row_count = pairs.len() as f32;
            let unit_row_gap = 0.24;
            let unit_bezel_w = unit_pair_w + 2.0 * unit_pad_x;
            let unit_bezel_h = row_count + (row_count - 1.0) * unit_row_gap + 2.0 * unit_pad_y;
            let unit_cluster_h = unit_bezel_h
                + if has_date {
                    unit_date_gap + unit_date_h
                } else {
                    0.0
                };

            let base_dh = ((viewport.width * BASE_VIEWPORT_FILL_RATIO) / unit_bezel_w)
                .min((viewport.height * BASE_VIEWPORT_FILL_RATIO) / unit_cluster_h);
            let max_safe_dh =
                (safe_bounds.width / unit_bezel_w).min(safe_bounds.height / unit_cluster_h);
            let digit_h = (base_dh * config.scale_factor()).min(max_safe_dh).max(12.0);
            let digit_w = digit_h * DIGIT_ASPECT;
            let pair_gap = digit_h * DIGIT_PAIR_GAP;
            let row_gap = digit_h * unit_row_gap;
            let pad_x = digit_h * unit_pad_x;
            let pad_y = digit_h * unit_pad_y;

            let bezel_w = unit_bezel_w * digit_h;
            let bezel_h = unit_bezel_h * digit_h;
            let date_gap = if has_date {
                digit_h * unit_date_gap
            } else {
                0.0
            };
            let date_cap_h = (digit_h * unit_date_h).max(6.0);
            let cluster_h = bezel_h + if has_date { date_gap + date_cap_h } else { 0.0 };

            let (shift_x, shift_y) = clamp_oled_shift(
                viewport,
                safe_bounds,
                bezel_w,
                cluster_h,
                snapshot.pixel_shift,
            );

            let bezel_x = safe_bounds.center_x() - bezel_w * 0.5 + shift_x;
            let bezel_y = safe_bounds.center_y() - cluster_h * 0.5 + shift_y;
            let bezel_rect = RectF::new(bezel_x, bezel_y, bezel_w, bezel_h);
            let bezel_r = (bezel_w * 0.08).max(2.0);
            let border_w = (bezel_w * 0.008).clamp(1.0, 2.5);

            let bezel_mask = draw_glass_bezel(
                pixmap,
                bezel_rect,
                bezel_r,
                border_w,
                bezel_fill,
                bezel_border,
            );

            if let Some(meridiem) = snapshot.meridiem {
                let m_cap = (digit_h * 0.11).max(4.5);
                draw_text_top_left(
                    pixmap,
                    meridiem.as_str(),
                    bezel_rect.x + pad_x * 0.42,
                    bezel_rect.y + pad_y * 0.30,
                    TextStyle {
                        role: FontRole::UiSans,
                        cap_height: m_cap,
                        tracking_ratio: 0.08,
                        max_width: Some(bezel_w * 0.35),
                        color: colors.secondary,
                    },
                    bezel_mask.as_ref(),
                );
            }

            let left_x = bezel_rect.x + pad_x;
            let mut cursor_y = bezel_rect.y + pad_y;
            for (idx, (prev_pair, curr_pair)) in pairs.iter().enumerate() {
                let left_cell = RectF::new(left_x, cursor_y, digit_w, digit_h);
                let right_cell =
                    RectF::new(left_x + digit_w + pair_gap, cursor_y, digit_w, digit_h);
                draw_seven_seg_digit(
                    pixmap,
                    left_cell,
                    prev_pair[0],
                    curr_pair[0],
                    blend,
                    &colors,
                    bezel_mask.as_ref(),
                );
                draw_seven_seg_digit(
                    pixmap,
                    right_cell,
                    prev_pair[1],
                    curr_pair[1],
                    blend,
                    &colors,
                    bezel_mask.as_ref(),
                );
                cursor_y += digit_h;

                if idx + 1 < pairs.len() {
                    let sep_y = cursor_y + row_gap * 0.5;
                    let pip_r = (digit_w * 0.075).max(1.2);
                    let pip_dx = digit_w * 0.24;
                    draw_glowing_pip(
                        pixmap,
                        bezel_rect.center_x() - pip_dx,
                        sep_y,
                        pip_r,
                        &colors,
                        bezel_mask.as_ref(),
                    );
                    draw_glowing_pip(
                        pixmap,
                        bezel_rect.center_x() + pip_dx,
                        sep_y,
                        pip_r,
                        &colors,
                        bezel_mask.as_ref(),
                    );
                    cursor_y += row_gap;
                }
            }

            if let Some(date_text) = snapshot.date_text.as_deref() {
                let date_cy = bezel_rect.bottom() + date_gap + date_cap_h * 0.5;
                draw_text_centered(
                    pixmap,
                    date_text,
                    bezel_rect.center_x(),
                    date_cy,
                    TextStyle {
                        role: FontRole::UiSans,
                        cap_height: date_cap_h,
                        tracking_ratio: 0.06,
                        max_width: Some(bezel_w),
                        color: colors.secondary,
                    },
                    None,
                );
            }
        }
    }
}

fn draw_glass_bezel(
    pixmap: &mut Pixmap,
    rect: RectF,
    radius: f32,
    border_width: f32,
    fill: tiny_skia::Color,
    border: tiny_skia::Color,
) -> Option<Mask> {
    let bezel_path = rounded_rect_path(rect.x, rect.y, rect.width, rect.height, radius)?;
    fill_path_solid(pixmap, &bezel_path, fill, None);

    let inset = border_width * 0.5;
    if let Some(rim_path) = rounded_rect_path(
        rect.x + inset,
        rect.y + inset,
        (rect.width - border_width).max(1.0),
        (rect.height - border_width).max(1.0),
        (radius - inset).max(0.5),
    ) {
        stroke_path_solid(pixmap, &rim_path, border_width, border, None);
    }

    create_path_mask(pixmap.width(), pixmap.height(), &bezel_path)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn seven_segment_masks_for_0_through_9_are_unique_and_valid() {
        let mut seen = HashSet::new();
        let cell = RectF::new(10.0, 10.0, 112.0, 200.0);

        for digit in '0'..='9' {
            let mask = segment_mask_for_digit(digit);
            assert_ne!(mask, 0, "digit '{digit}' must illuminate segments");
            assert!(
                seen.insert(mask),
                "digit '{digit}' had duplicate 7-segment mask {mask:#09b}"
            );
            for seg_idx in 0..7 {
                assert!(
                    build_segment_path(cell, seg_idx).is_some(),
                    "segment {seg_idx} failed to produce vector path"
                );
            }
        }

        // '8' illuminates all 7 segments; '1' illuminates strictly B and C
        assert_eq!(segment_mask_for_digit('8'), ALL_SEGMENTS);
        assert_eq!(segment_mask_for_digit('1'), SEG_B | SEG_C);
        assert_eq!(segment_mask_for_digit(' '), 0);
    }
}
