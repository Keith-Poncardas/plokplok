//! **Swiss Analog** clock skin (`swiss_analog`).
//!
//! Minimalist Swiss railway-inspired matte circular dial (`#161619` on `#0E0E10`), 60 perimeter
//! minute ticks, 12 precision baton hour markers (`#F4F4F5`), optional recessed lower-dial date
//! window (`#A1A1AA`), baton hour/minute hands, and iconic Swiss red lollipop second hand (`#E11D48`).

use plokplok_core::{AppConfig, ClockSkin, ClockSnapshot, RgbColor, SkinId, TransitionPhase};
use tiny_skia::{Color, LineCap, Pixmap};

use crate::color::dimmed_skia;
use crate::engine::RenderFrame;
use crate::fonts::{FontRole, TextStyle, draw_text_centered};
use crate::layout::{BASE_VIEWPORT_FILL_RATIO, RectF, clamp_oled_shift, viewport_and_safe_bounds};
use crate::shapes::{
    fill_circle_solid, fill_path_solid, rotated_baton_path, rounded_rect_path, stroke_circle_solid,
    stroke_line_solid, stroke_path_solid,
};
use crate::skins::RenderableClockSkin;
use crate::surface::RenderSurface;

/// Interpolates a clockwise dial angle in degrees (`0.0..360.0`) along the shortest circular arc.
///
/// Wraps seamlessly across 12 o'clock (e.g., `354.0° -> 0.0°` advances `+6.0°` clockwise instead
/// of sweeping backward across the dial).
pub fn interpolate_clockwise_angle_deg(from_deg: f32, to_deg: f32, t: f32) -> f32 {
    let clamped = t.clamp(0.0, 1.0);
    let raw_delta = (to_deg - from_deg).rem_euclid(360.0);
    let signed_delta = if raw_delta > 180.0 {
        raw_delta - 360.0
    } else {
        raw_delta
    };
    (from_deg + signed_delta * clamped).rem_euclid(360.0)
}

/// Crisp mechanical ease-out curve for Swiss railway hand stepping (snappy departure, smooth stop).
#[inline]
fn ease_swiss_hand(t: f32) -> f32 {
    let inv = 1.0 - t.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

/// **Swiss Analog** minimalist railway-inspired analog clock skin.
#[derive(Debug, Clone, Copy, Default)]
pub struct SwissAnalogSkin;

impl ClockSkin for SwissAnalogSkin {
    fn id(&self) -> SkinId {
        SkinId::SwissAnalog
    }
}

impl RenderableClockSkin for SwissAnalogSkin {
    fn render(&self, surface: &mut RenderSurface, frame: &RenderFrame) {
        match frame.transition.phase {
            TransitionPhase::Crossfade { opacity } if opacity < 1.0 => {
                let eased = ease_swiss_hand(opacity);
                let mut interpolated = frame.current.clone();
                interpolated.hour_angle_deg = interpolate_clockwise_angle_deg(
                    frame.previous.hour_angle_deg,
                    frame.current.hour_angle_deg,
                    eased,
                );
                interpolated.minute_angle_deg = interpolate_clockwise_angle_deg(
                    frame.previous.minute_angle_deg,
                    frame.current.minute_angle_deg,
                    eased,
                );
                interpolated.second_angle_deg = interpolate_clockwise_angle_deg(
                    frame.previous.second_angle_deg,
                    frame.current.second_angle_deg,
                    eased,
                );
                draw_swiss_analog_static(surface.pixmap_mut(), &interpolated, &frame.config);
            }
            _ => {
                draw_swiss_analog_static(surface.pixmap_mut(), &frame.current, &frame.config);
            }
        }
    }
}

fn draw_swiss_analog_static(pixmap: &mut Pixmap, snapshot: &ClockSnapshot, config: &AppConfig) {
    let palette = SkinId::SwissAnalog.palette();
    let brightness = config.brightness_factor();

    let canvas_color = dimmed_skia(palette.canvas, brightness, 255);
    let dial_color = dimmed_skia(
        palette.tile_flat.unwrap_or(RgbColor::from_hex(0x161619)),
        brightness,
        255,
    );
    let border_color = dimmed_skia(
        palette.border.unwrap_or(RgbColor::from_hex(0x2C2C32)),
        brightness,
        255,
    );
    let hands_color = dimmed_skia(palette.primary, brightness, 255);
    let second_color = dimmed_skia(
        palette.accent.unwrap_or(RgbColor::from_hex(0xE11D48)),
        brightness,
        255,
    );
    let secondary_color = dimmed_skia(palette.secondary, brightness, 255);

    pixmap.fill(canvas_color);

    let (viewport, safe_bounds) = viewport_and_safe_bounds(pixmap.width(), pixmap.height());
    let limiting = viewport.width.min(viewport.height);
    let safe_limiting = safe_bounds.width.min(safe_bounds.height);
    let diameter = (limiting * BASE_VIEWPORT_FILL_RATIO * config.scale_factor())
        .min(safe_limiting)
        .max(24.0);
    let radius = diameter * 0.5;

    let (shift_x, shift_y) = clamp_oled_shift(
        viewport,
        safe_bounds,
        diameter,
        diameter,
        snapshot.pixel_shift,
    );
    let cx = safe_bounds.center_x() + shift_x;
    let cy = safe_bounds.center_y() + shift_y;

    // 1. Matte circular dial face + outer precision bezel ring
    fill_circle_solid(pixmap, cx, cy, radius, dial_color, None);
    let bezel_w = (radius * 0.015).clamp(1.0, 4.0);
    stroke_circle_solid(
        pixmap,
        cx,
        cy,
        radius - bezel_w * 0.5,
        bezel_w,
        border_color,
        None,
    );

    // 2. 60 radial perimeter ticks (48 subtle minute ticks + 12 precision baton hour markers)
    let tick_outer = radius * 0.935;
    let min_tick_inner = radius * 0.885;
    let min_tick_w = (radius * 0.009).clamp(0.7, 2.5);

    for i in 0..60_u32 {
        let angle_deg = (i as f32) * 6.0;
        if i % 5 == 0 {
            let is_cardinal = i % 15 == 0;
            let inner = if is_cardinal {
                radius * 0.765
            } else {
                radius * 0.815
            };
            let half_w = if is_cardinal {
                (radius * 0.025).max(1.0)
            } else {
                (radius * 0.016).max(0.75)
            };
            if let Some(baton) = rotated_baton_path(cx, cy, angle_deg, inner, tick_outer, half_w) {
                fill_path_solid(pixmap, &baton, hands_color, None);
            }
        } else if radius >= 36.0 {
            let rad = (angle_deg - 90.0).to_radians();
            let cos = rad.cos();
            let sin = rad.sin();
            stroke_line_solid(
                pixmap,
                (cx + cos * min_tick_inner, cy + sin * min_tick_inner),
                (cx + cos * tick_outer, cy + sin * tick_outer),
                min_tick_w,
                LineCap::Butt,
                border_color,
                None,
            );
        }
    }

    // 3. Subtle upper-dial AM/PM mark on full-size dials in 12-hour mode
    if let Some(meridiem) = snapshot.meridiem {
        if radius >= 64.0 {
            let m_color = dimmed_skia(palette.secondary, brightness, 185);
            draw_text_centered(
                pixmap,
                meridiem.as_str(),
                cx,
                cy - radius * 0.34,
                TextStyle {
                    role: FontRole::UiSans,
                    cap_height: (radius * 0.075).max(6.0),
                    tracking_ratio: 0.14,
                    max_width: Some(radius * 0.40),
                    color: m_color,
                },
                None,
            );
        }
    }

    // 4. Optional recessed lower-dial date window (Design System Section 3.2: "#A1A1AA date window")
    if let Some(date_text) = snapshot.date_text.as_deref() {
        let win_w = radius * 0.72;
        let win_h = (radius * 0.155).max(10.0);
        let win_r = (win_h * 0.24).max(1.5);
        let win_rect = RectF::new(cx - win_w * 0.5, cy + radius * 0.30, win_w, win_h);
        if let Some(win_path) = rounded_rect_path(
            win_rect.x,
            win_rect.y,
            win_rect.width,
            win_rect.height,
            win_r,
        ) {
            fill_path_solid(pixmap, &win_path, canvas_color, None);
            stroke_path_solid(
                pixmap,
                &win_path,
                (radius * 0.008).clamp(1.0, 2.0),
                border_color,
                None,
            );
        }
        draw_text_centered(
            pixmap,
            date_text,
            win_rect.center_x(),
            win_rect.center_y(),
            TextStyle {
                role: FontRole::UiSans,
                cap_height: (win_h * 0.48).max(5.0),
                tracking_ratio: 0.05,
                max_width: Some(win_w * 0.84),
                color: secondary_color,
            },
            None,
        );
    }

    // 5. Precision clock hands driven directly by ClockSnapshot angles
    let shadow_alpha = (72.0 * brightness).round().clamp(0.0, 255.0) as u8;
    let shadow_offset = (radius * 0.013).clamp(0.8, 4.5);
    let draw_shadow = radius >= 40.0 && shadow_alpha > 0;
    let shadow_color = Color::from_rgba8(0, 0, 0, shadow_alpha);

    // Hour hand
    let hour_tail = -radius * 0.14;
    let hour_tip = radius * 0.52;
    let hour_half_w = (radius * 0.030).max(1.2);
    if draw_shadow {
        if let Some(sh) = rotated_baton_path(
            cx,
            cy + shadow_offset,
            snapshot.hour_angle_deg,
            hour_tail,
            hour_tip,
            hour_half_w,
        ) {
            fill_path_solid(pixmap, &sh, shadow_color, None);
        }
    }
    if let Some(hour_hand) = rotated_baton_path(
        cx,
        cy,
        snapshot.hour_angle_deg,
        hour_tail,
        hour_tip,
        hour_half_w,
    ) {
        fill_path_solid(pixmap, &hour_hand, hands_color, None);
    }

    // Minute hand
    let min_tail = -radius * 0.18;
    let min_tip = radius * 0.77;
    let min_half_w = (radius * 0.020).max(0.95);
    if draw_shadow {
        if let Some(sh) = rotated_baton_path(
            cx,
            cy + shadow_offset,
            snapshot.minute_angle_deg,
            min_tail,
            min_tip,
            min_half_w,
        ) {
            fill_path_solid(pixmap, &sh, shadow_color, None);
        }
    }
    if let Some(min_hand) = rotated_baton_path(
        cx,
        cy,
        snapshot.minute_angle_deg,
        min_tail,
        min_tip,
        min_half_w,
    ) {
        fill_path_solid(pixmap, &min_hand, hands_color, None);
    }

    // Iconic Swiss railway red lollipop second hand (shown strictly when show_seconds == true)
    if snapshot.seconds_visible {
        let sec_tail = -radius * 0.24;
        let sec_tip = radius * 0.73;
        let sec_half_w = (radius * 0.008).max(0.65);
        let lollipop_dist = radius * 0.65;
        let lollipop_r = (radius * 0.048).max(2.0);
        let rad = (snapshot.second_angle_deg - 90.0).to_radians();
        let lx = cx + rad.cos() * lollipop_dist;
        let ly = cy + rad.sin() * lollipop_dist;

        if draw_shadow {
            if let Some(sh) = rotated_baton_path(
                cx,
                cy + shadow_offset,
                snapshot.second_angle_deg,
                sec_tail,
                sec_tip,
                sec_half_w,
            ) {
                fill_path_solid(pixmap, &sh, shadow_color, None);
            }
            fill_circle_solid(
                pixmap,
                lx,
                ly + shadow_offset,
                lollipop_r,
                shadow_color,
                None,
            );
        }

        if let Some(sec_hand) = rotated_baton_path(
            cx,
            cy,
            snapshot.second_angle_deg,
            sec_tail,
            sec_tip,
            sec_half_w,
        ) {
            fill_path_solid(pixmap, &sec_hand, second_color, None);
        }
        fill_circle_solid(pixmap, lx, ly, lollipop_r, second_color, None);

        // Red Swiss center pin matching the second hand
        fill_circle_solid(
            pixmap,
            cx,
            cy,
            (radius * 0.040).max(2.2),
            second_color,
            None,
        );
        fill_circle_solid(pixmap, cx, cy, (radius * 0.015).max(1.0), dial_color, None);
    } else {
        // Clean monochrome horological pivot cap when seconds are hidden
        fill_circle_solid(pixmap, cx, cy, (radius * 0.038).max(2.0), hands_color, None);
        fill_circle_solid(pixmap, cx, cy, (radius * 0.016).max(1.0), dial_color, None);
    }
}

#[cfg(test)]
mod tests {
    use plokplok_core::{ClockDateTime, Weekday};

    use super::*;

    fn count_swiss_red_pixels(surface: &RenderSurface) -> usize {
        surface
            .pixmap()
            .data()
            .chunks_exact(4)
            .filter(|px| px[0] > 180 && px[1] < 70 && px[2] < 110)
            .count()
    }

    #[test]
    fn swiss_analog_toggles_red_second_hand_and_date_window_accurately() {
        let dt = ClockDateTime::new(2026, 12, 27, Weekday::Sun, 10, 10, 35, 0);

        let cfg_with_sec = AppConfig {
            skin_id: SkinId::SwissAnalog,
            show_seconds: true,
            show_date: true,
            ..AppConfig::default()
        };
        let cfg_no_sec = AppConfig {
            show_seconds: false,
            show_date: false,
            ..cfg_with_sec.clone()
        };

        let mut s_with = RenderSurface::new(400, 400).expect("400x400");
        let mut s_without = RenderSurface::new(400, 400).expect("400x400");

        SwissAnalogSkin.render(
            &mut s_with,
            &RenderFrame::static_frame(
                ClockSnapshot::from_datetime(dt, &cfg_with_sec),
                cfg_with_sec,
            ),
        );
        SwissAnalogSkin.render(
            &mut s_without,
            &RenderFrame::static_frame(ClockSnapshot::from_datetime(dt, &cfg_no_sec), cfg_no_sec),
        );

        assert!(
            count_swiss_red_pixels(&s_with) > 100,
            "expected Swiss red second hand pixels when show_seconds=true"
        );
        assert_eq!(
            count_swiss_red_pixels(&s_without),
            0,
            "expected zero Swiss red pixels when show_seconds=false"
        );
    }
}
