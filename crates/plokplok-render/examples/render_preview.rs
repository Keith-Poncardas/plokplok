//! Deterministic visual preview generator for all 6 curated PlokPlok built-in clock skins.
//!
//! Run via:
//! `cargo run -p plokplok-render --example render_preview`
//!
//! Writes rendered PNG previews and `160x90` GUI thumbnail swatches into `target/previews/`.

use std::fs;
use std::path::{Path, PathBuf};

use plokplok_core::{
    ALL_SKIN_IDS, AppConfig, ClockDateTime, ClockSnapshot, SkinId, TimeFormat, TransitionMode,
    Weekday,
};
use plokplok_render::{ClockRenderer, RenderFrame, RenderSurface, render_skin_swatch};

fn save_preview(dir: &Path, name: &str, width: u32, height: u32, frame: &RenderFrame) {
    let mut surface = RenderSurface::new(width, height).expect("valid preview dimensions");
    ClockRenderer::render(&mut surface, frame).expect("render clock preview");
    let png = surface.encode_png().expect("encode PNG");
    let path = dir.join(name);
    fs::write(&path, &png).expect("write PNG preview");
    println!(
        "  wrote {} ({width}x{height}, {} bytes)",
        path.display(),
        png.len()
    );
}

fn main() {
    let out_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("target")
        .join("previews");
    fs::create_dir_all(&out_dir).expect("create target/previews directory");

    println!(
        "Generating PlokPlok 6-skin visual previews in {}...",
        out_dir.display()
    );

    // Reference time matching fliqlo-reference.jpg: 9:00 AM
    let dt_ref = ClockDateTime::new(2026, 12, 27, Weekday::Sun, 9, 0, 0, 0);
    let dt_next = ClockDateTime::new(2026, 12, 27, Weekday::Sun, 9, 1, 0, 0);
    let dt_showcase = ClockDateTime::new(2026, 12, 27, Weekday::Sun, 10, 10, 35, 0);
    let dt_full = ClockDateTime::new(2026, 12, 27, Weekday::Sun, 10, 42, 35, 0);

    // 1. Classic Dark (Landscape 1920x1080, Portrait 1080x1920, Compact 400x225, Seconds+Date)
    let classic_cfg = AppConfig {
        skin_id: SkinId::ClassicDark,
        time_format: TimeFormat::Hour12,
        ..AppConfig::default()
    };
    let classic_snap = ClockSnapshot::from_datetime(dt_ref, &classic_cfg);
    let classic_frame = RenderFrame::static_frame(classic_snap.clone(), classic_cfg.clone());
    save_preview(
        &out_dir,
        "classic_dark_1920x1080.png",
        1920,
        1080,
        &classic_frame,
    );
    save_preview(
        &out_dir,
        "classic_dark_1080x1920.png",
        1080,
        1920,
        &classic_frame,
    );
    save_preview(
        &out_dir,
        "classic_dark_400x225.png",
        400,
        225,
        &classic_frame,
    );

    let classic_full_cfg = AppConfig {
        skin_id: SkinId::ClassicDark,
        time_format: TimeFormat::Hour24,
        show_seconds: true,
        show_date: true,
        ..AppConfig::default()
    };
    save_preview(
        &out_dir,
        "classic_dark_seconds_date_1920x1080.png",
        1920,
        1080,
        &RenderFrame::static_frame(
            ClockSnapshot::from_datetime(dt_full, &classic_full_cfg),
            classic_full_cfg,
        ),
    );

    // 2. Classic Dark 2.5D Split-Flap Mid-Flip Frames
    let classic_next = ClockSnapshot::from_datetime(dt_next, &classic_cfg);
    let flip_cfg = AppConfig {
        transition_mode: TransitionMode::Flip,
        ..classic_cfg
    };
    save_preview(
        &out_dir,
        "classic_dark_flip_070ms.png",
        1280,
        720,
        &RenderFrame::animated(
            classic_snap.clone(),
            classic_next.clone(),
            flip_cfg.clone(),
            70,
        ),
    );
    save_preview(
        &out_dir,
        "classic_dark_flip_210ms.png",
        1280,
        720,
        &RenderFrame::animated(classic_snap, classic_next, flip_cfg, 210),
    );

    // 3. Light Edition & Warm Paper
    for (skin_id, prefix) in [
        (SkinId::LightEdition, "light_edition"),
        (SkinId::WarmPaper, "warm_paper"),
    ] {
        let cfg = AppConfig {
            skin_id,
            time_format: TimeFormat::Hour12,
            show_date: true,
            ..AppConfig::default()
        };
        let frame = RenderFrame::static_frame(ClockSnapshot::from_datetime(dt_ref, &cfg), cfg);
        save_preview(
            &out_dir,
            &format!("{prefix}_1920x1080.png"),
            1920,
            1080,
            &frame,
        );
        save_preview(
            &out_dir,
            &format!("{prefix}_1080x1920.png"),
            1080,
            1920,
            &frame,
        );
    }

    // 4. Midnight OLED Minimal (Landscape, Portrait, Seconds+Date)
    let oled_cfg = AppConfig {
        skin_id: SkinId::MidnightOled,
        time_format: TimeFormat::Hour12,
        show_seconds: false,
        show_date: true,
        ..AppConfig::default()
    };
    let oled_frame = RenderFrame::static_frame(
        ClockSnapshot::from_datetime(dt_showcase, &oled_cfg),
        oled_cfg,
    );
    save_preview(
        &out_dir,
        "midnight_oled_1920x1080.png",
        1920,
        1080,
        &oled_frame,
    );
    save_preview(
        &out_dir,
        "midnight_oled_1080x1920.png",
        1080,
        1920,
        &oled_frame,
    );

    // 5. Retro Amber Digital (Landscape 12h + date, Portrait, Landscape 24h + seconds)
    let amber_cfg = AppConfig {
        skin_id: SkinId::RetroAmber,
        time_format: TimeFormat::Hour12,
        show_seconds: false,
        show_date: true,
        ..AppConfig::default()
    };
    let amber_frame =
        RenderFrame::static_frame(ClockSnapshot::from_datetime(dt_ref, &amber_cfg), amber_cfg);
    save_preview(
        &out_dir,
        "retro_amber_1920x1080.png",
        1920,
        1080,
        &amber_frame,
    );
    save_preview(
        &out_dir,
        "retro_amber_1080x1920.png",
        1080,
        1920,
        &amber_frame,
    );

    let amber_sec_cfg = AppConfig {
        skin_id: SkinId::RetroAmber,
        time_format: TimeFormat::Hour24,
        show_seconds: true,
        show_date: true,
        ..AppConfig::default()
    };
    save_preview(
        &out_dir,
        "retro_amber_seconds_1920x1080.png",
        1920,
        1080,
        &RenderFrame::static_frame(
            ClockSnapshot::from_datetime(dt_full, &amber_sec_cfg),
            amber_sec_cfg,
        ),
    );

    // 6. Swiss Analog (Landscape & Portrait with red second hand + recessed date window)
    let swiss_cfg = AppConfig {
        skin_id: SkinId::SwissAnalog,
        time_format: TimeFormat::Hour12,
        show_seconds: true,
        show_date: true,
        ..AppConfig::default()
    };
    let swiss_frame = RenderFrame::static_frame(
        ClockSnapshot::from_datetime(dt_showcase, &swiss_cfg),
        swiss_cfg,
    );
    save_preview(
        &out_dir,
        "swiss_analog_1920x1080.png",
        1920,
        1080,
        &swiss_frame,
    );
    save_preview(
        &out_dir,
        "swiss_analog_1080x1920.png",
        1080,
        1920,
        &swiss_frame,
    );

    // 7. Compact 160x90 GUI thumbnail swatches for all 6 skins
    for skin_id in ALL_SKIN_IDS {
        let swatch = render_skin_swatch(skin_id, 160, 90).expect("render swatch");
        let png = swatch.encode_png().expect("encode swatch png");
        let path = out_dir.join(format!("swatch_{}.png", skin_id.slug()));
        fs::write(&path, &png).expect("write swatch png");
        println!(
            "  wrote {} (160x90 swatch, {} bytes)",
            path.display(),
            png.len()
        );
    }

    println!("Done! Open any PNG in target/previews/ to inspect.");
}
