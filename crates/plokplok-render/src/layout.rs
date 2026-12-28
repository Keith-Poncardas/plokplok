//! Resolution- and orientation-independent proportional layout solver for split-flap clock skins.
//!
//! Aligns with `docs/design/design-system.md` Sections 5.1 & 5.2 and `docs/design/tokens.json`.

use plokplok_core::{AppConfig, ClockSnapshot, PixelOffset};

/// Split-flap tile corner radius as a ratio of tile width (`docs/design/tokens.json` `radii.tileRatio`).
pub const TILE_CORNER_RADIUS_RATIO: f32 = 0.08;
/// Horizontal/vertical gap between adjacent tiles as a ratio of tile width (`~4.5%`).
pub const TILE_GAP_RATIO: f32 = 0.045;
/// Tile aspect ratio (`width / height`), tuned to match `docs/design/references/fliqlo-reference.jpg`.
pub const TILE_ASPECT_RATIO: f32 = 0.96;
/// Safe viewport margin ratio on each side (`6%`).
pub const SAFE_MARGIN_RATIO: f32 = 0.06;
/// Base cluster occupancy of limiting viewport dimension at `scale = 100%` (`~72%`).
pub const BASE_VIEWPORT_FILL_RATIO: f32 = 0.72;

const DATE_GAP_RATIO: f32 = 0.055;
const DATE_HEIGHT_RATIO: f32 = 0.078;

/// Display orientation inferred automatically from viewport aspect ratio (`width >= height`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Orientation {
    /// Horizontal layout (`width >= height`): tiles arranged side-by-side.
    Landscape,
    /// Vertical layout (`width < height`): tiles stacked top-to-bottom.
    Portrait,
}

impl Orientation {
    /// Classifies orientation using Design System Section 5.2 (`aspect >= 1.0` → Landscape).
    pub const fn from_dimensions(width: u32, height: u32) -> Self {
        if width >= height {
            Self::Landscape
        } else {
            Self::Portrait
        }
    }
}

/// Axis-aligned floating-point rectangle in surface pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl RectF {
    /// Constructs a new rectangle from origin and extents.
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Right edge X coordinate (`x + width`).
    pub fn right(self) -> f32 {
        self.x + self.width
    }

    /// Bottom edge Y coordinate (`y + height`).
    pub fn bottom(self) -> f32 {
        self.y + self.height
    }

    /// Horizontal center X coordinate.
    pub fn center_x(self) -> f32 {
        self.x + self.width * 0.5
    }

    /// Vertical center Y coordinate.
    pub fn center_y(self) -> f32 {
        self.y + self.height * 0.5
    }

    /// Upper half of this rectangle (above the horizontal center hinge).
    pub fn top_half(self) -> Self {
        Self::new(self.x, self.y, self.width, self.height * 0.5)
    }

    /// Lower half of this rectangle (below the horizontal center hinge).
    pub fn bottom_half(self) -> Self {
        let half_h = self.height * 0.5;
        Self::new(self.x, self.y + half_h, self.width, half_h)
    }

    /// Returns a copy translated by `(dx, dy)`.
    pub fn translated(self, dx: f32, dy: f32) -> Self {
        Self::new(self.x + dx, self.y + dy, self.width, self.height)
    }

    /// Returns `true` if `self` is completely enclosed within `outer` (with floating-point tolerance).
    pub fn contained_within(self, outer: Self) -> bool {
        const EPS: f32 = 0.5;
        self.x >= outer.x - EPS
            && self.y >= outer.y - EPS
            && self.right() <= outer.right() + EPS
            && self.bottom() <= outer.bottom() + EPS
    }
}

/// Complete, pixel-accurate layout specification for a split-flap clock frame.
#[derive(Debug, Clone, PartialEq)]
pub struct SplitFlapLayout {
    pub viewport: RectF,
    pub safe_bounds: RectF,
    pub orientation: Orientation,
    /// Ordered flip tiles: `[HH, MM]` or `[HH, MM, SS]` when `show_seconds` is enabled.
    pub tiles: Vec<RectF>,
    /// Proportional corner radius (`~8%` of tile width).
    pub corner_radius: f32,
    /// Horizontal center hinge thickness in pixels.
    pub hinge_height: f32,
    /// Hairline outer tile border stroke width in pixels.
    pub border_width: f32,
    /// Optical cap-height target for primary split-flap numerals.
    pub digit_cap_height: f32,
    /// Maximum usable horizontal width inside a single tile for 2-digit numerals.
    pub digit_max_width: f32,
    /// Optional top-left anchor `(x, y)` inside the hour tile for `AM`/`PM`.
    pub meridiem_origin: Option<(f32, f32)>,
    /// Optical cap-height for the `AM`/`PM` indicator.
    pub meridiem_cap_height: f32,
    /// Optional centered anchor `(cx, cy)` for the date caption below the tiles.
    pub date_center: Option<(f32, f32)>,
    /// Optional bounding box for the date caption (for containment verification).
    pub date_bounds: Option<RectF>,
    /// Optical cap-height for the date caption.
    pub date_cap_height: f32,
    /// Final clamped OLED pixel-shift translation `(dx, dy)` applied to the cluster.
    pub applied_shift: (f32, f32),
}

impl SplitFlapLayout {
    /// Returns the union bounding box enclosing all tiles and the optional date caption.
    pub fn cluster_bounds(&self) -> RectF {
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;

        for tile in &self.tiles {
            min_x = min_x.min(tile.x);
            min_y = min_y.min(tile.y);
            max_x = max_x.max(tile.right());
            max_y = max_y.max(tile.bottom());
        }
        if let Some(date) = self.date_bounds {
            min_x = min_x.min(date.x);
            min_y = min_y.min(date.y);
            max_x = max_x.max(date.right());
            max_y = max_y.max(date.bottom());
        }

        if !min_x.is_finite() {
            return RectF::new(0.0, 0.0, 0.0, 0.0);
        }
        RectF::new(min_x, min_y, max_x - min_x, max_y - min_y)
    }
}

/// Computes the viewport rectangle and `6%` safe-margin bounds for `width x height`.
pub(crate) fn viewport_and_safe_bounds(width: u32, height: u32) -> (RectF, RectF) {
    let w = width.max(1) as f32;
    let h = height.max(1) as f32;
    let viewport = RectF::new(0.0, 0.0, w, h);
    let margin_x = w * SAFE_MARGIN_RATIO;
    let margin_y = h * SAFE_MARGIN_RATIO;
    let safe_bounds = RectF::new(
        margin_x,
        margin_y,
        (w - 2.0 * margin_x).max(1.0),
        (h - 2.0 * margin_y).max(1.0),
    );
    (viewport, safe_bounds)
}

/// Scales OLED `pixel_shift` proportionally for compact viewports and clamps strictly inside `safe_bounds`.
pub(crate) fn clamp_oled_shift(
    viewport: RectF,
    safe_bounds: RectF,
    cluster_w: f32,
    cluster_h: f32,
    pixel_shift: PixelOffset,
) -> (f32, f32) {
    let shift_scale = (viewport.width.min(viewport.height) / 720.0).min(1.0);
    let slack_x = ((safe_bounds.width - cluster_w) * 0.5).max(0.0);
    let slack_y = ((safe_bounds.height - cluster_h) * 0.5).max(0.0);
    let shift_x = (f32::from(pixel_shift.x) * shift_scale).clamp(-slack_x, slack_x);
    let shift_y = (f32::from(pixel_shift.y) * shift_scale).clamp(-slack_y, slack_y);
    (shift_x, shift_y)
}

/// Solves responsive split-flap tile, meridiem, date, and OLED shift geometry for `width x height`.
pub fn compute_split_flap_layout(
    width: u32,
    height: u32,
    snapshot: &ClockSnapshot,
    config: &AppConfig,
) -> SplitFlapLayout {
    let (viewport, safe_bounds) = viewport_and_safe_bounds(width, height);
    let w = viewport.width;
    let h = viewport.height;

    let orientation = Orientation::from_dimensions(width, height);
    let tile_count: usize = if snapshot.seconds_visible { 3 } else { 2 };
    let count_f = tile_count as f32;
    let has_date = snapshot.date_text.is_some();

    // Cluster proportions normalized to tile_height = 1.0
    let unit_tile_w = TILE_ASPECT_RATIO;
    let unit_gap = unit_tile_w * TILE_GAP_RATIO;
    let unit_date_extra_h = if has_date {
        DATE_GAP_RATIO + DATE_HEIGHT_RATIO
    } else {
        0.0
    };

    let (unit_cluster_w, unit_cluster_h) = match orientation {
        Orientation::Landscape => (
            count_f * unit_tile_w + (count_f - 1.0) * unit_gap,
            1.0 + unit_date_extra_h,
        ),
        Orientation::Portrait => (
            unit_tile_w,
            count_f + (count_f - 1.0) * unit_gap + unit_date_extra_h,
        ),
    };

    // Base size at scale=100% fills ~72% of the limiting viewport dimension.
    let base_w = w * BASE_VIEWPORT_FILL_RATIO;
    let base_h = h * BASE_VIEWPORT_FILL_RATIO;
    let base_tile_h = (base_w / unit_cluster_w).min(base_h / unit_cluster_h);

    // Apply user scale (50..=125%) and clamp strictly inside 6% safe margins.
    // Snap tile height to an even integer and tile width/gap to integers so the horizontal
    // midline (`tile_h * 0.5`) lands on an exact pixel boundary and static vs. animated tiles
    // align pixel-for-pixel with zero sub-pixel snap jitter.
    let scale_factor = config.scale_factor();
    let max_safe_tile_h =
        (safe_bounds.width / unit_cluster_w).min(safe_bounds.height / unit_cluster_h);
    let raw_tile_h = (base_tile_h * scale_factor).min(max_safe_tile_h).max(2.0);
    let even_tile_h = ((raw_tile_h.floor() as u32) & !1).max(2) as f32;
    let tile_h = even_tile_h;
    let tile_w = (tile_h * unit_tile_w).floor().max(2.0);
    let gap = (tile_w * TILE_GAP_RATIO).floor().max(1.0);

    let tiles_span_w = match orientation {
        Orientation::Landscape => count_f * tile_w + (count_f - 1.0) * gap,
        Orientation::Portrait => tile_w,
    };
    let tiles_span_h = match orientation {
        Orientation::Landscape => tile_h,
        Orientation::Portrait => count_f * tile_h + (count_f - 1.0) * gap,
    };

    let date_gap = if has_date {
        (tile_h * DATE_GAP_RATIO).floor()
    } else {
        0.0
    };
    let date_cap_height = (tile_h * DATE_HEIGHT_RATIO).floor().max(6.0);
    let date_box_h = if has_date { date_cap_height } else { 0.0 };

    let cluster_w = tiles_span_w;
    let cluster_h = tiles_span_h + date_gap + date_box_h;

    // Proportional OLED shift scaled down on compact previews and clamped inside safe_bounds.
    let (raw_shift_x, raw_shift_y) = clamp_oled_shift(
        viewport,
        safe_bounds,
        cluster_w,
        cluster_h,
        snapshot.pixel_shift,
    );
    let base_origin_x = (safe_bounds.center_x() - cluster_w * 0.5).round();
    let base_origin_y = (safe_bounds.center_y() - cluster_h * 0.5).round();
    let min_origin_x = safe_bounds.x.ceil();
    let max_origin_x = (safe_bounds.right() - cluster_w).floor().max(min_origin_x);
    let min_origin_y = safe_bounds.y.ceil();
    let max_origin_y = (safe_bounds.bottom() - cluster_h).floor().max(min_origin_y);

    let clamped_base_x = base_origin_x.clamp(min_origin_x, max_origin_x);
    let clamped_base_y = base_origin_y.clamp(min_origin_y, max_origin_y);
    let origin_x = (clamped_base_x + raw_shift_x.round()).clamp(min_origin_x, max_origin_x);
    let origin_y = (clamped_base_y + raw_shift_y.round()).clamp(min_origin_y, max_origin_y);
    let shift_x = origin_x - clamped_base_x;
    let shift_y = origin_y - clamped_base_y;

    let mut tiles = Vec::with_capacity(tile_count);
    for idx in 0..tile_count {
        let i = idx as f32;
        let rect = match orientation {
            Orientation::Landscape => {
                RectF::new(origin_x + i * (tile_w + gap), origin_y, tile_w, tile_h)
            }
            Orientation::Portrait => {
                RectF::new(origin_x, origin_y + i * (tile_h + gap), tile_w, tile_h)
            }
        };
        tiles.push(rect);
    }

    let corner_radius = (tile_w * TILE_CORNER_RADIUS_RATIO).max(1.0);
    let hinge_height = (tile_h * 0.014).max(1.0);
    let border_width = (tile_w * 0.004).clamp(1.0, 2.5);

    // Tall bold condensed numerals filling ~70% of tile height, matching fliqlo-reference.jpg.
    let digit_cap_height = tile_h * 0.70;
    let digit_max_width = tile_w * 0.80;

    let meridiem_cap_height = (tile_h * 0.088).max(4.5);
    let meridiem_origin = snapshot.meridiem.map(|_| {
        let hour_tile = tiles[0];
        (hour_tile.x + tile_w * 0.082, hour_tile.y + tile_h * 0.082)
    });

    let (date_center, date_bounds) = if has_date {
        let date_top = origin_y + tiles_span_h + date_gap;
        let date_w = cluster_w.min(safe_bounds.width);
        let cx = origin_x + cluster_w * 0.5;
        let cy = date_top + date_box_h * 0.5;
        (
            Some((cx, cy)),
            Some(RectF::new(cx - date_w * 0.5, date_top, date_w, date_box_h)),
        )
    } else {
        (None, None)
    };

    SplitFlapLayout {
        viewport,
        safe_bounds,
        orientation,
        tiles,
        corner_radius,
        hinge_height,
        border_width,
        digit_cap_height,
        digit_max_width,
        meridiem_origin,
        meridiem_cap_height,
        date_center,
        date_bounds,
        date_cap_height,
        applied_shift: (shift_x, shift_y),
    }
}

#[cfg(test)]
mod tests {
    use plokplok_core::{ClockDateTime, PixelOffset, TimeFormat, Weekday};

    use super::*;

    fn sample_snapshot(config: &AppConfig) -> ClockSnapshot {
        let dt = ClockDateTime::new(2026, 12, 27, Weekday::Sun, 9, 5, 42, 0);
        ClockSnapshot::from_datetime(dt, config)
    }

    #[test]
    fn landscape_places_tiles_side_by_side_and_portrait_stacks_vertically() {
        let cfg = AppConfig::default();
        let snap = sample_snapshot(&cfg);

        let land = compute_split_flap_layout(1920, 1080, &snap, &cfg);
        assert_eq!(land.orientation, Orientation::Landscape);
        assert_eq!(land.tiles.len(), 2);
        assert!(land.tiles[0].right() < land.tiles[1].x);
        assert!((land.tiles[0].y - land.tiles[1].y).abs() < 1e-3);

        let port = compute_split_flap_layout(1080, 1920, &snap, &cfg);
        assert_eq!(port.orientation, Orientation::Portrait);
        assert_eq!(port.tiles.len(), 2);
        assert!(port.tiles[0].bottom() < port.tiles[1].y);
        assert!((port.tiles[0].x - port.tiles[1].x).abs() < 1e-3);

        // Square viewport classifies as Landscape (aspect >= 1.0)
        let sq = compute_split_flap_layout(1000, 1000, &snap, &cfg);
        assert_eq!(sq.orientation, Orientation::Landscape);
    }

    #[test]
    fn corner_radius_matches_eight_percent_of_tile_width() {
        let cfg = AppConfig::default();
        let snap = sample_snapshot(&cfg);
        let layout = compute_split_flap_layout(1920, 1080, &snap, &cfg);
        let ratio = layout.corner_radius / layout.tiles[0].width;
        assert!((ratio - TILE_CORNER_RADIUS_RATIO).abs() < 1e-4);
    }

    #[test]
    fn all_resolutions_scales_seconds_date_and_oled_shift_stay_inside_safe_bounds() {
        let resolutions = [
            (1920, 1080),
            (1080, 1920),
            (400, 225),
            (3440, 1440),
            (1000, 1000),
            (160, 90),
        ];

        for &(w, h) in &resolutions {
            for scale in [50, 75, 100, 125] {
                for show_seconds in [false, true] {
                    for show_date in [false, true] {
                        let cfg = AppConfig {
                            scale,
                            show_seconds,
                            show_date,
                            time_format: TimeFormat::Hour12,
                            oled_pixel_shift: true,
                            ..AppConfig::default()
                        };
                        let mut snap = sample_snapshot(&cfg);
                        snap.pixel_shift = PixelOffset { x: 24, y: -24 };

                        let layout = compute_split_flap_layout(w, h, &snap, &cfg);
                        assert_eq!(layout.tiles.len(), if show_seconds { 3 } else { 2 });
                        assert!(
                            layout.cluster_bounds().contained_within(layout.safe_bounds),
                            "cluster overflowed safe bounds at {w}x{h} scale={scale} sec={show_seconds} date={show_date}: {:?} vs {:?}",
                            layout.cluster_bounds(),
                            layout.safe_bounds
                        );
                        assert!(layout.cluster_bounds().contained_within(layout.viewport));
                        assert!(layout.meridiem_origin.is_some());
                        assert_eq!(layout.date_center.is_some(), show_date);
                    }
                }
            }
        }
    }

    #[test]
    fn oled_shift_moves_tiles_when_enabled_and_stays_zero_when_disabled() {
        let cfg_off = AppConfig {
            oled_pixel_shift: false,
            ..AppConfig::default()
        };
        let snap_off = sample_snapshot(&cfg_off);
        let layout_off = compute_split_flap_layout(1920, 1080, &snap_off, &cfg_off);
        assert_eq!(layout_off.applied_shift, (0.0, 0.0));

        let cfg_on = AppConfig {
            oled_pixel_shift: true,
            ..AppConfig::default()
        };
        let mut snap_on = sample_snapshot(&cfg_on);
        snap_on.pixel_shift = PixelOffset { x: 14, y: -11 };
        let layout_on = compute_split_flap_layout(1920, 1080, &snap_on, &cfg_on);
        assert!((layout_on.applied_shift.0 - 14.0).abs() < 1e-4);
        assert!((layout_on.applied_shift.1 - (-11.0)).abs() < 1e-4);
        assert!((layout_on.tiles[0].x - layout_off.tiles[0].x - 14.0).abs() < 1e-4);
        assert!((layout_on.tiles[0].y - layout_off.tiles[0].y - (-11.0)).abs() < 1e-4);
    }
}
