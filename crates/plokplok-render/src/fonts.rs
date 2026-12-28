//! Bundled SIL OFL 1.1 typography and pure-Rust `ttf-parser` -> `tiny-skia` vector glyph rasterizer.
//!
//! Zero runtime system-font lookups; strict tabular numeral alignment guarantees digits never
//! shift horizontally across split-flap transitions.

use std::sync::OnceLock;

use tiny_skia::{Color, FillRule, Mask, Paint, Path, PathBuilder, Pixmap, Transform};
use ttf_parser::{Face, GlyphId, OutlineBuilder};

/// Embedded SIL OFL 1.1 condensed bold display typeface for split-flap clock numerals.
const OSWALD_BOLD_TTF: &[u8] = include_bytes!("../../../assets/fonts/Oswald-Bold.ttf");

/// Embedded SIL OFL 1.1 geometric sans typeface for `AM`/`PM` badges and date captions.
const INTER_SEMIBOLD_TTF: &[u8] = include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf");

/// Inter-digit tracking as a fraction of uniform tabular digit cell width.
const TABULAR_DIGIT_TRACKING_RATIO: f32 = 0.05;

/// Semantic font roles bundled directly inside `plokplok-render`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontRole {
    /// Condensed geometric bold numerals (`Oswald Bold`, SIL OFL 1.1).
    DisplayCondensed,
    /// Clean geometric sans (`Inter SemiBold`, SIL OFL 1.1) for `AM`/`PM` and date captions.
    UiSans,
}

/// Cached optical metrics extracted once per bundled typeface in font units.
#[derive(Debug, Clone, Copy)]
pub struct FontMetrics {
    pub units_per_em: f32,
    /// Maximum horizontal advance across ASCII digits `'0'..='9'`.
    pub tabular_digit_advance: f32,
    /// Union vertical bounding box bottom of ASCII digits `'0'..='9'` (font Y-up).
    pub digit_y_min: f32,
    /// Union vertical bounding box top of ASCII digits `'0'..='9'` (font Y-up).
    pub digit_y_max: f32,
    /// Optical cap-height bottom (font Y-up) for uppercase badges and captions.
    pub cap_y_min: f32,
    /// Optical cap-height top (font Y-up) for uppercase badges and captions.
    pub cap_y_max: f32,
}

impl FontMetrics {
    /// Optical height of numerals `'0'..='9'` in font units.
    pub fn digit_height(self) -> f32 {
        (self.digit_y_max - self.digit_y_min).max(1.0)
    }

    /// Optical vertical midpoint of numerals `'0'..='9'` in font units.
    pub fn digit_mid_y(self) -> f32 {
        0.5 * (self.digit_y_min + self.digit_y_max)
    }

    /// Optical cap height in font units.
    pub fn cap_height(self) -> f32 {
        (self.cap_y_max - self.cap_y_min).max(1.0)
    }

    /// Optical vertical midpoint of uppercase characters in font units.
    pub fn cap_mid_y(self) -> f32 {
        0.5 * (self.cap_y_min + self.cap_y_max)
    }
}

struct CachedFont {
    bytes: &'static [u8],
    metrics: FontMetrics,
}

impl CachedFont {
    fn load(bytes: &'static [u8]) -> Self {
        let face = Face::parse(bytes, 0).expect("bundled SIL OFL font must be valid TrueType");
        let units_per_em = f32::from(face.units_per_em()).max(1.0);

        let mut max_digit_adv = 0.0_f32;
        let mut digit_y_min = f32::INFINITY;
        let mut digit_y_max = f32::NEG_INFINITY;

        for ch in '0'..='9' {
            if let Some(gid) = face.glyph_index(ch) {
                if let Some(adv) = face.glyph_hor_advance(gid) {
                    max_digit_adv = max_digit_adv.max(f32::from(adv));
                }
                if let Some(bbox) = face.glyph_bounding_box(gid) {
                    digit_y_min = digit_y_min.min(f32::from(bbox.y_min));
                    digit_y_max = digit_y_max.max(f32::from(bbox.y_max));
                }
            }
        }

        if max_digit_adv <= 0.0 {
            max_digit_adv = units_per_em * 0.55;
        }
        if !digit_y_min.is_finite() || !digit_y_max.is_finite() || digit_y_max <= digit_y_min {
            digit_y_min = 0.0;
            digit_y_max = units_per_em * 0.72;
        }

        let mut cap_y_min = f32::INFINITY;
        let mut cap_y_max = f32::NEG_INFINITY;
        for ch in ['H', 'A', 'M', 'P', 'E'] {
            if let Some(gid) = face.glyph_index(ch) {
                if let Some(bbox) = face.glyph_bounding_box(gid) {
                    cap_y_min = cap_y_min.min(f32::from(bbox.y_min));
                    cap_y_max = cap_y_max.max(f32::from(bbox.y_max));
                }
            }
        }
        if !cap_y_min.is_finite() || !cap_y_max.is_finite() || cap_y_max <= cap_y_min {
            cap_y_min = digit_y_min;
            cap_y_max = digit_y_max;
        }

        Self {
            bytes,
            metrics: FontMetrics {
                units_per_em,
                tabular_digit_advance: max_digit_adv,
                digit_y_min,
                digit_y_max,
                cap_y_min,
                cap_y_max,
            },
        }
    }

    fn face(&self) -> Face<'static> {
        Face::parse(self.bytes, 0).expect("cached bundled font remains valid")
    }
}

fn cached_font(role: FontRole) -> &'static CachedFont {
    static DISPLAY_FONT: OnceLock<CachedFont> = OnceLock::new();
    static UI_SANS_FONT: OnceLock<CachedFont> = OnceLock::new();

    match role {
        FontRole::DisplayCondensed => {
            DISPLAY_FONT.get_or_init(|| CachedFont::load(OSWALD_BOLD_TTF))
        }
        FontRole::UiSans => UI_SANS_FONT.get_or_init(|| CachedFont::load(INTER_SEMIBOLD_TTF)),
    }
}

/// Returns cached optical metrics for a bundled [`FontRole`].
pub fn font_metrics(role: FontRole) -> FontMetrics {
    cached_font(role).metrics
}

/// Computes the uniform pixel width of a single tabular digit cell at `cap_height`.
pub fn tabular_digit_cell_width(role: FontRole, cap_height: f32) -> f32 {
    let m = font_metrics(role);
    let scale = cap_height / m.digit_height();
    m.tabular_digit_advance * scale
}

/// Computes the exact horizontal pixel span of `count` tabular digits at `cap_height`.
pub fn measure_tabular_digit_run(role: FontRole, count: usize, cap_height: f32) -> f32 {
    if count == 0 {
        return 0.0;
    }
    let cell = tabular_digit_cell_width(role, cap_height);
    let tracking = cell * TABULAR_DIGIT_TRACKING_RATIO;
    (count as f32) * cell + ((count.saturating_sub(1)) as f32) * tracking
}

/// Adapter converting `ttf_parser` glyph outline commands directly into a `tiny_skia::Path`.
struct SkiaOutlineBuilder {
    pb: PathBuilder,
    scale: f32,
    origin_x: f32,
    baseline_y: f32,
}

impl SkiaOutlineBuilder {
    fn new(scale: f32, origin_x: f32, baseline_y: f32) -> Self {
        Self {
            pb: PathBuilder::new(),
            scale,
            origin_x,
            baseline_y,
        }
    }

    #[inline]
    fn map_x(&self, x: f32) -> f32 {
        self.origin_x + x * self.scale
    }

    #[inline]
    fn map_y(&self, y: f32) -> f32 {
        self.baseline_y - y * self.scale
    }

    fn finish(self) -> Option<Path> {
        self.pb.finish()
    }
}

impl OutlineBuilder for SkiaOutlineBuilder {
    fn move_to(&mut self, x: f32, y: f32) {
        self.pb.move_to(self.map_x(x), self.map_y(y));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.pb.line_to(self.map_x(x), self.map_y(y));
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.pb
            .quad_to(self.map_x(x1), self.map_y(y1), self.map_x(x), self.map_y(y));
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.pb.cubic_to(
            self.map_x(x1),
            self.map_y(y1),
            self.map_x(x2),
            self.map_y(y2),
            self.map_x(x),
            self.map_y(y),
        );
    }

    fn close(&mut self) {
        self.pb.close();
    }
}

/// Builds a `tiny_skia::Path` for a single glyph in `role` at `(origin_x, baseline_y)` and `scale`.
pub(crate) fn build_glyph_path(
    face: &Face<'_>,
    gid: GlyphId,
    scale: f32,
    origin_x: f32,
    baseline_y: f32,
) -> Option<Path> {
    let mut builder = SkiaOutlineBuilder::new(scale, origin_x, baseline_y);
    face.outline_glyph(gid, &mut builder)?;
    builder.finish()
}

/// Placement & styling configuration for tabular numeral drawing.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TabularDigitsStyle {
    pub role: FontRole,
    pub center_x: f32,
    pub center_y: f32,
    pub target_cap_height: f32,
    pub max_width: f32,
    /// Reference digit count (`2` for split-flap cards) so 1-digit and 2-digit tiles match height.
    pub reference_digits: usize,
    pub color: Color,
}

/// Draws tabular numerals centered optically on `(center_x, center_y)` with zero horizontal jitter.
pub(crate) fn draw_tabular_digits_centered(
    pixmap: &mut Pixmap,
    text: &str,
    style: TabularDigitsStyle,
    mask: Option<&Mask>,
) {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() || style.target_cap_height <= 0.0 || style.max_width <= 0.0 {
        return;
    }

    let font = cached_font(style.role);
    let face = font.face();
    let m = font.metrics;

    // Fit cap height using max(chars.len(), reference_digits) so "9" and "00" share identical height.
    let fit_count = chars.len().max(style.reference_digits).max(1);
    let raw_fit_w = measure_tabular_digit_run(style.role, fit_count, style.target_cap_height);
    let fit_ratio = if raw_fit_w > style.max_width {
        style.max_width / raw_fit_w
    } else {
        1.0
    };
    let effective_cap_h = style.target_cap_height * fit_ratio;
    let scale = effective_cap_h / m.digit_height();
    let cell_w = m.tabular_digit_advance * scale;
    let tracking = cell_w * TABULAR_DIGIT_TRACKING_RATIO;
    let total_w = (chars.len() as f32) * cell_w + (chars.len().saturating_sub(1) as f32) * tracking;

    let start_x = style.center_x - total_w * 0.5;
    let baseline_y = style.center_y + m.digit_mid_y() * scale;

    let mut paint = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    paint.set_color(style.color);

    for (idx, ch) in chars.iter().enumerate() {
        let Some(gid) = face.glyph_index(*ch) else {
            continue;
        };
        let cell_x = start_x + (idx as f32) * (cell_w + tracking);

        // Center each glyph's ink bounding box inside its uniform tabular cell.
        let glyph_origin_x = if let Some(bbox) = face.glyph_bounding_box(gid) {
            let ink_mid = 0.5 * (f32::from(bbox.x_min) + f32::from(bbox.x_max)) * scale;
            cell_x + cell_w * 0.5 - ink_mid
        } else {
            cell_x
        };

        if let Some(path) = build_glyph_path(&face, gid, scale, glyph_origin_x, baseline_y) {
            pixmap.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                mask,
            );
        }
    }
}

/// Placement & styling configuration for proportional UI/caption text (`AM`/`PM`, date captions).
#[derive(Debug, Clone, Copy)]
pub(crate) struct TextStyle {
    pub role: FontRole,
    pub cap_height: f32,
    /// Additional letter spacing as a fraction of `cap_height`.
    pub tracking_ratio: f32,
    pub max_width: Option<f32>,
    pub color: Color,
}

fn measure_proportional_units(face: &Face<'_>, text: &str, tracking_units: f32) -> f32 {
    let mut total = 0.0_f32;
    let mut count = 0_usize;
    for ch in text.chars() {
        if let Some(gid) = face.glyph_index(ch) {
            let adv = face.glyph_hor_advance(gid).map_or(0.0, f32::from);
            total += adv;
            count += 1;
        }
    }
    if count > 1 {
        total += ((count - 1) as f32) * tracking_units;
    }
    total
}

/// Draws proportional text anchored at top-left `(x, y)` (top of cap height aligned to `y`).
pub(crate) fn draw_text_top_left(
    pixmap: &mut Pixmap,
    text: &str,
    x: f32,
    y: f32,
    style: TextStyle,
    mask: Option<&Mask>,
) {
    if text.is_empty() || style.cap_height <= 0.0 {
        return;
    }
    let font = cached_font(style.role);
    let face = font.face();
    let m = font.metrics;

    let mut scale = style.cap_height / m.cap_height();
    let tracking_units = style.tracking_ratio * m.cap_height();
    if let Some(max_w) = style.max_width {
        let raw_w = measure_proportional_units(&face, text, tracking_units) * scale;
        if raw_w > max_w && raw_w > 0.0 {
            scale *= max_w / raw_w;
        }
    }

    let baseline_y = y + m.cap_y_max * scale;
    let mut cursor_x = x;
    let mut paint = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    paint.set_color(style.color);

    for ch in text.chars() {
        let Some(gid) = face.glyph_index(ch) else {
            continue;
        };
        if let Some(path) = build_glyph_path(&face, gid, scale, cursor_x, baseline_y) {
            pixmap.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                mask,
            );
        }
        let adv = face.glyph_hor_advance(gid).map_or(0.0, f32::from);
        cursor_x += (adv + tracking_units) * scale;
    }
}

/// Draws proportional text centered optically around `(center_x, center_y)`.
pub(crate) fn draw_text_centered(
    pixmap: &mut Pixmap,
    text: &str,
    center_x: f32,
    center_y: f32,
    style: TextStyle,
    mask: Option<&Mask>,
) {
    if text.is_empty() || style.cap_height <= 0.0 {
        return;
    }
    let font = cached_font(style.role);
    let face = font.face();
    let m = font.metrics;

    let mut scale = style.cap_height / m.cap_height();
    let tracking_units = style.tracking_ratio * m.cap_height();
    let total_units = measure_proportional_units(&face, text, tracking_units);
    if let Some(max_w) = style.max_width {
        let raw_w = total_units * scale;
        if raw_w > max_w && raw_w > 0.0 {
            scale *= max_w / raw_w;
        }
    }

    let total_w = total_units * scale;
    let baseline_y = center_y + m.cap_mid_y() * scale;
    let mut cursor_x = center_x - total_w * 0.5;

    let mut paint = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    paint.set_color(style.color);

    for ch in text.chars() {
        let Some(gid) = face.glyph_index(ch) else {
            continue;
        };
        if let Some(path) = build_glyph_path(&face, gid, scale, cursor_x, baseline_y) {
            pixmap.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                mask,
            );
        }
        let adv = face.glyph_hor_advance(gid).map_or(0.0, f32::from);
        cursor_x += (adv + tracking_units) * scale;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_bundled_sil_ofl_fonts_load_and_produce_vector_glyph_paths() {
        for role in [FontRole::DisplayCondensed, FontRole::UiSans] {
            let font = cached_font(role);
            let face = font.face();
            let metrics = font.metrics;
            assert!(metrics.units_per_em > 0.0);
            assert!(metrics.digit_height() > 0.0);
            assert!(metrics.cap_height() > 0.0);

            for ch in "0123456789AMP:SunDec,".chars() {
                let gid = face
                    .glyph_index(ch)
                    .unwrap_or_else(|| panic!("missing glyph '{ch}' in {role:?}"));
                let path = build_glyph_path(&face, gid, 0.1, 0.0, 100.0);
                assert!(
                    path.is_some(),
                    "expected non-empty outline path for '{ch}' in {role:?}"
                );
            }
        }
    }

    #[test]
    fn tabular_digit_cells_have_strictly_identical_widths_for_0_through_9() {
        let cap_h = 200.0;
        let single_cell = tabular_digit_cell_width(FontRole::DisplayCondensed, cap_h);
        assert!(single_cell > 0.0);

        let one_digit_run = measure_tabular_digit_run(FontRole::DisplayCondensed, 1, cap_h);
        assert!((one_digit_run - single_cell).abs() < 1e-4);

        let two_digit_run = measure_tabular_digit_run(FontRole::DisplayCondensed, 2, cap_h);
        assert!(two_digit_run > 2.0 * single_cell);

        // Rendering every digit '0'..'9' produces visible non-zero ink pixels.
        for d in '0'..='9' {
            let mut pixmap = Pixmap::new(160, 200).expect("valid pixmap");
            let text = d.to_string();
            draw_tabular_digits_centered(
                &mut pixmap,
                &text,
                TabularDigitsStyle {
                    role: FontRole::DisplayCondensed,
                    center_x: 80.0,
                    center_y: 100.0,
                    target_cap_height: 140.0,
                    max_width: 140.0,
                    reference_digits: 2,
                    color: Color::WHITE,
                },
                None,
            );
            let lit_pixels = pixmap.pixels().iter().filter(|p| p.alpha() > 0).count();
            assert!(lit_pixels > 200, "digit '{d}' rendered too few pixels");
        }
    }

    #[test]
    fn missing_glyph_does_not_panic() {
        let mut pixmap = Pixmap::new(120, 60).expect("valid pixmap");
        draw_text_centered(
            &mut pixmap,
            "AM\u{FFFF}PM",
            60.0,
            30.0,
            TextStyle {
                role: FontRole::UiSans,
                cap_height: 20.0,
                tracking_ratio: 0.04,
                max_width: Some(100.0),
                color: Color::WHITE,
            },
            None,
        );
        assert!(pixmap.pixels().iter().any(|p| p.alpha() > 0));
    }
}
