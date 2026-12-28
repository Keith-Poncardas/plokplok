//! **Midnight OLED Minimal** clock skin (`midnight_oled`).
//!
//! Frameless geometric tabular typography on a strictly pure-black (`#000000`) OLED canvas.
//! Zero cards, borders, glows, or drop shadows — every non-glyph pixel remains `[0, 0, 0, 255]`.

use plokplok_core::{AppConfig, ClockSkin, ClockSnapshot, SkinId};
use tiny_skia::Pixmap;

use crate::color::dimmed_skia;
use crate::engine::RenderFrame;
use crate::fonts::{
    FontRole, TabularDigitsStyle, TextStyle, draw_tabular_digits_centered, draw_text_centered,
    draw_text_top_left, measure_tabular_digit_run, tabular_digit_cell_width,
};
use crate::layout::{
    BASE_VIEWPORT_FILL_RATIO, Orientation, clamp_oled_shift, viewport_and_safe_bounds,
};
use crate::shapes::fill_circle_solid;
use crate::skins::{RenderableClockSkin, render_with_crossfade};
use crate::surface::RenderSurface;

const COLON_WIDTH_RATIO: f32 = 0.52;
const PORTRAIT_ROW_GAP_RATIO: f32 = 0.24;
const DATE_GAP_RATIO: f32 = 0.28;
const DATE_HEIGHT_RATIO: f32 = 0.16;
const MERIDIEM_HEIGHT_RATIO: f32 = 0.21;
const MERIDIEM_GAP_RATIO: f32 = 0.18;

/// **Midnight OLED Minimal** frameless clock skin optimized for true pure-black OLED displays.
#[derive(Debug, Clone, Copy, Default)]
pub struct MidnightOledSkin;

impl ClockSkin for MidnightOledSkin {
    fn id(&self) -> SkinId {
        SkinId::MidnightOled
    }
}

impl RenderableClockSkin for MidnightOledSkin {
    fn render(&self, surface: &mut RenderSurface, frame: &RenderFrame) {
        render_with_crossfade(surface, frame, |pixmap, snap, cfg| {
            draw_midnight_oled_static(pixmap, snap, cfg);
        });
    }
}

fn draw_midnight_oled_static(pixmap: &mut Pixmap, snapshot: &ClockSnapshot, config: &AppConfig) {
    let palette = SkinId::MidnightOled.palette();
    let brightness = config.brightness_factor();

    // Pure #000000 OLED canvas — stays strictly [0, 0, 0, 255] at all brightness levels.
    pixmap.fill(dimmed_skia(palette.canvas, brightness, 255));

    let (viewport, safe_bounds) = viewport_and_safe_bounds(pixmap.width(), pixmap.height());
    let orientation = Orientation::from_dimensions(pixmap.width(), pixmap.height());
    let primary_color = dimmed_skia(palette.primary, brightness, 255);
    let secondary_color = dimmed_skia(palette.secondary, brightness, 255);

    let has_seconds = snapshot.seconds_visible;
    let has_date = snapshot.date_text.is_some();
    let has_meridiem = snapshot.meridiem.is_some();

    // Normalized unit metrics for cap_height = 1.0 in Inter-SemiBold
    let unit_cell = tabular_digit_cell_width(FontRole::UiSans, 1.0);
    let unit_two_digits = measure_tabular_digit_run(FontRole::UiSans, 2, 1.0);
    let unit_colon = unit_cell * COLON_WIDTH_RATIO;
    let unit_meridiem_w = if has_meridiem {
        unit_cell * 0.62 + MERIDIEM_GAP_RATIO
    } else {
        0.0
    };
    let unit_date_extra = if has_date {
        DATE_GAP_RATIO + DATE_HEIGHT_RATIO
    } else {
        0.0
    };

    match orientation {
        Orientation::Landscape => {
            let group_count = if has_seconds { 3_usize } else { 2_usize };
            let colon_count = group_count - 1;
            let unit_cluster_w = (group_count as f32) * unit_two_digits
                + (colon_count as f32) * unit_colon
                + unit_meridiem_w;
            let unit_cluster_h = 1.0 + unit_date_extra;

            let base_cap = ((viewport.width * BASE_VIEWPORT_FILL_RATIO) / unit_cluster_w)
                .min((viewport.height * BASE_VIEWPORT_FILL_RATIO * 0.56) / unit_cluster_h);
            let max_safe_cap =
                (safe_bounds.width / unit_cluster_w).min(safe_bounds.height / unit_cluster_h);
            let cap_h = (base_cap * config.scale_factor())
                .min(max_safe_cap)
                .max(8.0);

            let groups: Vec<&str> = if has_seconds {
                vec![
                    snapshot.hour_text.as_str(),
                    snapshot.minute_text.as_str(),
                    snapshot.second_text.as_str(),
                ]
            } else {
                vec![snapshot.hour_text.as_str(), snapshot.minute_text.as_str()]
            };

            let colon_w = unit_colon * cap_h;
            let group_widths: Vec<f32> = groups
                .iter()
                .map(|g| measure_tabular_digit_run(FontRole::UiSans, g.chars().count(), cap_h))
                .collect();
            let digits_total_w: f32 =
                group_widths.iter().sum::<f32>() + (colon_count as f32) * colon_w;
            let meridiem_cap_h = (cap_h * MERIDIEM_HEIGHT_RATIO).max(5.0);
            let meridiem_gap = if has_meridiem {
                cap_h * MERIDIEM_GAP_RATIO
            } else {
                0.0
            };
            let meridiem_box_w = if has_meridiem {
                meridiem_cap_h * 1.95
            } else {
                0.0
            };
            let row_w = digits_total_w + meridiem_gap + meridiem_box_w;

            let date_gap = if has_date {
                cap_h * DATE_GAP_RATIO
            } else {
                0.0
            };
            let date_cap_h = (cap_h * DATE_HEIGHT_RATIO).max(6.0);
            let date_h = if has_date { date_cap_h } else { 0.0 };
            let cluster_h = cap_h + date_gap + date_h;

            let (shift_x, shift_y) = clamp_oled_shift(
                viewport,
                safe_bounds,
                row_w,
                cluster_h,
                snapshot.pixel_shift,
            );

            let start_x = safe_bounds.center_x() - row_w * 0.5 + shift_x;
            let digits_cy = safe_bounds.center_y() - cluster_h * 0.5 + cap_h * 0.5 + shift_y;

            let mut cursor_x = start_x;
            for (idx, (text, gw)) in groups.iter().zip(group_widths.iter()).enumerate() {
                let gcx = cursor_x + gw * 0.5;
                draw_tabular_digits_centered(
                    pixmap,
                    text,
                    TabularDigitsStyle {
                        role: FontRole::UiSans,
                        center_x: gcx,
                        center_y: digits_cy,
                        target_cap_height: cap_h,
                        max_width: gw + 2.0,
                        reference_digits: text.chars().count().max(1),
                        color: primary_color,
                    },
                    None,
                );
                cursor_x += gw;

                if idx + 1 < groups.len() {
                    let colon_cx = cursor_x + colon_w * 0.5;
                    let dot_r = (cap_h * 0.064).max(1.2);
                    let dot_off = cap_h * 0.22;
                    fill_circle_solid(
                        pixmap,
                        colon_cx,
                        digits_cy - dot_off,
                        dot_r,
                        primary_color,
                        None,
                    );
                    fill_circle_solid(
                        pixmap,
                        colon_cx,
                        digits_cy + dot_off,
                        dot_r,
                        primary_color,
                        None,
                    );
                    cursor_x += colon_w;
                }
            }

            if let Some(meridiem) = snapshot.meridiem {
                let mx = cursor_x + meridiem_gap;
                let my = digits_cy - cap_h * 0.5 + cap_h * 0.06;
                draw_text_top_left(
                    pixmap,
                    meridiem.as_str(),
                    mx,
                    my,
                    TextStyle {
                        role: FontRole::UiSans,
                        cap_height: meridiem_cap_h,
                        tracking_ratio: 0.08,
                        max_width: Some(meridiem_box_w),
                        color: secondary_color,
                    },
                    None,
                );
            }

            if let Some(date_text) = snapshot.date_text.as_deref() {
                let date_cy = digits_cy + cap_h * 0.5 + date_gap + date_cap_h * 0.5;
                draw_text_centered(
                    pixmap,
                    date_text,
                    safe_bounds.center_x() + shift_x,
                    date_cy,
                    TextStyle {
                        role: FontRole::UiSans,
                        cap_height: date_cap_h,
                        tracking_ratio: 0.05,
                        max_width: Some(safe_bounds.width * 0.92),
                        color: secondary_color,
                    },
                    None,
                );
            }
        }
        Orientation::Portrait => {
            let rows: Vec<&str> = if has_seconds {
                vec![
                    snapshot.hour_text.as_str(),
                    snapshot.minute_text.as_str(),
                    snapshot.second_text.as_str(),
                ]
            } else {
                vec![snapshot.hour_text.as_str(), snapshot.minute_text.as_str()]
            };
            let row_count = rows.len() as f32;
            let unit_meridiem_extra = if has_meridiem {
                MERIDIEM_HEIGHT_RATIO + 0.16
            } else {
                0.0
            };
            let unit_cluster_w = unit_two_digits;
            let unit_cluster_h = unit_meridiem_extra
                + row_count
                + (row_count - 1.0) * PORTRAIT_ROW_GAP_RATIO
                + unit_date_extra;

            let base_cap = ((viewport.width * BASE_VIEWPORT_FILL_RATIO) / unit_cluster_w)
                .min((viewport.height * BASE_VIEWPORT_FILL_RATIO) / unit_cluster_h);
            let max_safe_cap =
                (safe_bounds.width / unit_cluster_w).min(safe_bounds.height / unit_cluster_h);
            let cap_h = (base_cap * config.scale_factor())
                .min(max_safe_cap)
                .max(8.0);

            let row_gap = cap_h * PORTRAIT_ROW_GAP_RATIO;
            let meridiem_cap_h = (cap_h * MERIDIEM_HEIGHT_RATIO).max(5.0);
            let meridiem_block_h = if has_meridiem {
                meridiem_cap_h + cap_h * 0.16
            } else {
                0.0
            };
            let date_gap = if has_date {
                cap_h * DATE_GAP_RATIO
            } else {
                0.0
            };
            let date_cap_h = (cap_h * DATE_HEIGHT_RATIO).max(6.0);
            let date_block_h = if has_date { date_gap + date_cap_h } else { 0.0 };

            let cluster_w = unit_two_digits * cap_h;
            let cluster_h =
                meridiem_block_h + row_count * cap_h + (row_count - 1.0) * row_gap + date_block_h;

            let (shift_x, shift_y) = clamp_oled_shift(
                viewport,
                safe_bounds,
                cluster_w,
                cluster_h,
                snapshot.pixel_shift,
            );

            let cx = safe_bounds.center_x() + shift_x;
            let mut cursor_y = safe_bounds.center_y() - cluster_h * 0.5 + shift_y;

            if let Some(meridiem) = snapshot.meridiem {
                draw_text_centered(
                    pixmap,
                    meridiem.as_str(),
                    cx,
                    cursor_y + meridiem_cap_h * 0.5,
                    TextStyle {
                        role: FontRole::UiSans,
                        cap_height: meridiem_cap_h,
                        tracking_ratio: 0.12,
                        max_width: Some(cluster_w),
                        color: secondary_color,
                    },
                    None,
                );
                cursor_y += meridiem_block_h;
            }

            for (idx, text) in rows.iter().enumerate() {
                let row_cy = cursor_y + cap_h * 0.5;
                draw_tabular_digits_centered(
                    pixmap,
                    text,
                    TabularDigitsStyle {
                        role: FontRole::UiSans,
                        center_x: cx,
                        center_y: row_cy,
                        target_cap_height: cap_h,
                        max_width: safe_bounds.width,
                        reference_digits: 2,
                        color: primary_color,
                    },
                    None,
                );
                cursor_y += cap_h;
                if idx + 1 < rows.len() {
                    cursor_y += row_gap;
                }
            }

            if let Some(date_text) = snapshot.date_text.as_deref() {
                let date_cy = cursor_y + date_gap + date_cap_h * 0.5;
                draw_text_centered(
                    pixmap,
                    date_text,
                    cx,
                    date_cy,
                    TextStyle {
                        role: FontRole::UiSans,
                        cap_height: date_cap_h,
                        tracking_ratio: 0.05,
                        max_width: Some(safe_bounds.width * 0.92),
                        color: secondary_color,
                    },
                    None,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use plokplok_core::{ClockDateTime, TimeFormat, Weekday};

    use super::*;

    #[test]
    fn midnight_oled_keeps_pure_black_background_across_orientations() {
        let cfg = AppConfig {
            skin_id: SkinId::MidnightOled,
            time_format: TimeFormat::Hour12,
            show_seconds: true,
            show_date: true,
            ..AppConfig::default()
        };
        let dt = ClockDateTime::new(2026, 12, 27, Weekday::Sun, 10, 10, 35, 0);
        let snap = ClockSnapshot::from_datetime(dt, &cfg);
        let frame = RenderFrame::static_frame(snap, cfg);

        for (w, h) in [(640, 360), (360, 640)] {
            let mut surface = RenderSurface::new(w, h).expect("valid surface");
            MidnightOledSkin.render(&mut surface, &frame);
            assert_eq!(surface.pixel_rgba(0, 0), Some([0, 0, 0, 255]));
            assert_eq!(surface.pixel_rgba(w - 1, h - 1), Some([0, 0, 0, 255]));

            let black_count = surface
                .pixmap()
                .data()
                .chunks_exact(4)
                .filter(|px| *px == [0, 0, 0, 255])
                .count();
            let total = (w * h) as usize;
            // Frameless OLED design keeps the vast majority of display pixels strictly pure black.
            assert!(
                black_count > (total * 75) / 100,
                "expected >75% pure black OLED pixels at {w}x{h}, got {black_count}/{total}"
            );
            assert!(
                black_count < total,
                "expected visible clock glyphs at {w}x{h}"
            );
        }
    }
}
