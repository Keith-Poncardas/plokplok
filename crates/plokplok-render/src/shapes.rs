//! Shared `tiny-skia` vector path and clip-mask helpers for clock skin renderers.

use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Mask, Paint, Path, PathBuilder, Pixmap, Rect, Stroke,
    Transform,
};

/// Builds a closed rounded-rectangle path using cubic Bezier quarter-circle approximations.
pub(crate) fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, radius: f32) -> Option<Path> {
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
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
pub(crate) fn half_rounded_rect_path(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    round_top: bool,
) -> Option<Path> {
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let r = radius.min(w * 0.5).min(h).max(0.0);
    let k = 0.552_284_8 * r;
    let x1 = x + w;
    let y1 = y + h;

    let mut pb = PathBuilder::new();
    if round_top {
        pb.move_to(x + r, y);
        pb.line_to(x1 - r, y);
        if r > 0.0 {
            pb.cubic_to(x1 - r + k, y, x1, y + r - k, x1, y + r);
        }
        pb.line_to(x1, y1);
        pb.line_to(x, y1);
        pb.line_to(x, y + r);
        if r > 0.0 {
            pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
        }
    } else {
        pb.move_to(x, y);
        pb.line_to(x1, y);
        pb.line_to(x1, y1 - r);
        if r > 0.0 {
            pb.cubic_to(x1, y1 - r + k, x1 - r + k, y1, x1 - r, y1);
        }
        pb.line_to(x + r, y1);
        if r > 0.0 {
            pb.cubic_to(x + r - k, y1, x, y1 - r + k, x, y1 - r);
        }
        pb.line_to(x, y);
    }
    pb.close();
    pb.finish()
}

/// Fills a vector path with an anti-aliased solid color.
pub(crate) fn fill_path_solid(pixmap: &mut Pixmap, path: &Path, color: Color, mask: Option<&Mask>) {
    let mut paint = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    paint.set_color(color);
    pixmap.fill_path(path, &paint, FillRule::Winding, Transform::identity(), mask);
}

/// Fills an axis-aligned rectangle with an anti-aliased solid color.
pub(crate) fn fill_rect_solid(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: Color,
    mask: Option<&Mask>,
) {
    if let Some(rect) = Rect::from_xywh(x, y, w, h) {
        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        paint.set_color(color);
        pixmap.fill_rect(rect, &paint, Transform::identity(), mask);
    }
}

/// Strokes a vector path with an anti-aliased solid color.
pub(crate) fn stroke_path_solid(
    pixmap: &mut Pixmap,
    path: &Path,
    width: f32,
    color: Color,
    mask: Option<&Mask>,
) {
    let mut paint = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    paint.set_color(color);
    let stroke = Stroke {
        width,
        ..Stroke::default()
    };
    pixmap.stroke_path(path, &paint, &stroke, Transform::identity(), mask);
}

/// Creates a rectangular alpha clip mask covering `(x, y, w, h)` on a `width x height` surface.
pub(crate) fn create_rect_mask(
    width: u32,
    height: u32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) -> Option<Mask> {
    let rect = Rect::from_xywh(x, y, w, h)?;
    let path = PathBuilder::from_rect(rect);
    let mut mask = Mask::new(width, height)?;
    mask.fill_path(&path, FillRule::Winding, false, Transform::identity());
    Some(mask)
}

/// Creates an anti-aliased clip mask matching `path` on a `width x height` surface.
pub(crate) fn create_path_mask(width: u32, height: u32, path: &Path) -> Option<Mask> {
    let mut mask = Mask::new(width, height)?;
    mask.fill_path(path, FillRule::Winding, true, Transform::identity());
    Some(mask)
}

/// Fills an anti-aliased circle centered at `(cx, cy)` with `radius`.
pub(crate) fn fill_circle_solid(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    radius: f32,
    color: Color,
    mask: Option<&Mask>,
) {
    if radius <= 0.0 {
        return;
    }
    if let Some(path) = PathBuilder::from_circle(cx, cy, radius) {
        fill_path_solid(pixmap, &path, color, mask);
    }
}

/// Strokes an anti-aliased circle centered at `(cx, cy)` with `radius` and stroke `width`.
pub(crate) fn stroke_circle_solid(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    radius: f32,
    width: f32,
    color: Color,
    mask: Option<&Mask>,
) {
    if radius <= 0.0 || width <= 0.0 {
        return;
    }
    if let Some(path) = PathBuilder::from_circle(cx, cy, radius) {
        stroke_path_solid(pixmap, &path, width, color, mask);
    }
}

/// Strokes an anti-aliased line segment from `from` to `to`.
pub(crate) fn stroke_line_solid(
    pixmap: &mut Pixmap,
    from: (f32, f32),
    to: (f32, f32),
    width: f32,
    cap: LineCap,
    color: Color,
    mask: Option<&Mask>,
) {
    if width <= 0.0 {
        return;
    }
    let mut pb = PathBuilder::new();
    pb.move_to(from.0, from.1);
    pb.line_to(to.0, to.1);
    if let Some(path) = pb.finish() {
        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        paint.set_color(color);
        let stroke = Stroke {
            width,
            line_cap: cap,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), mask);
    }
}

/// Builds a crisp rectangular baton polygon rotated clockwise by `angle_deg` from 12 o'clock
/// around `(cx, cy)`, extending from `start_r` to `end_r` along the radial ray with `half_width`.
pub(crate) fn rotated_baton_path(
    cx: f32,
    cy: f32,
    angle_deg: f32,
    start_r: f32,
    end_r: f32,
    half_width: f32,
) -> Option<Path> {
    if half_width <= 0.0 || (end_r - start_r).abs() <= 1e-4 {
        return None;
    }
    // 0 deg = 12 o'clock (0, -1); clockwise rotation increases angle.
    let rad = (angle_deg - 90.0).to_radians();
    let dir_x = rad.cos();
    let dir_y = rad.sin();
    let perp_x = -dir_y * half_width;
    let perp_y = dir_x * half_width;

    let sx = cx + dir_x * start_r;
    let sy = cy + dir_y * start_r;
    let ex = cx + dir_x * end_r;
    let ey = cy + dir_y * end_r;

    let mut pb = PathBuilder::new();
    pb.move_to(sx - perp_x, sy - perp_y);
    pb.line_to(ex - perp_x, ey - perp_y);
    pb.line_to(ex + perp_x, ey + perp_y);
    pb.line_to(sx + perp_x, sy + perp_y);
    pb.close();
    pb.finish()
}
