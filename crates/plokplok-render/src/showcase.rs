//! Deterministic pure-Rust showcase & application mockup PNG generator for `docs/media/`.
//!
//! Renders all 11 official visual previews (brand banner, compact management GUI Dark/Light
//! mockups, fullscreen dual-orientation preview, 6-skin gallery, and all 6 full-resolution clock
//! skins) directly from [`ClockRenderer`], [`render_skin_swatch`], [`crate::brand::render_app_icon`],
//! and Horological Minimalism tokens with zero external tools or host font dependencies.

use std::fs;
use std::path::{Path, PathBuf};

use plokplok_core::{
    ALL_SKIN_IDS, AppConfig, ClockDateTime, ClockSnapshot, MonitorMode, RgbColor, SkinId,
    TimeFormat, TransitionMode, Weekday,
};
use tiny_skia::{Color, FilterQuality, PathBuilder, Pixmap, PixmapPaint, Transform};

use crate::brand::render_app_icon;
use crate::color::rgb_to_skia;
use crate::engine::{ClockRenderer, RenderFrame, render_skin_swatch};
use crate::fonts::{FontRole, TextStyle, draw_text_centered, draw_text_top_left};
use crate::shapes::{
    create_path_mask, fill_path_solid, fill_rect_solid, rounded_rect_path, stroke_path_solid,
};
use crate::surface::{RenderError, RenderSurface};

/// Specification of a single official visual showcase PNG under `docs/media/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShowcaseSpec {
    /// Relative filename inside `docs/media/`.
    pub rel_path: &'static str,
    /// Expected image width in pixels.
    pub width: u32,
    /// Expected image height in pixels.
    pub height: u32,
}

/// Complete canonical inventory of all 11 official PNG showcases under `docs/media/`.
pub const EXPECTED_MEDIA_ASSETS: &[ShowcaseSpec] = &[
    ShowcaseSpec {
        rel_path: "brand-banner.png",
        width: 1280,
        height: 420,
    },
    ShowcaseSpec {
        rel_path: "gui-main.png",
        width: 1400,
        height: 940,
    },
    ShowcaseSpec {
        rel_path: "gui-skin-selector.png",
        width: 1400,
        height: 940,
    },
    ShowcaseSpec {
        rel_path: "fullscreen-preview.png",
        width: 1440,
        height: 860,
    },
    ShowcaseSpec {
        rel_path: "skins-gallery.png",
        width: 1440,
        height: 900,
    },
    ShowcaseSpec {
        rel_path: "skin-classic-dark.png",
        width: 1280,
        height: 720,
    },
    ShowcaseSpec {
        rel_path: "skin-light-edition.png",
        width: 1280,
        height: 720,
    },
    ShowcaseSpec {
        rel_path: "skin-midnight-oled.png",
        width: 1280,
        height: 720,
    },
    ShowcaseSpec {
        rel_path: "skin-warm-paper.png",
        width: 1280,
        height: 720,
    },
    ShowcaseSpec {
        rel_path: "skin-retro-amber.png",
        width: 1280,
        height: 720,
    },
    ShowcaseSpec {
        rel_path: "skin-swiss-analog.png",
        width: 1280,
        height: 720,
    },
];

/// Canonical horological showcase timestamp (`Mon, Dec 28, 2026 — 10:09:36`).
fn showcase_datetime() -> ClockDateTime {
    ClockDateTime::new(2026, 12, 28, Weekday::Mon, 10, 9, 36, 0)
}

/// Previous minute timestamp (`10:08:59`) used for mid-flip 2.5D split-flap showcases.
fn showcase_prev_datetime() -> ClockDateTime {
    ClockDateTime::new(2026, 12, 28, Weekday::Mon, 10, 8, 59, 0)
}

fn hex_color(hex: u32, alpha: u8) -> Color {
    rgb_to_skia(RgbColor::from_hex(hex), alpha)
}

fn new_pixmap(width: u32, height: u32) -> Result<Pixmap, RenderError> {
    Pixmap::new(width, height).ok_or(RenderError::AllocationFailed { width, height })
}

fn encode_pixmap_png(pixmap: &Pixmap) -> Result<Vec<u8>, RenderError> {
    pixmap
        .encode_png()
        .map_err(|err| RenderError::EncodeError(err.to_string()))
}

fn draw_pixmap_scaled(
    dst: &mut Pixmap,
    src: &Pixmap,
    x: f32,
    y: f32,
    target_w: f32,
    target_h: f32,
    clip_radius: Option<f32>,
) {
    let sx = target_w / (src.width() as f32);
    let sy = target_h / (src.height() as f32);
    let transform = Transform::from_scale(sx, sy).post_translate(x, y);
    let paint = PixmapPaint {
        opacity: 1.0,
        blend_mode: tiny_skia::BlendMode::SourceOver,
        quality: FilterQuality::Bilinear,
    };

    if let Some(radius) = clip_radius {
        let mask = rounded_rect_path(x, y, target_w, target_h, radius)
            .and_then(|path| create_path_mask(dst.width(), dst.height(), &path));
        dst.draw_pixmap(0, 0, src.as_ref(), &paint, transform, mask.as_ref());
    } else {
        dst.draw_pixmap(0, 0, src.as_ref(), &paint, transform, None);
    }
}

fn fill_circle(pixmap: &mut Pixmap, cx: f32, cy: f32, r: f32, color: Color) {
    if let Some(path) = PathBuilder::from_circle(cx, cy, r) {
        fill_path_solid(pixmap, &path, color, None);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_rounded_box(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    fill: Color,
    stroke: Option<(Color, f32)>,
) {
    if let Some(path) = rounded_rect_path(x, y, w, h, radius) {
        fill_path_solid(pixmap, &path, fill, None);
        if let Some((stroke_color, stroke_w)) = stroke {
            stroke_path_solid(pixmap, &path, stroke_w, stroke_color, None);
        }
    }
}

fn skin_showcase_config(skin_id: SkinId) -> AppConfig {
    match skin_id {
        SkinId::ClassicDark => AppConfig {
            skin_id,
            time_format: TimeFormat::Hour12,
            show_seconds: false,
            show_date: false,
            scale: 100,
            brightness: 100,
            transition_mode: TransitionMode::Flip,
            monitor_mode: MonitorMode::AllDisplays,
            oled_pixel_shift: false,
        },
        SkinId::LightEdition => AppConfig {
            skin_id,
            time_format: TimeFormat::Hour12,
            show_seconds: false,
            show_date: false,
            scale: 100,
            brightness: 100,
            transition_mode: TransitionMode::Flip,
            monitor_mode: MonitorMode::AllDisplays,
            oled_pixel_shift: false,
        },
        SkinId::MidnightOled => AppConfig {
            skin_id,
            time_format: TimeFormat::Hour24,
            show_seconds: false,
            show_date: true,
            scale: 100,
            brightness: 100,
            transition_mode: TransitionMode::Fade,
            monitor_mode: MonitorMode::AllDisplays,
            oled_pixel_shift: false,
        },
        SkinId::WarmPaper => AppConfig {
            skin_id,
            time_format: TimeFormat::Hour12,
            show_seconds: false,
            show_date: true,
            scale: 100,
            brightness: 100,
            transition_mode: TransitionMode::Flip,
            monitor_mode: MonitorMode::AllDisplays,
            oled_pixel_shift: false,
        },
        SkinId::RetroAmber => AppConfig {
            skin_id,
            time_format: TimeFormat::Hour24,
            show_seconds: true,
            show_date: false,
            scale: 100,
            brightness: 100,
            transition_mode: TransitionMode::Fade,
            monitor_mode: MonitorMode::AllDisplays,
            oled_pixel_shift: false,
        },
        SkinId::SwissAnalog => AppConfig {
            skin_id,
            time_format: TimeFormat::Hour12,
            show_seconds: true,
            show_date: true,
            scale: 100,
            brightness: 100,
            transition_mode: TransitionMode::Fade,
            monitor_mode: MonitorMode::AllDisplays,
            oled_pixel_shift: false,
        },
    }
}

fn render_skin_pixmap(skin_id: SkinId, width: u32, height: u32) -> Result<Pixmap, RenderError> {
    let config = skin_showcase_config(skin_id);
    let snapshot = ClockSnapshot::from_datetime(showcase_datetime(), &config);
    let frame = RenderFrame::static_frame(snapshot, config);
    let mut surface = RenderSurface::new(width, height)?;
    ClockRenderer::render(&mut surface, &frame)?;
    Ok(surface.pixmap().clone())
}

fn render_skin_showcase_png(skin_id: SkinId) -> Result<Vec<u8>, RenderError> {
    let pixmap = render_skin_pixmap(skin_id, 1280, 720)?;
    encode_pixmap_png(&pixmap)
}

/// Renders `docs/media/brand-banner.png` (`1280 × 420`).
pub fn render_brand_banner_png() -> Result<Vec<u8>, RenderError> {
    let mut pixmap = new_pixmap(1280, 420)?;
    pixmap.fill(hex_color(0x09090B, 255));

    // Outer architectural card frame
    draw_rounded_box(
        &mut pixmap,
        24.0,
        24.0,
        1232.0,
        372.0,
        24.0,
        hex_color(0x101014, 255),
        Some((hex_color(0x242429, 255), 1.5)),
    );

    // Subtle warm amber ambient glow behind the official split-flap icon
    fill_circle(&mut pixmap, 212.0, 210.0, 152.0, hex_color(0xF59E0B, 14));
    fill_circle(&mut pixmap, 212.0, 210.0, 114.0, hex_color(0xF59E0B, 18));

    let icon = render_app_icon(224);
    draw_pixmap_scaled(&mut pixmap, &icon, 100.0, 98.0, 224.0, 224.0, None);

    // Brand wordmark + horological amber indicator dot
    draw_text_top_left(
        &mut pixmap,
        "PlokPlok",
        372.0,
        104.0,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 76.0,
            tracking_ratio: -0.02,
            max_width: Some(520.0),
            color: hex_color(0xF4F4F5, 255),
        },
        None,
    );
    fill_circle(&mut pixmap, 804.0, 174.0, 8.0, hex_color(0xF59E0B, 255));

    // Subtitle
    draw_text_top_left(
        &mut pixmap,
        "Minimalist Pure-Rust Desktop Clock Screensaver",
        374.0,
        204.0,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 22.0,
            tracking_ratio: 0.01,
            max_width: Some(820.0),
            color: hex_color(0xA1A1AA, 255),
        },
        None,
    );

    // Concise feature pills
    let pills = [
        ("Pure Rust", 136.0),
        ("CPU-First", 136.0),
        ("6 Clock Skins", 168.0),
        ("Windows  /  macOS  /  Linux", 290.0),
    ];
    let mut px = 374.0;
    for (label, width) in pills {
        draw_rounded_box(
            &mut pixmap,
            px,
            262.0,
            width,
            40.0,
            20.0,
            hex_color(0x18181D, 255),
            Some((hex_color(0x2D2D34, 255), 1.2)),
        );
        draw_text_centered(
            &mut pixmap,
            label,
            px + width * 0.5,
            282.0,
            TextStyle {
                role: FontRole::UiSans,
                cap_height: 13.5,
                tracking_ratio: 0.02,
                max_width: Some(width - 20.0),
                color: hex_color(0xE4E4E7, 255),
            },
            None,
        );
        px += width + 12.0;
    }

    // Miniature 6-skin palette signature dots at bottom-right
    let palette_dots = [
        0xD4D4D8, // Classic Dark
        0xFFFFFF, // Light Edition
        0x52525B, // Midnight OLED
        0xEFE8DA, // Warm Paper
        0xFFB000, // Retro Amber
        0xE11D48, // Swiss Analog
    ];
    let mut dx = 1044.0;
    for hex in palette_dots {
        fill_circle(&mut pixmap, dx, 342.0, 7.5, hex_color(hex, 255));
        dx += 26.0;
    }

    draw_text_top_left(
        &mut pixmap,
        "MIT OR Apache-2.0   |   Zero WebView   |   Near-Zero Idle CPU",
        374.0,
        334.0,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 13.0,
            tracking_ratio: 0.02,
            max_width: Some(640.0),
            color: hex_color(0x71717A, 255),
        },
        None,
    );

    encode_pixmap_png(&pixmap)
}

#[derive(Clone, Copy)]
struct GuiPalette {
    canvas: Color,
    card: Color,
    elevated: Color,
    border_subtle: Color,
    border_strong: Color,
    text_primary: Color,
    text_secondary: Color,
    text_muted: Color,
    accent: Color,
    action_bg: Color,
    action_fg: Color,
    status_success: Color,
    status_warning: Color,
    toggle_track_off: Color,
    toggle_knob: Color,
}

impl GuiPalette {
    fn dark() -> Self {
        Self {
            canvas: hex_color(0x09090B, 255),
            card: hex_color(0x121215, 255),
            elevated: hex_color(0x1A1A1F, 255),
            border_subtle: hex_color(0x242429, 255),
            border_strong: hex_color(0x36363D, 255),
            text_primary: hex_color(0xF4F4F5, 255),
            text_secondary: hex_color(0xA1A1AA, 255),
            text_muted: hex_color(0x71717A, 255),
            accent: hex_color(0xF59E0B, 255),
            action_bg: hex_color(0xF4F4F5, 255),
            action_fg: hex_color(0x09090B, 255),
            status_success: hex_color(0x22C55E, 255),
            status_warning: hex_color(0xF59E0B, 255),
            toggle_track_off: hex_color(0x27272E, 255),
            toggle_knob: hex_color(0xFAFAFA, 255),
        }
    }

    fn light() -> Self {
        Self {
            canvas: hex_color(0xFAFAFA, 255),
            card: hex_color(0xFFFFFF, 255),
            elevated: hex_color(0xF4F4F5, 255),
            border_subtle: hex_color(0xE4E4E7, 255),
            border_strong: hex_color(0xD4D4D8, 255),
            text_primary: hex_color(0x18181B, 255),
            text_secondary: hex_color(0x52525B, 255),
            text_muted: hex_color(0x71717A, 255),
            accent: hex_color(0xD97706, 255),
            action_bg: hex_color(0x18181B, 255),
            action_fg: hex_color(0xFAFAFA, 255),
            status_success: hex_color(0x16A34A, 255),
            status_warning: hex_color(0xD97706, 255),
            toggle_track_off: hex_color(0xD4D4D8, 255),
            toggle_knob: hex_color(0xFFFFFF, 255),
        }
    }
}

fn skin_short_label(skin_id: SkinId) -> &'static str {
    match skin_id {
        SkinId::ClassicDark => "Classic Dark",
        SkinId::LightEdition => "Light Edition",
        SkinId::MidnightOled => "Midnight OLED",
        SkinId::WarmPaper => "Warm Paper",
        SkinId::RetroAmber => "Retro Amber",
        SkinId::SwissAnalog => "Swiss Analog",
    }
}

fn skin_display_title(skin_id: SkinId) -> &'static str {
    match skin_id {
        SkinId::ClassicDark => "Classic Dark",
        SkinId::LightEdition => "Light Edition",
        SkinId::MidnightOled => "Midnight OLED Minimal",
        SkinId::WarmPaper => "Warm Paper",
        SkinId::RetroAmber => "Retro Amber Digital",
        SkinId::SwissAnalog => "Swiss Analog",
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_gui_segmented(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    options: &[&str],
    active_idx: usize,
    pal: GuiPalette,
) {
    draw_rounded_box(
        pixmap,
        x,
        y,
        w,
        h,
        14.0,
        pal.elevated,
        Some((pal.border_subtle, 1.5)),
    );
    let pad = 6.0;
    let inner_w = (w - pad * 2.0) / (options.len() as f32);
    for (idx, label) in options.iter().enumerate() {
        let ox = x + pad + (idx as f32) * inner_w;
        let selected = idx == active_idx;
        if selected {
            draw_rounded_box(
                pixmap,
                ox,
                y + pad,
                inner_w,
                h - pad * 2.0,
                10.0,
                pal.card,
                Some((pal.border_strong, 1.5)),
            );
        }
        draw_text_centered(
            pixmap,
            label,
            ox + inner_w * 0.5,
            y + h * 0.5,
            TextStyle {
                role: FontRole::UiSans,
                cap_height: 16.0,
                tracking_ratio: 0.0,
                max_width: Some(inner_w - 14.0),
                color: if selected {
                    pal.text_primary
                } else {
                    pal.text_secondary
                },
            },
            None,
        );
    }
}

fn draw_gui_toggle_row(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    label: &str,
    checked: bool,
    pal: GuiPalette,
) {
    draw_text_top_left(
        pixmap,
        label,
        x,
        y + 8.0,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 17.0,
            tracking_ratio: 0.0,
            max_width: Some(w - 90.0),
            color: pal.text_primary,
        },
        None,
    );

    let tw = 66.0;
    let th = 34.0;
    let tx = x + w - tw;
    let ty = y;
    let track_color = if checked {
        pal.accent
    } else {
        pal.toggle_track_off
    };
    draw_rounded_box(pixmap, tx, ty, tw, th, th * 0.5, track_color, None);
    let knob_cx = if checked { tx + tw - 17.0 } else { tx + 17.0 };
    fill_circle(pixmap, knob_cx, ty + th * 0.5, 12.5, pal.toggle_knob);
}

#[allow(clippy::too_many_arguments)]
fn draw_gui_slider_row(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    label: &str,
    value_text: &str,
    fraction: f32,
    pal: GuiPalette,
) {
    draw_text_top_left(
        pixmap,
        label,
        x,
        y,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 16.5,
            tracking_ratio: 0.0,
            max_width: Some(w - 96.0),
            color: pal.text_primary,
        },
        None,
    );
    draw_text_centered(
        pixmap,
        value_text,
        x + w - 34.0,
        y + 8.5,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 16.5,
            tracking_ratio: 0.01,
            max_width: Some(72.0),
            color: pal.text_secondary,
        },
        None,
    );

    let track_y = y + 32.0;
    let track_h = 8.0;
    draw_rounded_box(
        pixmap,
        x,
        track_y,
        w,
        track_h,
        4.0,
        pal.toggle_track_off,
        None,
    );
    let fill_w = (w * fraction.clamp(0.0, 1.0)).max(12.0);
    draw_rounded_box(pixmap, x, track_y, fill_w, track_h, 4.0, pal.accent, None);
    let thumb_cx = (x + fill_w).clamp(x + 13.0, x + w - 13.0);
    fill_circle(pixmap, thumb_cx, track_y + track_h * 0.5, 13.0, pal.accent);
    fill_circle(
        pixmap,
        thumb_cx,
        track_y + track_h * 0.5,
        9.0,
        pal.toggle_knob,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_gui_button(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    bg: Color,
    fg: Color,
    border: Option<Color>,
) {
    draw_rounded_box(pixmap, x, y, w, h, 14.0, bg, border.map(|c| (c, 1.5)));
    draw_text_centered(
        pixmap,
        label,
        x + w * 0.5,
        y + h * 0.5,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 16.5,
            tracking_ratio: 0.0,
            max_width: Some(w - 24.0),
            color: fg,
        },
        None,
    );
}

struct GuiMockupSpec {
    dark_mode: bool,
    config: AppConfig,
    is_active: bool,
    is_dirty: bool,
}

/// Renders a pixel-accurate 2× Retina (`1400 × 940`) mockup of the compact `700 × 470` v1 GUI.
fn render_gui_mockup_png(spec: &GuiMockupSpec) -> Result<Vec<u8>, RenderError> {
    let mut pixmap = new_pixmap(1400, 940)?;
    let pal = if spec.dark_mode {
        GuiPalette::dark()
    } else {
        GuiPalette::light()
    };
    pixmap.fill(pal.canvas);

    // 1. Compact Header (88px = 44px * 2)
    fill_rect_solid(&mut pixmap, 0.0, 0.0, 1400.0, 88.0, pal.card, None);
    fill_rect_solid(&mut pixmap, 0.0, 88.0, 1400.0, 2.0, pal.border_subtle, None);

    let header_icon = render_app_icon(44);
    draw_pixmap_scaled(&mut pixmap, &header_icon, 32.0, 22.0, 44.0, 44.0, None);
    draw_text_top_left(
        &mut pixmap,
        "PlokPlok",
        92.0,
        33.0,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 21.0,
            tracking_ratio: 0.0,
            max_width: Some(200.0),
            color: pal.text_primary,
        },
        None,
    );

    // Status pill + Theme toggle on header right
    let pill_w = if spec.is_active { 126.0 } else { 138.0 };
    let toggle_w = 110.0;
    let toggle_x = 1400.0 - 32.0 - toggle_w;
    let pill_x = toggle_x - 16.0 - pill_w;

    draw_rounded_box(
        &mut pixmap,
        pill_x,
        22.0,
        pill_w,
        44.0,
        22.0,
        pal.elevated,
        Some((pal.border_subtle, 1.5)),
    );
    let dot_col = if spec.is_active {
        pal.status_success
    } else {
        pal.text_muted
    };
    fill_circle(&mut pixmap, pill_x + 24.0, 44.0, 6.0, dot_col);
    draw_text_top_left(
        &mut pixmap,
        if spec.is_active { "Active" } else { "Not Set" },
        pill_x + 42.0,
        36.0,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 15.5,
            tracking_ratio: 0.01,
            max_width: Some(pill_w - 50.0),
            color: pal.text_primary,
        },
        None,
    );

    draw_rounded_box(
        &mut pixmap,
        toggle_x,
        22.0,
        toggle_w,
        44.0,
        14.0,
        pal.elevated,
        Some((pal.border_subtle, 1.5)),
    );
    draw_text_centered(
        &mut pixmap,
        if spec.dark_mode { "Light" } else { "Dark" },
        toggle_x + toggle_w * 0.5,
        44.0,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 15.5,
            tracking_ratio: 0.0,
            max_width: Some(toggle_w - 16.0),
            color: pal.text_primary,
        },
        None,
    );

    // 2. Main 2-Column Workspace (y = 110..816, x = 32..1368)
    let ws_x = 32.0;
    let ws_y = 110.0;
    let ws_h = 706.0;
    let gap = 32.0;
    let left_w = 758.0;
    let right_x = ws_x + left_w + gap;
    let right_w = 1368.0 - right_x;

    // 2A. Left Stage — Preview Card
    let preview_card_h = 442.0;
    draw_rounded_box(
        &mut pixmap,
        ws_x,
        ws_y,
        left_w,
        preview_card_h,
        22.0,
        pal.card,
        Some((pal.border_subtle, 1.5)),
    );

    // Real embedded live ClockRenderer preview inside the card
    let stage_x = ws_x + 16.0;
    let stage_y = ws_y + 16.0;
    let stage_w = left_w - 32.0;
    let stage_h = 340.0;
    let snapshot = ClockSnapshot::from_datetime(showcase_datetime(), &spec.config);
    let frame = RenderFrame::static_frame(snapshot, spec.config.clone());
    let mut preview_surface = RenderSurface::new(726, 340)?;
    ClockRenderer::render(&mut preview_surface, &frame)?;
    draw_pixmap_scaled(
        &mut pixmap,
        preview_surface.pixmap(),
        stage_x,
        stage_y,
        stage_w,
        stage_h,
        Some(16.0),
    );
    if let Some(border_path) = rounded_rect_path(stage_x, stage_y, stage_w, stage_h, 16.0) {
        stroke_path_solid(&mut pixmap, &border_path, 1.5, pal.border_subtle, None);
    }

    // Preview card bottom bar (skin name left, Fullscreen Preview button right)
    let pfoot_y = stage_y + stage_h + 14.0;
    draw_text_top_left(
        &mut pixmap,
        skin_display_title(spec.config.skin_id),
        stage_x + 4.0,
        pfoot_y + 20.0,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 17.0,
            tracking_ratio: 0.0,
            max_width: Some(380.0),
            color: pal.text_secondary,
        },
        None,
    );
    draw_gui_button(
        &mut pixmap,
        stage_x + stage_w - 236.0,
        pfoot_y + 2.0,
        236.0,
        56.0,
        "Fullscreen Preview",
        pal.elevated,
        pal.text_primary,
        Some(pal.border_strong),
    );

    // 2B. Left Stage — 3x2 Skin Swatch Picker
    let picker_y = ws_y + preview_card_h + 22.0;
    draw_text_top_left(
        &mut pixmap,
        "Clock Style",
        ws_x + 2.0,
        picker_y,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 15.5,
            tracking_ratio: 0.01,
            max_width: Some(260.0),
            color: pal.text_secondary,
        },
        None,
    );

    let grid_y = picker_y + 28.0;
    let card_gap = 12.0;
    let card_w = (left_w - card_gap * 2.0) / 3.0;
    let card_h = 100.0;

    for (idx, &skin_id) in ALL_SKIN_IDS.iter().enumerate() {
        let col = (idx % 3) as f32;
        let row = (idx / 3) as f32;
        let cx = ws_x + col * (card_w + card_gap);
        let cy = grid_y + row * (card_h + card_gap);
        let selected = spec.config.skin_id == skin_id;

        draw_rounded_box(
            &mut pixmap,
            cx,
            cy,
            card_w,
            card_h,
            16.0,
            if selected { pal.elevated } else { pal.card },
            Some((
                if selected {
                    pal.accent
                } else {
                    pal.border_subtle
                },
                if selected { 3.5 } else { 1.5 },
            )),
        );

        let swatch_w = (card_w - 20.0).round() as u32;
        let swatch_h = 58_u32;
        let swatch = render_skin_swatch(skin_id, swatch_w, swatch_h)?;
        draw_pixmap_scaled(
            &mut pixmap,
            swatch.pixmap(),
            cx + 10.0,
            cy + 9.0,
            swatch_w as f32,
            swatch_h as f32,
            Some(9.0),
        );
        draw_text_centered(
            &mut pixmap,
            skin_short_label(skin_id),
            cx + card_w * 0.5,
            cy + 83.0,
            TextStyle {
                role: FontRole::UiSans,
                cap_height: 14.0,
                tracking_ratio: 0.0,
                max_width: Some(card_w - 16.0),
                color: if selected {
                    pal.text_primary
                } else {
                    pal.text_secondary
                },
            },
            None,
        );
    }

    // 2C. Right Controls Rail
    draw_rounded_box(
        &mut pixmap,
        right_x,
        ws_y,
        right_w,
        ws_h,
        22.0,
        pal.card,
        Some((pal.border_subtle, 1.5)),
    );

    let rx = right_x + 24.0;
    let rw = right_w - 48.0;
    let mut ry = ws_y + 22.0;

    // Section 1: Time & Display
    draw_text_top_left(
        &mut pixmap,
        "TIME & DISPLAY",
        rx,
        ry,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 13.5,
            tracking_ratio: 0.08,
            max_width: Some(rw),
            color: pal.text_muted,
        },
        None,
    );
    ry += 26.0;
    draw_gui_segmented(
        &mut pixmap,
        rx,
        ry,
        rw,
        52.0,
        &["12-Hour", "24-Hour"],
        usize::from(spec.config.time_format == TimeFormat::Hour24),
        pal,
    );
    ry += 68.0;
    draw_gui_toggle_row(
        &mut pixmap,
        rx,
        ry,
        rw,
        "Show Seconds",
        spec.config.show_seconds,
        pal,
    );
    ry += 48.0;
    draw_gui_toggle_row(
        &mut pixmap,
        rx,
        ry,
        rw,
        "Show Date",
        spec.config.show_date,
        pal,
    );
    ry += 50.0;
    fill_rect_solid(&mut pixmap, rx, ry, rw, 1.5, pal.border_subtle, None);
    ry += 18.0;

    // Section 2: Appearance
    draw_text_top_left(
        &mut pixmap,
        "APPEARANCE",
        rx,
        ry,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 13.5,
            tracking_ratio: 0.08,
            max_width: Some(rw),
            color: pal.text_muted,
        },
        None,
    );
    ry += 26.0;
    let scale_frac = (f32::from(spec.config.scale) - 50.0) / 75.0;
    draw_gui_slider_row(
        &mut pixmap,
        rx,
        ry,
        rw,
        "Clock Size",
        &format!("{}%", spec.config.scale),
        scale_frac,
        pal,
    );
    ry += 64.0;
    let bright_frac = (f32::from(spec.config.brightness) - 20.0) / 80.0;
    draw_gui_slider_row(
        &mut pixmap,
        rx,
        ry,
        rw,
        "Brightness",
        &format!("{}%", spec.config.brightness),
        bright_frac,
        pal,
    );
    ry += 62.0;
    let trans_idx = match spec.config.transition_mode {
        TransitionMode::Flip => 0,
        TransitionMode::Fade => 1,
        TransitionMode::Instant => 2,
    };
    draw_gui_segmented(
        &mut pixmap,
        rx,
        ry,
        rw,
        52.0,
        &["Flip", "Fade", "Instant"],
        trans_idx,
        pal,
    );
    ry += 68.0;
    fill_rect_solid(&mut pixmap, rx, ry, rw, 1.5, pal.border_subtle, None);
    ry += 18.0;

    // Section 3: Displays & Screen Care
    draw_text_top_left(
        &mut pixmap,
        "DISPLAYS & SCREEN CARE",
        rx,
        ry,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 13.5,
            tracking_ratio: 0.08,
            max_width: Some(rw),
            color: pal.text_muted,
        },
        None,
    );
    ry += 26.0;
    draw_gui_segmented(
        &mut pixmap,
        rx,
        ry,
        rw,
        52.0,
        &["All Displays", "Primary Only"],
        usize::from(spec.config.monitor_mode == MonitorMode::PrimaryOnly),
        pal,
    );
    ry += 68.0;
    draw_gui_toggle_row(
        &mut pixmap,
        rx,
        ry,
        rw,
        "OLED Pixel Shift",
        spec.config.oled_pixel_shift,
        pal,
    );

    // 3. Anchored Footer Bar (104px = 52px * 2)
    let footer_y = 836.0;
    fill_rect_solid(
        &mut pixmap,
        0.0,
        footer_y - 2.0,
        1400.0,
        2.0,
        pal.border_subtle,
        None,
    );
    fill_rect_solid(&mut pixmap, 0.0, footer_y, 1400.0, 104.0, pal.card, None);

    let btn_y = footer_y + 18.0;
    let btn_h = 68.0;

    // Reset button (muted when clean, crisp when dirty)
    draw_gui_button(
        &mut pixmap,
        32.0,
        btn_y,
        118.0,
        btn_h,
        "Reset",
        if spec.is_dirty {
            pal.elevated
        } else {
            pal.card
        },
        if spec.is_dirty {
            pal.text_primary
        } else {
            pal.text_muted
        },
        Some(if spec.is_dirty {
            pal.border_strong
        } else {
            pal.border_subtle
        }),
    );

    if spec.is_dirty {
        fill_circle(
            &mut pixmap,
            174.0,
            btn_y + btn_h * 0.5,
            7.0,
            pal.status_warning,
        );
        draw_text_top_left(
            &mut pixmap,
            "Unsaved changes",
            194.0,
            btn_y + 26.0,
            TextStyle {
                role: FontRole::UiSans,
                cap_height: 16.0,
                tracking_ratio: 0.0,
                max_width: Some(260.0),
                color: pal.text_secondary,
            },
            None,
        );
    }

    // Right footer actions: Open OS Settings + Save & Apply
    let save_w = 196.0;
    let save_x = 1400.0 - 32.0 - save_w;
    let os_w = 226.0;
    let os_x = save_x - 16.0 - os_w;

    draw_gui_button(
        &mut pixmap,
        os_x,
        btn_y,
        os_w,
        btn_h,
        "Open OS Settings",
        pal.elevated,
        pal.text_primary,
        Some(pal.border_strong),
    );
    draw_gui_button(
        &mut pixmap,
        save_x,
        btn_y,
        save_w,
        btn_h,
        "Save & Apply",
        if spec.is_dirty {
            pal.action_bg
        } else {
            pal.elevated
        },
        if spec.is_dirty {
            pal.action_fg
        } else {
            pal.text_muted
        },
        if spec.is_dirty {
            None
        } else {
            Some(pal.border_subtle)
        },
    );

    encode_pixmap_png(&pixmap)
}

/// Renders `docs/media/gui-main.png` (`1400 × 940`, default Dark theme).
pub fn render_gui_main_png() -> Result<Vec<u8>, RenderError> {
    render_gui_mockup_png(&GuiMockupSpec {
        dark_mode: true,
        config: AppConfig {
            skin_id: SkinId::ClassicDark,
            time_format: TimeFormat::Hour12,
            show_seconds: false,
            show_date: false,
            scale: 100,
            brightness: 100,
            transition_mode: TransitionMode::Flip,
            monitor_mode: MonitorMode::AllDisplays,
            oled_pixel_shift: false,
        },
        is_active: true,
        is_dirty: false,
    })
}

/// Renders `docs/media/gui-skin-selector.png` (`1400 × 940`, Light theme + skin switch state).
pub fn render_gui_skin_selector_png() -> Result<Vec<u8>, RenderError> {
    render_gui_mockup_png(&GuiMockupSpec {
        dark_mode: false,
        config: AppConfig {
            skin_id: SkinId::WarmPaper,
            time_format: TimeFormat::Hour12,
            show_seconds: false,
            show_date: true,
            scale: 105,
            brightness: 95,
            transition_mode: TransitionMode::Flip,
            monitor_mode: MonitorMode::AllDisplays,
            oled_pixel_shift: true,
        },
        is_active: true,
        is_dirty: true,
    })
}

/// Renders `docs/media/fullscreen-preview.png` (`1440 × 860`): widescreen mid-flip + portrait display.
pub fn render_fullscreen_preview_png() -> Result<Vec<u8>, RenderError> {
    let mut pixmap = new_pixmap(1440, 860)?;
    pixmap.fill(hex_color(0x09090B, 255));

    // Subtle studio stage horizon gradient bands
    fill_rect_solid(
        &mut pixmap,
        0.0,
        680.0,
        1440.0,
        180.0,
        hex_color(0x0D0D11, 255),
        None,
    );
    fill_rect_solid(
        &mut pixmap,
        0.0,
        680.0,
        1440.0,
        1.5,
        hex_color(0x202026, 255),
        None,
    );

    // Header title
    draw_text_top_left(
        &mut pixmap,
        "Fullscreen Preview & Multi-Orientation Adaptation",
        56.0,
        42.0,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 24.0,
            tracking_ratio: -0.01,
            max_width: Some(920.0),
            color: hex_color(0xF4F4F5, 255),
        },
        None,
    );
    draw_text_top_left(
        &mut pixmap,
        "Real 2.5D split-flap motion on widescreen displays and automatic stacked cards on portrait monitors",
        56.0,
        80.0,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 15.0,
            tracking_ratio: 0.0,
            max_width: Some(1280.0),
            color: hex_color(0xA1A1AA, 255),
        },
        None,
    );

    // 1. Primary Widescreen Monitor (16:9 bezel + stand)
    let land_bezel_x = 56.0;
    let land_bezel_y = 138.0;
    let land_screen_w = 912.0;
    let land_screen_h = 513.0;
    let bezel = 16.0;

    // Monitor stand
    fill_rect_solid(
        &mut pixmap,
        land_bezel_x + (land_screen_w + bezel * 2.0) * 0.5 - 38.0,
        land_bezel_y + land_screen_h + bezel * 2.0,
        76.0,
        54.0,
        hex_color(0x222228, 255),
        None,
    );
    draw_rounded_box(
        &mut pixmap,
        land_bezel_x + (land_screen_w + bezel * 2.0) * 0.5 - 120.0,
        land_bezel_y + land_screen_h + bezel * 2.0 + 48.0,
        240.0,
        14.0,
        7.0,
        hex_color(0x2C2C34, 255),
        Some((hex_color(0x3F3F46, 255), 1.0)),
    );

    draw_rounded_box(
        &mut pixmap,
        land_bezel_x,
        land_bezel_y,
        land_screen_w + bezel * 2.0,
        land_screen_h + bezel * 2.0,
        20.0,
        hex_color(0x16161B, 255),
        Some((hex_color(0x36363D, 255), 2.0)),
    );

    // Render authentic mid-flip Classic Dark frame (10:08 -> 10:09 at 105ms)
    let flip_cfg = AppConfig {
        skin_id: SkinId::ClassicDark,
        time_format: TimeFormat::Hour12,
        show_seconds: false,
        show_date: false,
        scale: 100,
        brightness: 100,
        transition_mode: TransitionMode::Flip,
        monitor_mode: MonitorMode::AllDisplays,
        oled_pixel_shift: false,
    };
    let prev_snap = ClockSnapshot::from_datetime(showcase_prev_datetime(), &flip_cfg);
    let curr_snap = ClockSnapshot::from_datetime(showcase_datetime(), &flip_cfg);
    let flip_frame = RenderFrame::animated(prev_snap, curr_snap, flip_cfg.clone(), 82);
    let mut land_surface = RenderSurface::new(912, 513)?;
    ClockRenderer::render(&mut land_surface, &flip_frame)?;
    draw_pixmap_scaled(
        &mut pixmap,
        land_surface.pixmap(),
        land_bezel_x + bezel,
        land_bezel_y + bezel,
        land_screen_w,
        land_screen_h,
        Some(8.0),
    );

    // 2. Rotated Portrait Monitor (9:16 bezel + stand)
    let port_bezel_x = 1044.0;
    let port_bezel_y = 138.0;
    let port_screen_w = 308.0;
    let port_screen_h = 548.0;

    fill_rect_solid(
        &mut pixmap,
        port_bezel_x + (port_screen_w + bezel * 2.0) * 0.5 - 28.0,
        port_bezel_y + port_screen_h + bezel * 2.0,
        56.0,
        36.0,
        hex_color(0x222228, 255),
        None,
    );
    draw_rounded_box(
        &mut pixmap,
        port_bezel_x + (port_screen_w + bezel * 2.0) * 0.5 - 88.0,
        port_bezel_y + port_screen_h + bezel * 2.0 + 30.0,
        176.0,
        12.0,
        6.0,
        hex_color(0x2C2C34, 255),
        Some((hex_color(0x3F3F46, 255), 1.0)),
    );

    draw_rounded_box(
        &mut pixmap,
        port_bezel_x,
        port_bezel_y,
        port_screen_w + bezel * 2.0,
        port_screen_h + bezel * 2.0,
        20.0,
        hex_color(0x16161B, 255),
        Some((hex_color(0x36363D, 255), 2.0)),
    );

    let port_snap = ClockSnapshot::from_datetime(showcase_datetime(), &flip_cfg);
    let port_frame = RenderFrame::static_frame(port_snap, flip_cfg);
    let mut port_surface = RenderSurface::new(308, 548)?;
    ClockRenderer::render(&mut port_surface, &port_frame)?;
    draw_pixmap_scaled(
        &mut pixmap,
        port_surface.pixmap(),
        port_bezel_x + bezel,
        port_bezel_y + bezel,
        port_screen_w,
        port_screen_h,
        Some(8.0),
    );

    // Captions
    draw_text_centered(
        &mut pixmap,
        "Landscape Fullscreen — 2.5D Split-Flap Motion (280ms)",
        land_bezel_x + (land_screen_w + bezel * 2.0) * 0.5,
        792.0,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 15.0,
            tracking_ratio: 0.01,
            max_width: Some(880.0),
            color: hex_color(0xD4D4D8, 255),
        },
        None,
    );
    draw_text_centered(
        &mut pixmap,
        "Portrait — Automatic Stacked Cards",
        port_bezel_x + (port_screen_w + bezel * 2.0) * 0.5,
        792.0,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 15.0,
            tracking_ratio: 0.01,
            max_width: Some(340.0),
            color: hex_color(0xD4D4D8, 255),
        },
        None,
    );

    encode_pixmap_png(&pixmap)
}

/// Renders `docs/media/skins-gallery.png` (`1440 × 900`): 3×2 showcase grid of all 6 built-in skins.
pub fn render_skins_gallery_png() -> Result<Vec<u8>, RenderError> {
    let mut pixmap = new_pixmap(1440, 900)?;
    pixmap.fill(hex_color(0x09090B, 255));

    // Top gallery heading + subtle amber accent rule
    draw_text_top_left(
        &mut pixmap,
        "Six Built-In Clock Styles",
        48.0,
        40.0,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 26.0,
            tracking_ratio: -0.01,
            max_width: Some(640.0),
            color: hex_color(0xF4F4F5, 255),
        },
        None,
    );
    draw_text_top_left(
        &mut pixmap,
        "Rendered in pure Rust with CPU-first 2D vector graphics — zero GPU required",
        48.0,
        78.0,
        TextStyle {
            role: FontRole::UiSans,
            cap_height: 15.0,
            tracking_ratio: 0.0,
            max_width: Some(980.0),
            color: hex_color(0xA1A1AA, 255),
        },
        None,
    );
    fill_rect_solid(
        &mut pixmap,
        48.0,
        112.0,
        72.0,
        3.0,
        hex_color(0xF59E0B, 255),
        None,
    );

    let subtitles = [
        "Iconic charcoal split-flap tiles",
        "Clean studio-white split-flap",
        "Pure #000000 minimal typography",
        "Matte editorial warm desk tones",
        "Vector 7-segment amber glow",
        "Minimalist railway dial & red sweep",
    ];

    let margin_x = 48.0;
    let start_y = 142.0;
    let gap_x = 24.0;
    let gap_y = 24.0;
    let card_w = (1440.0 - margin_x * 2.0 - gap_x * 2.0) / 3.0;
    let card_h = 342.0;

    for (idx, &skin_id) in ALL_SKIN_IDS.iter().enumerate() {
        let col = (idx % 3) as f32;
        let row = (idx / 3) as f32;
        let cx = margin_x + col * (card_w + gap_x);
        let cy = start_y + row * (card_h + gap_y);

        draw_rounded_box(
            &mut pixmap,
            cx,
            cy,
            card_w,
            card_h,
            18.0,
            hex_color(0x121215, 255),
            Some((hex_color(0x242429, 255), 1.5)),
        );

        let preview = render_skin_pixmap(skin_id, 640, 360)?;
        let img_x = cx + 14.0;
        let img_y = cy + 14.0;
        let img_w = card_w - 28.0;
        let img_h = 226.0;
        draw_pixmap_scaled(
            &mut pixmap,
            &preview,
            img_x,
            img_y,
            img_w,
            img_h,
            Some(12.0),
        );
        if let Some(border) = rounded_rect_path(img_x, img_y, img_w, img_h, 12.0) {
            stroke_path_solid(&mut pixmap, &border, 1.2, hex_color(0x2A2A31, 255), None);
        }

        draw_text_top_left(
            &mut pixmap,
            skin_display_title(skin_id),
            cx + 18.0,
            cy + 260.0,
            TextStyle {
                role: FontRole::UiSans,
                cap_height: 17.5,
                tracking_ratio: 0.0,
                max_width: Some(card_w - 36.0),
                color: hex_color(0xF4F4F5, 255),
            },
            None,
        );
        draw_text_top_left(
            &mut pixmap,
            subtitles[idx],
            cx + 18.0,
            cy + 292.0,
            TextStyle {
                role: FontRole::UiSans,
                cap_height: 13.5,
                tracking_ratio: 0.0,
                max_width: Some(card_w - 36.0),
                color: hex_color(0xA1A1AA, 255),
            },
            None,
        );
    }

    encode_pixmap_png(&pixmap)
}

/// Renders any single canonical `docs/media/` asset in-memory as deterministic PNG bytes.
pub fn render_showcase_png(rel_path: &str) -> Result<Vec<u8>, RenderError> {
    match rel_path {
        "brand-banner.png" => render_brand_banner_png(),
        "gui-main.png" => render_gui_main_png(),
        "gui-skin-selector.png" => render_gui_skin_selector_png(),
        "fullscreen-preview.png" => render_fullscreen_preview_png(),
        "skins-gallery.png" => render_skins_gallery_png(),
        "skin-classic-dark.png" => render_skin_showcase_png(SkinId::ClassicDark),
        "skin-light-edition.png" => render_skin_showcase_png(SkinId::LightEdition),
        "skin-midnight-oled.png" => render_skin_showcase_png(SkinId::MidnightOled),
        "skin-warm-paper.png" => render_skin_showcase_png(SkinId::WarmPaper),
        "skin-retro-amber.png" => render_skin_showcase_png(SkinId::RetroAmber),
        "skin-swiss-analog.png" => render_skin_showcase_png(SkinId::SwissAnalog),
        other => Err(RenderError::EncodeError(format!(
            "unknown showcase media asset '{other}'"
        ))),
    }
}

/// Deterministically generates all 11 official PNG showcases under `media_dir` (`docs/media`).
pub fn generate_all_media_previews(media_dir: &Path) -> Result<Vec<PathBuf>, RenderError> {
    fs::create_dir_all(media_dir).map_err(|err| RenderError::EncodeError(err.to_string()))?;

    let mut written = Vec::with_capacity(EXPECTED_MEDIA_ASSETS.len());
    for spec in EXPECTED_MEDIA_ASSETS {
        let bytes = render_showcase_png(spec.rel_path)?;
        let out_path = media_dir.join(spec.rel_path);
        fs::write(&out_path, &bytes).map_err(|err| RenderError::EncodeError(err.to_string()))?;
        written.push(out_path);
    }
    Ok(written)
}
