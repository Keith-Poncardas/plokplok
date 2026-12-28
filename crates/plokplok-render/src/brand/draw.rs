//! `tiny-skia` vector rendering for the official PlokPlok Horological Minimalism brand assets.

use std::f32::consts::PI;

use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, Path, PathBuilder,
    Pixmap, PixmapPaint, Point, Rect, SpreadMode, Stroke, Transform,
};

use super::OpticalTier;

// Horological Minimalism tokens mapped 1:1 from docs/design/tokens.json & design-system.md Section 2.
const CANVAS_DARK: [u8; 4] = [0x09, 0x09, 0x0B, 0xFF];
const CARD_DARK: [u8; 4] = [0x12, 0x12, 0x15, 0xFF];
const CANVAS_LIGHT: [u8; 4] = [0xFA, 0xFA, 0xFA, 0xFF];
const BORDER_LIGHT: [u8; 4] = [0xE4, 0xE4, 0xE7, 0xFF];
const TILE_BASE: [u8; 4] = [0x14, 0x14, 0x16, 0xFF];
const TILE_TOP_HI: [u8; 4] = [0x1B, 0x1B, 0x20, 0xFF];
const TILE_TOP_LO: [u8; 4] = [0x16, 0x16, 0x1A, 0xFF];
const TILE_BOT_HI: [u8; 4] = [0x13, 0x13, 0x16, 0xFF];
const TILE_BOT_LO: [u8; 4] = [0x0F, 0x0F, 0x12, 0xFF];
const TILE_RIM: [u8; 4] = [0x2A, 0x2A, 0x2E, 0xFF];
const HINGE_SEAM: [u8; 4] = [0x05, 0x05, 0x06, 0xFF];
const HINGE_CATCHLIGHT: [u8; 4] = [0x27, 0x27, 0x2D, 0xFF];
const HANDS_PRIMARY: [u8; 4] = [0xE4, 0xE4, 0xE7, 0xFF];
const HANDS_MICRO: [u8; 4] = [0xF4, 0xF4, 0xF5, 0xFF];
const BATON_MUTED: [u8; 4] = [0x63, 0x63, 0x6E, 0xFF];
const AMBER_PRIMARY: [u8; 4] = [0xF5, 0x9E, 0x0B, 0xFF];
const AMBER_SPECULAR: [u8; 4] = [0xFD, 0xE6, 0x8A, 0xFF];
const COLLAR_DARK: [u8; 4] = [0x0B, 0x0B, 0x0D, 0xFF];
const PURE_BLACK: [u8; 4] = [0x00, 0x00, 0x00, 0xFF];
const CLASSIC_DIGIT: [u8; 4] = [0xD4, 0xD4, 0xD8, 0xFF];
const CLASSIC_SECONDARY: [u8; 4] = [0xB4, 0xB4, 0xBC, 0xFF];

fn rgba(c: [u8; 4]) -> Color {
    Color::from_rgba8(c[0], c[1], c[2], c[3])
}

/// Builds a closed rounded-rectangle path using cubic Bezier quarter-circle approximations.
pub(crate) fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, radius: f32) -> Option<Path> {
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    // Standard kappa for cubic approximation of 90-degree arc
    let k = 0.552_284_8 * r;
    let x1 = x + w;
    let y1 = y + h;

    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x1 - r, y);
    if r > 0.0 {
        pb.cubic_to(x1 - r + k, y, x1, y + r - k, x1, y + r);
    }
    pb.line_to(x1, y1 - r);
    if r > 0.0 {
        pb.cubic_to(x1, y1 - r + k, x1 - r + k, y1, x1 - r, y1);
    }
    pb.line_to(x + r, y1);
    if r > 0.0 {
        pb.cubic_to(x + r - k, y1, x, y1 - r + k, x, y1 - r);
    }
    pb.line_to(x, y + r);
    if r > 0.0 {
        pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    }
    pb.close();
    pb.finish()
}

/// Builds a rounded rectangle whose top or bottom corners are rounded while the opposing edge is flat.
fn half_rounded_rect_path(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    round_top: bool,
) -> Option<Path> {
    let r = radius.min(w * 0.5).min(h).max(0.0);
    let k = 0.552_284_8 * r;
    let x1 = x + w;
    let y1 = y + h;

    let mut pb = PathBuilder::new();
    if round_top {
        pb.move_to(x + r, y);
        pb.line_to(x1 - r, y);
        pb.cubic_to(x1 - r + k, y, x1, y + r - k, x1, y + r);
        pb.line_to(x1, y1);
        pb.line_to(x, y1);
        pb.line_to(x, y + r);
        pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    } else {
        pb.move_to(x, y);
        pb.line_to(x1, y);
        pb.line_to(x1, y1 - r);
        pb.cubic_to(x1, y1 - r + k, x1 - r + k, y1, x1 - r, y1);
        pb.line_to(x + r, y1);
        pb.cubic_to(x + r - k, y1, x, y1 - r + k, x, y1 - r);
        pb.line_to(x, y);
    }
    pb.close();
    pb.finish()
}

fn fill_solid(pixmap: &mut Pixmap, path: &Path, color: Color) {
    let mut paint = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    paint.set_color(color);
    pixmap.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
}

fn fill_rect(pixmap: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, color: Color) {
    if let Some(rect) = Rect::from_xywh(x, y, w, h) {
        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        paint.set_color(color);
        pixmap.fill_rect(rect, &paint, Transform::identity(), None);
    }
}

fn fill_circle(pixmap: &mut Pixmap, cx: f32, cy: f32, r: f32, color: Color) {
    if let Some(path) = PathBuilder::from_circle(cx, cy, r) {
        fill_solid(pixmap, &path, color);
    }
}

fn stroke_line(pixmap: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, color: Color) {
    let mut pb = PathBuilder::new();
    pb.move_to(x0, y0);
    pb.line_to(x1, y1);
    if let Some(path) = pb.finish() {
        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        paint.set_color(color);
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

/// Draws the official PlokPlok Horological Minimalism split-flap clock mark into a target rect.
pub(crate) fn draw_brand_mark(
    pixmap: &mut Pixmap,
    origin_x: f32,
    origin_y: f32,
    size: f32,
    tier: OpticalTier,
) {
    let (margin_ratio, radius_ratio, hinge_ratio) = match tier {
        OpticalTier::Micro => (0.04, 0.22, 0.095),
        OpticalTier::Standard => (0.06, 0.21, 0.048),
        OpticalTier::Hero => (0.06, 0.21, 0.036),
    };

    let tile_x = origin_x + size * margin_ratio;
    let tile_y = origin_y + size * margin_ratio;
    let tile_s = size * (1.0 - 2.0 * margin_ratio);
    let corner_r = tile_s * radius_ratio;
    let cx = origin_x + size * 0.5;
    let cy = origin_y + size * 0.5;
    let half_h = tile_s * 0.5;
    let hinge_h = (size * hinge_ratio).max(1.5);

    // 1. Base rounded split-flap tile
    if let Some(base_path) = rounded_rect_path(tile_x, tile_y, tile_s, tile_s, corner_r) {
        fill_solid(pixmap, &base_path, rgba(TILE_BASE));
    }

    // 2. Top & bottom flap half luminance separation
    if let Some(top_path) = half_rounded_rect_path(tile_x, tile_y, tile_s, half_h, corner_r, true) {
        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        if let Some(grad) = LinearGradient::new(
            Point::from_xy(cx, tile_y),
            Point::from_xy(cx, cy),
            vec![
                GradientStop::new(0.0, rgba(TILE_TOP_HI)),
                GradientStop::new(1.0, rgba(TILE_TOP_LO)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            paint.shader = grad;
        } else {
            paint.set_color(rgba(TILE_TOP_HI));
        }
        pixmap.fill_path(
            &top_path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }

    if let Some(bot_path) = half_rounded_rect_path(tile_x, cy, tile_s, half_h, corner_r, false) {
        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        if let Some(grad) = LinearGradient::new(
            Point::from_xy(cx, cy),
            Point::from_xy(cx, tile_y + tile_s),
            vec![
                GradientStop::new(0.0, rgba(TILE_BOT_HI)),
                GradientStop::new(1.0, rgba(TILE_BOT_LO)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            paint.shader = grad;
        } else {
            paint.set_color(rgba(TILE_BOT_LO));
        }
        pixmap.fill_path(
            &bot_path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }

    // 3. Outer subtle rim highlight (omitted in Micro tier so 16-24px edges stay crisp)
    if tier != OpticalTier::Micro {
        let rim_w = (size * 0.014).max(1.0);
        let inset = rim_w * 0.5;
        if let Some(rim_path) = rounded_rect_path(
            tile_x + inset,
            tile_y + inset,
            tile_s - rim_w,
            tile_s - rim_w,
            (corner_r - inset).max(1.0),
        ) {
            let mut paint = Paint {
                anti_alias: true,
                ..Paint::default()
            };
            paint.set_color(rgba(TILE_RIM));
            let stroke = Stroke {
                width: rim_w,
                ..Stroke::default()
            };
            pixmap.stroke_path(&rim_path, &paint, &stroke, Transform::identity(), None);
        }
    }

    // 4. Hero-tier subtle top inner catchlight & cardinal 12/6 hour batons
    if tier == OpticalTier::Hero {
        let hl_w = tile_s * 0.54;
        let hl_h = (size * 0.005).max(1.0);
        fill_rect(
            pixmap,
            cx - hl_w * 0.5,
            tile_y + size * 0.018,
            hl_w,
            hl_h,
            Color::from_rgba8(0xFF, 0xFF, 0xFF, 0x16),
        );

        let baton_w = size * 0.024;
        let baton_h = size * 0.072;
        let baton_r = baton_w * 0.5;
        let top_y = tile_y + tile_s * 0.095;
        let bot_y = tile_y + tile_s - tile_s * 0.095 - baton_h;

        if let Some(b12) = rounded_rect_path(cx - baton_w * 0.5, top_y, baton_w, baton_h, baton_r) {
            fill_solid(pixmap, &b12, rgba(BATON_MUTED));
        }
        if let Some(b6) = rounded_rect_path(cx - baton_w * 0.5, bot_y, baton_w, baton_h, baton_r) {
            fill_solid(pixmap, &b6, rgba(BATON_MUTED));
        }

        // Subtle intermediate tick dots at 1, 2, 4, 5, 7, 8, 10, 11 o'clock
        let ring_r = tile_s * 0.365;
        let dot_r = size * 0.010;
        for hour in [1, 2, 4, 5, 7, 8, 10, 11] {
            let angle = (hour as f32 * 30.0 - 90.0) * PI / 180.0;
            let dx = cx + ring_r * angle.cos();
            let dy = cy + ring_r * angle.sin();
            fill_circle(
                pixmap,
                dx,
                dy,
                dot_r,
                Color::from_rgba8(0x4A, 0x4A, 0x54, 0xFF),
            );
        }
    }

    // 5. Recessed horizontal split-flap hinge seam + side mechanical hinge notches
    let hinge_y = cy - hinge_h * 0.5;
    fill_rect(pixmap, tile_x, hinge_y, tile_s, hinge_h, rgba(HINGE_SEAM));

    if tier != OpticalTier::Micro {
        let catch_h = (size * 0.006).max(1.0);
        fill_rect(
            pixmap,
            tile_x + tile_s * 0.04,
            hinge_y + hinge_h,
            tile_s * 0.92,
            catch_h,
            rgba(HINGE_CATCHLIGHT),
        );
    }

    if size >= 64.0 && tier != OpticalTier::Micro {
        let notch_w = tile_s * 0.055;
        let notch_h = hinge_h * 2.35;
        let notch_r = notch_w * 0.35;
        let notch_y = cy - notch_h * 0.5;
        if let Some(left_notch) =
            rounded_rect_path(tile_x + tile_s * 0.015, notch_y, notch_w, notch_h, notch_r)
        {
            fill_solid(pixmap, &left_notch, rgba(HINGE_SEAM));
        }
        if let Some(right_notch) = rounded_rect_path(
            tile_x + tile_s - tile_s * 0.015 - notch_w,
            notch_y,
            notch_w,
            notch_h,
            notch_r,
        ) {
            fill_solid(pixmap, &right_notch, rgba(HINGE_SEAM));
        }
    }

    // 6. Balanced 10:10 horological clock hands
    let (hour_len, min_len, hour_w, min_w, hand_color) = match tier {
        OpticalTier::Micro => (0.215, 0.295, 0.115, 0.100, rgba(HANDS_MICRO)),
        OpticalTier::Standard => (0.215, 0.295, 0.070, 0.058, rgba(HANDS_PRIMARY)),
        OpticalTier::Hero => (0.215, 0.305, 0.058, 0.048, rgba(HANDS_PRIMARY)),
    };

    // 10:10 angles (hour ~148 deg up-left, minute ~32 deg up-right)
    let hour_angle = -148.0 * PI / 180.0;
    let min_angle = -32.0 * PI / 180.0;

    let hx = cx + size * hour_len * hour_angle.cos();
    let hy = cy + size * hour_len * hour_angle.sin();
    let mx = cx + size * min_len * min_angle.cos();
    let my = cy + size * min_len * min_angle.sin();

    // Subtle hand shadow for tactile depth in Hero tier
    if tier == OpticalTier::Hero {
        let shadow_off = size * 0.012;
        let shadow_color = Color::from_rgba8(0x00, 0x00, 0x00, 0x70);
        stroke_line(
            pixmap,
            cx,
            cy + shadow_off,
            hx,
            hy + shadow_off,
            size * hour_w,
            shadow_color,
        );
        stroke_line(
            pixmap,
            cx,
            cy + shadow_off,
            mx,
            my + shadow_off,
            size * min_w,
            shadow_color,
        );
    }

    stroke_line(pixmap, cx, cy, hx, hy, size * hour_w, hand_color);
    stroke_line(pixmap, cx, cy, mx, my, size * min_w, hand_color);

    // 7. Horological amber center pivot dot
    match tier {
        OpticalTier::Micro => {
            fill_circle(pixmap, cx, cy, size * 0.098, rgba(AMBER_PRIMARY));
        }
        OpticalTier::Standard => {
            fill_circle(pixmap, cx, cy, size * 0.078, rgba(COLLAR_DARK));
            fill_circle(pixmap, cx, cy, size * 0.058, rgba(AMBER_PRIMARY));
        }
        OpticalTier::Hero => {
            fill_circle(pixmap, cx, cy, size * 0.072, rgba(COLLAR_DARK));
            fill_circle(pixmap, cx, cy, size * 0.052, rgba(AMBER_PRIMARY));
            fill_circle(pixmap, cx, cy, size * 0.015, rgba(AMBER_SPECULAR));
        }
    }
}

/// Renders the official PlokPlok application icon at `size x size` pixels using optical scaling.
pub fn render_app_icon(size: u32) -> Pixmap {
    let clamped = size.max(1);
    let mut pixmap = Pixmap::new(clamped, clamped).expect("clamped icon dimensions are non-zero");
    let tier = OpticalTier::for_size(clamped);
    draw_brand_mark(&mut pixmap, 0.0, 0.0, clamped as f32, tier);
    pixmap
}

/// Renders the Windows NSIS installer header banner (`150 x 57` px).
pub fn render_nsis_header() -> Pixmap {
    let mut pixmap = Pixmap::new(150, 57).expect("valid NSIS header dimensions");
    pixmap.fill(rgba(CANVAS_LIGHT));

    // Bottom divider + subtle left amber accent bar
    fill_rect(&mut pixmap, 0.0, 56.0, 150.0, 1.0, rgba(BORDER_LIGHT));
    fill_rect(&mut pixmap, 0.0, 54.0, 36.0, 2.0, rgba(AMBER_PRIMARY));

    // Right-aligned crisp PlokPlok mark
    draw_brand_mark(&mut pixmap, 98.0, 6.0, 44.0, OpticalTier::Standard);

    // Minimal decorative horological ticks on left
    for i in 0..3 {
        let x = 14.0 + i as f32 * 8.0;
        let h = if i == 0 { 14.0 } else { 9.0 };
        let col = if i == 0 {
            rgba(AMBER_PRIMARY)
        } else {
            Color::from_rgba8(0xD4, 0xD4, 0xD8, 0xFF)
        };
        if let Some(p) = rounded_rect_path(x, 22.0 + (14.0 - h) * 0.5, 3.0, h, 1.5) {
            fill_solid(&mut pixmap, &p, col);
        }
    }

    pixmap
}

/// Renders the Windows NSIS welcome/finish wizard sidebar (`164 x 314` px).
pub fn render_nsis_sidebar() -> Pixmap {
    let mut pixmap = Pixmap::new(164, 314).expect("valid NSIS sidebar dimensions");

    // Subtle vertical dark Horological Minimalism gradient
    if let Some(rect) = Rect::from_xywh(0.0, 0.0, 164.0, 314.0) {
        let mut paint = Paint::default();
        if let Some(grad) = LinearGradient::new(
            Point::from_xy(0.0, 0.0),
            Point::from_xy(0.0, 314.0),
            vec![
                GradientStop::new(0.0, rgba(CARD_DARK)),
                GradientStop::new(0.55, rgba(CANVAS_DARK)),
                GradientStop::new(1.0, Color::from_rgba8(0x06, 0x06, 0x08, 0xFF)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            paint.shader = grad;
        } else {
            paint.set_color(rgba(CANVAS_DARK));
        }
        pixmap.fill_rect(rect, &paint, Transform::identity(), None);
    }

    // Subtle precision border on right edge + top amber horological bar
    fill_rect(
        &mut pixmap,
        163.0,
        0.0,
        1.0,
        314.0,
        Color::from_rgba8(0x24, 0x24, 0x29, 0xFF),
    );
    fill_rect(&mut pixmap, 26.0, 34.0, 28.0, 3.0, rgba(AMBER_PRIMARY));

    // Subtle framed split-flap decorative background rules
    fill_rect(
        &mut pixmap,
        24.0,
        226.0,
        116.0,
        1.0,
        Color::from_rgba8(0x24, 0x24, 0x29, 0xFF),
    );
    fill_rect(
        &mut pixmap,
        24.0,
        236.0,
        74.0,
        4.0,
        Color::from_rgba8(0x2A, 0x2A, 0x32, 0xFF),
    );
    fill_rect(
        &mut pixmap,
        24.0,
        246.0,
        96.0,
        3.0,
        Color::from_rgba8(0x1E, 0x1E, 0x24, 0xFF),
    );

    // Centered Hero-quality PlokPlok mark
    draw_brand_mark(&mut pixmap, 26.0, 88.0, 112.0, OpticalTier::Standard);

    // Bottom minimal 6-skin palette indicator dots
    let skin_dots = [
        rgba(TILE_TOP_HI),
        Color::from_rgba8(0xF4, 0xF4, 0xF5, 0xFF),
        Color::from_rgba8(0x3F, 0x3F, 0x46, 0xFF),
        Color::from_rgba8(0xEF, 0xE8, 0xDA, 0xFF),
        rgba(AMBER_PRIMARY),
        Color::from_rgba8(0xE1, 0x1D, 0x48, 0xFF),
    ];
    for (idx, color) in skin_dots.iter().enumerate() {
        fill_circle(&mut pixmap, 32.0 + idx as f32 * 16.0, 280.0, 3.2, *color);
    }

    pixmap
}

struct DigitBox {
    cx: f32,
    cy: f32,
    w: f32,
    h: f32,
}

/// Draws a bold geometric condensed digit (`0` or `1`) inside a Classic Dark split-flap card.
fn draw_geometric_digit(
    pixmap: &mut Pixmap,
    digit: u8,
    bounds: DigitBox,
    stroke_w: f32,
    color: Color,
) {
    let DigitBox { cx, cy, w, h } = bounds;
    match digit {
        1 => {
            let x = cx + w * 0.08;
            if let Some(stem) = rounded_rect_path(
                x - stroke_w * 0.5,
                cy - h * 0.5,
                stroke_w,
                h,
                stroke_w * 0.35,
            ) {
                fill_solid(pixmap, &stem, color);
            }
            // Subtle top flag for geometric condensed '1'
            stroke_line(
                pixmap,
                x - w * 0.28,
                cy - h * 0.34,
                x,
                cy - h * 0.45,
                stroke_w * 0.78,
                color,
            );
        }
        0 => {
            let inner_w = (w - stroke_w).max(1.0);
            let inner_h = (h - stroke_w).max(1.0);
            let rx = cx - inner_w * 0.5;
            let ry = cy - inner_h * 0.5;
            if let Some(outer) = rounded_rect_path(rx, ry, inner_w, inner_h, inner_w * 0.44) {
                let mut paint = Paint {
                    anti_alias: true,
                    ..Paint::default()
                };
                paint.set_color(color);
                let stroke = Stroke {
                    width: stroke_w,
                    ..Stroke::default()
                };
                pixmap.stroke_path(&outer, &paint, &stroke, Transform::identity(), None);
            }
        }
        _ => {}
    }
}

/// Draws a miniature Classic Dark split-flap clock card showing `"10"` with horizontal hinge seam.
fn draw_mini_flip_card(pixmap: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, show_am_dot: bool) {
    let r = w * 0.11;
    let mid_y = y + h * 0.5;
    if let Some(top) = half_rounded_rect_path(x, y, w, h * 0.5, r, true) {
        fill_solid(pixmap, &top, rgba(TILE_TOP_HI));
    }
    if let Some(bot) = half_rounded_rect_path(x, mid_y, w, h * 0.5, r, false) {
        fill_solid(pixmap, &bot, rgba(TILE_BOT_LO));
    }
    if let Some(rim) = rounded_rect_path(x + 0.5, y + 0.5, w - 1.0, h - 1.0, r) {
        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        paint.set_color(Color::from_rgba8(0x22, 0x22, 0x28, 0xFF));
        let stroke = Stroke {
            width: 1.0,
            ..Stroke::default()
        };
        pixmap.stroke_path(&rim, &paint, &stroke, Transform::identity(), None);
    }

    // Condensed "10" numerals
    let digit_h = h * 0.58;
    let digit_w = w * 0.27;
    let stroke_w = (w * 0.088).max(2.0);
    draw_geometric_digit(
        pixmap,
        1,
        DigitBox {
            cx: x + w * 0.30,
            cy: mid_y,
            w: digit_w,
            h: digit_h,
        },
        stroke_w,
        rgba(CLASSIC_DIGIT),
    );
    draw_geometric_digit(
        pixmap,
        0,
        DigitBox {
            cx: x + w * 0.65,
            cy: mid_y,
            w: digit_w,
            h: digit_h,
        },
        stroke_w,
        rgba(CLASSIC_DIGIT),
    );

    // Optional top-left AM badge pill echoing fliqlo-reference.jpg
    if show_am_dot {
        if let Some(badge) =
            rounded_rect_path(x + w * 0.10, y + h * 0.11, w * 0.15, h * 0.075, h * 0.03)
        {
            fill_solid(pixmap, &badge, rgba(CLASSIC_SECONDARY));
        }
    }

    // Horizontal center hinge split across digits
    let hinge_h = (h * 0.032).max(1.5);
    fill_rect(
        pixmap,
        x,
        mid_y - hinge_h * 0.5,
        w,
        hinge_h,
        rgba(PURE_BLACK),
    );
}

/// Renders the macOS `.saver` thumbnail (`180 x 116` at scale 1; `360 x 232` at scale 2).
pub fn render_macos_thumbnail(scale: u32) -> Pixmap {
    let s = scale.max(1);
    let w = 180 * s;
    let h = 116 * s;
    let sf = s as f32;

    let mut pixmap = Pixmap::new(w, h).expect("valid macOS thumbnail dimensions");
    pixmap.fill(rgba(PURE_BLACK));

    let card_w = 68.0 * sf;
    let card_h = 74.0 * sf;
    let gap = 10.0 * sf;
    let start_x = (w as f32 - (card_w * 2.0 + gap)) * 0.5;
    let start_y = (h as f32 - card_h) * 0.5;

    draw_mini_flip_card(&mut pixmap, start_x, start_y, card_w, card_h, true);
    draw_mini_flip_card(
        &mut pixmap,
        start_x + card_w + gap,
        start_y,
        card_w,
        card_h,
        false,
    );

    // Subtle amber brand dot bottom-center
    fill_circle(
        &mut pixmap,
        w as f32 * 0.5,
        h as f32 - 10.0 * sf,
        2.4 * sf,
        rgba(AMBER_PRIMARY),
    );

    pixmap
}

/// Renders the iOS `apple-touch-icon.png` (`180 x 180` px) on a solid `#09090B` canvas.
pub fn render_apple_touch_icon() -> Pixmap {
    let mut pixmap = Pixmap::new(180, 180).expect("valid apple-touch-icon dimensions");
    pixmap.fill(rgba(CANVAS_DARK));
    draw_brand_mark(&mut pixmap, 14.0, 14.0, 152.0, OpticalTier::Hero);
    pixmap
}

/// Renders the Open Graph social preview card (`1200 x 630` px) in Horological Minimalism style.
pub fn render_og_image() -> Pixmap {
    let mut pixmap = Pixmap::new(1200, 630).expect("valid OG image dimensions");

    // Subtle vertical obsidian gradient backdrop
    if let Some(rect) = Rect::from_xywh(0.0, 0.0, 1200.0, 630.0) {
        let mut paint = Paint::default();
        if let Some(grad) = LinearGradient::new(
            Point::from_xy(0.0, 0.0),
            Point::from_xy(1200.0, 630.0),
            vec![
                GradientStop::new(0.0, Color::from_rgba8(0x10, 0x10, 0x14, 0xFF)),
                GradientStop::new(0.55, rgba(CANVAS_DARK)),
                GradientStop::new(1.0, Color::from_rgba8(0x05, 0x05, 0x07, 0xFF)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            paint.shader = grad;
        } else {
            paint.set_color(rgba(CANVAS_DARK));
        }
        pixmap.fill_rect(rect, &paint, Transform::identity(), None);
    }

    // Subtle outer frame border
    if let Some(frame) = rounded_rect_path(28.0, 28.0, 1144.0, 574.0, 24.0) {
        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        paint.set_color(Color::from_rgba8(0x22, 0x22, 0x28, 0xFF));
        let stroke = Stroke {
            width: 2.0,
            ..Stroke::default()
        };
        pixmap.stroke_path(&frame, &paint, &stroke, Transform::identity(), None);
    }

    // Left hero brand mark
    let mark = render_app_icon(240);
    pixmap.draw_pixmap(
        96,
        195,
        mark.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );

    // Amber accent rule separating brand mark from clock showcase
    fill_rect(&mut pixmap, 384.0, 215.0, 4.0, 200.0, rgba(AMBER_PRIMARY));

    // Right showcase: paired Classic Dark split-flap clock cards ("10" | "10")
    draw_mini_flip_card(&mut pixmap, 444.0, 145.0, 310.0, 340.0, true);
    draw_mini_flip_card(&mut pixmap, 784.0, 145.0, 310.0, 340.0, false);

    // Bottom-left 6-skin palette indicator strip
    let skin_dots = [
        rgba(TILE_TOP_HI),
        Color::from_rgba8(0xF4, 0xF4, 0xF5, 0xFF),
        Color::from_rgba8(0x3F, 0x3F, 0x46, 0xFF),
        Color::from_rgba8(0xEF, 0xE8, 0xDA, 0xFF),
        rgba(AMBER_PRIMARY),
        Color::from_rgba8(0xE1, 0x1D, 0x48, 0xFF),
    ];
    for (idx, color) in skin_dots.iter().enumerate() {
        fill_circle(&mut pixmap, 151.0 + idx as f32 * 26.0, 482.0, 6.0, *color);
    }

    pixmap
}
