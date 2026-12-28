//! Integration tests verifying all 6 curated built-in clock skins (`P2-S1` + `P2-S2`),
//! unified `SkinRegistry`, transitions, brightness dimming luminance, OLED pure-black invariants,
//! OLED pixel-shift containment, and compact GUI thumbnail swatches.

use plokplok_core::{
    ALL_SKIN_IDS, AppConfig, CROSSFADE_MS, ClockDateTime, ClockSnapshot, FLIP_TOTAL_MS,
    PixelOffset, SkinId, TimeFormat, TransitionMode, Weekday,
};
use plokplok_render::color::perceptual_luma;
use plokplok_render::skins::interpolate_clockwise_angle_deg;
use plokplok_render::{
    ClockRenderer, RenderFrame, RenderSurface, SkinRegistry, compute_split_flap_layout,
    render_skin_swatch, render_skin_swatch_into,
};

const SPLIT_FLAP_SKINS: [SkinId; 3] =
    [SkinId::ClassicDark, SkinId::LightEdition, SkinId::WarmPaper];

const ADDITIONAL_SKINS: [SkinId; 3] = [
    SkinId::MidnightOled,
    SkinId::RetroAmber,
    SkinId::SwissAnalog,
];

fn dt(hour: u8, minute: u8, second: u8) -> ClockDateTime {
    ClockDateTime::new(2026, 12, 27, Weekday::Sun, hour, minute, second, 0)
}

fn mean_frame_luma(surface: &RenderSurface) -> f64 {
    let data = surface.pixmap().data();
    let mut sum = 0.0_f64;
    let mut count = 0_u64;
    for px in data.chunks_exact(4) {
        sum += f64::from(perceptual_luma([px[0], px[1], px[2]]));
        count += 1;
    }
    sum / (count.max(1) as f64)
}

fn count_diff_pixels(a: &RenderSurface, b: &RenderSurface) -> usize {
    assert_eq!((a.width(), a.height()), (b.width(), b.height()));
    a.pixmap()
        .data()
        .chunks_exact(4)
        .zip(b.pixmap().data().chunks_exact(4))
        .filter(|(pa, pb)| pa != pb)
        .count()
}

fn copy_rect_pixels(surface: &RenderSurface, x0: u32, y0: u32, x1: u32, y1: u32) -> Vec<[u8; 4]> {
    let mut out = Vec::new();
    for y in y0..y1 {
        for x in x0..x1 {
            if let Some(px) = surface.pixel_rgba(x, y) {
                out.push(px);
            }
        }
    }
    out
}

#[test]
fn skin_registry_and_renderer_support_all_six_canonical_skins() {
    let all = SkinRegistry::all();
    assert_eq!(all.len(), 6);
    let slugs: Vec<&str> = all.iter().map(|s| s.id().slug()).collect();
    assert_eq!(
        slugs,
        vec![
            "classic_dark",
            "light_edition",
            "midnight_oled",
            "warm_paper",
            "retro_amber",
            "swiss_analog",
        ]
    );

    for skin_id in ALL_SKIN_IDS {
        assert_eq!(ClockRenderer::skin(skin_id).map(|s| s.id()), Some(skin_id));
        assert_eq!(
            SkinRegistry::by_slug(skin_id.slug()).map(|s| s.id()),
            Some(skin_id)
        );

        let cfg = AppConfig {
            skin_id,
            show_seconds: true,
            show_date: true,
            ..AppConfig::default()
        };
        let frame =
            RenderFrame::static_frame(ClockSnapshot::from_datetime(dt(10, 10, 35), &cfg), cfg);
        let mut surface = RenderSurface::new(400, 225).expect("valid surface");
        ClockRenderer::render(&mut surface, &frame).expect("every canonical skin must render");
    }
}

#[test]
fn all_six_skins_render_cleanly_across_landscape_portrait_and_preview() {
    let resolutions = [(1920, 1080), (1080, 1920), (400, 225)];

    for skin_id in ALL_SKIN_IDS {
        let palette = skin_id.palette();
        let expected_canvas = palette.canvas.to_rgba_bytes(255);

        for &(w, h) in &resolutions {
            for (show_seconds, show_date) in [(false, false), (true, true)] {
                let cfg = AppConfig {
                    skin_id,
                    time_format: TimeFormat::Hour12,
                    show_seconds,
                    show_date,
                    scale: 100,
                    brightness: 100,
                    ..AppConfig::default()
                };
                let snap = ClockSnapshot::from_datetime(dt(9, 5, 42), &cfg);
                let frame = RenderFrame::static_frame(snap, cfg);

                let mut surface = RenderSurface::new(w, h).expect("valid surface");
                ClockRenderer::render(&mut surface, &frame).expect("render clock frame");

                // All 4 viewport corners stay pure canvas background (zero clipping).
                for (cx, cy) in [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)] {
                    assert_eq!(
                        surface.pixel_rgba(cx, cy),
                        Some(expected_canvas),
                        "corner ({cx},{cy}) clipped for {skin_id} at {w}x{h}"
                    );
                }

                // Frame contains visible non-canvas rendered clock content.
                let non_canvas = surface
                    .pixmap()
                    .data()
                    .chunks_exact(4)
                    .filter(|px| *px != expected_canvas)
                    .count();
                let min_expected = if skin_id == SkinId::MidnightOled {
                    ((w * h) as usize) / 80
                } else {
                    ((w * h) as usize) / 15
                };
                assert!(
                    non_canvas > min_expected,
                    "expected visible clock pixels for {skin_id} at {w}x{h} (sec={show_seconds}, date={show_date}), got {non_canvas}"
                );
            }
        }
    }
}

#[test]
fn midnight_oled_background_is_strictly_pure_black_across_brightness_levels() {
    for brightness in [100_u8, 60_u8, 20_u8] {
        let cfg = AppConfig {
            skin_id: SkinId::MidnightOled,
            brightness,
            show_seconds: false,
            show_date: true,
            ..AppConfig::default()
        };
        let snap = ClockSnapshot::from_datetime(dt(10, 10, 0), &cfg);
        let frame = RenderFrame::static_frame(snap, cfg);
        let mut surface = RenderSurface::new(640, 360).expect("640x360");
        ClockRenderer::render(&mut surface, &frame).expect("render midnight oled");

        // All outer 5% border perimeter pixels must be strictly pure #000000.
        let margin_x = 30_u32;
        let margin_y = 18_u32;
        for y in 0..360 {
            for x in 0..640 {
                if x < margin_x || x >= 640 - margin_x || y < margin_y || y >= 360 - margin_y {
                    assert_eq!(
                        surface.pixel_rgba(x, y),
                        Some([0, 0, 0, 255]),
                        "non-black OLED border pixel at ({x},{y}) brightness={brightness}"
                    );
                }
            }
        }

        // Over 75% of the entire screen remains strictly pure #000000 (no cards/halos).
        let pure_black = surface
            .pixmap()
            .data()
            .chunks_exact(4)
            .filter(|px| *px == [0, 0, 0, 255])
            .count();
        assert!(pure_black > (640 * 360 * 75) / 100);
    }
}

#[test]
fn retro_amber_renders_distinct_times_with_warm_amber_dominance() {
    let cfg = AppConfig {
        skin_id: SkinId::RetroAmber,
        time_format: TimeFormat::Hour24,
        show_seconds: true,
        show_date: true,
        ..AppConfig::default()
    };

    let mut s_a = RenderSurface::new(640, 360).expect("s_a");
    let mut s_b = RenderSurface::new(640, 360).expect("s_b");
    ClockRenderer::render(
        &mut s_a,
        &RenderFrame::static_frame(
            ClockSnapshot::from_datetime(dt(8, 24, 15), &cfg),
            cfg.clone(),
        ),
    )
    .expect("render 08:24:15");
    ClockRenderer::render(
        &mut s_b,
        &RenderFrame::static_frame(ClockSnapshot::from_datetime(dt(19, 57, 46), &cfg), cfg),
    )
    .expect("render 19:57:46");

    assert!(count_diff_pixels(&s_a, &s_b) > 500);

    // Bright active amber pixels (R > G > B) exist inside the glass bezel.
    let amber_pixels = s_a
        .pixmap()
        .data()
        .chunks_exact(4)
        .filter(|px| px[0] > 220 && px[1] > 140 && px[2] < 30)
        .count();
    assert!(
        amber_pixels > 1_000,
        "expected bright amber 7-segment pixels, got {amber_pixels}"
    );
}

#[test]
fn swiss_analog_moves_hands_across_times_and_toggles_seconds_and_date() {
    let cfg_full = AppConfig {
        skin_id: SkinId::SwissAnalog,
        show_seconds: true,
        show_date: true,
        ..AppConfig::default()
    };
    let cfg_no_date = AppConfig {
        show_date: false,
        ..cfg_full.clone()
    };

    let mut s_t1 = RenderSurface::new(480, 480).expect("t1");
    let mut s_t2 = RenderSurface::new(480, 480).expect("t2");
    let mut s_no_date = RenderSurface::new(480, 480).expect("no_date");

    ClockRenderer::render(
        &mut s_t1,
        &RenderFrame::static_frame(
            ClockSnapshot::from_datetime(dt(0, 0, 0), &cfg_full),
            cfg_full.clone(),
        ),
    )
    .expect("render 00:00:00");
    ClockRenderer::render(
        &mut s_t2,
        &RenderFrame::static_frame(
            ClockSnapshot::from_datetime(dt(3, 30, 45), &cfg_full),
            cfg_full,
        ),
    )
    .expect("render 03:30:45");
    ClockRenderer::render(
        &mut s_no_date,
        &RenderFrame::static_frame(
            ClockSnapshot::from_datetime(dt(0, 0, 0), &cfg_no_date),
            cfg_no_date,
        ),
    )
    .expect("render no date");

    assert!(count_diff_pixels(&s_t1, &s_t2) > 1_500);
    assert!(count_diff_pixels(&s_t1, &s_no_date) > 200);
}

#[test]
fn rendering_is_deterministic_and_pixel_exports_agree() {
    let cfg = AppConfig {
        skin_id: SkinId::ClassicDark,
        show_date: true,
        ..AppConfig::default()
    };
    let frame = RenderFrame::static_frame(ClockSnapshot::from_datetime(dt(9, 0, 0), &cfg), cfg);

    let mut s1 = RenderSurface::new(400, 225).expect("s1");
    let mut s2 = RenderSurface::new(400, 225).expect("s2");
    ClockRenderer::render(&mut s1, &frame).expect("render s1");
    ClockRenderer::render(&mut s2, &frame).expect("render s2");
    assert_eq!(s1.pixmap().data(), s2.pixmap().data());

    let mut xrgb = vec![0_u32; 400 * 225];
    let mut rgba = vec![0_u8; 400 * 225 * 4];
    let mut bgra = vec![0_u8; 400 * 225 * 4];
    s1.copy_xrgb_u32(&mut xrgb).expect("xrgb");
    s1.copy_rgba8(&mut rgba).expect("rgba");
    s1.copy_bgra8(&mut bgra).expect("bgra");

    for i in 0..xrgb.len() {
        let r = rgba[i * 4];
        let g = rgba[i * 4 + 1];
        let b = rgba[i * 4 + 2];
        assert_eq!(
            xrgb[i],
            (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)
        );
        assert_eq!(bgra[i * 4], b);
        assert_eq!(bgra[i * 4 + 1], g);
        assert_eq!(bgra[i * 4 + 2], r);
        assert_eq!(bgra[i * 4 + 3], rgba[i * 4 + 3]);
    }
}

#[test]
fn split_flap_25d_animation_produces_distinct_mid_flip_frames_and_settles_identically() {
    let cfg = AppConfig {
        skin_id: SkinId::ClassicDark,
        time_format: TimeFormat::Hour12,
        show_seconds: false,
        transition_mode: TransitionMode::Flip,
        ..AppConfig::default()
    };
    let prev = ClockSnapshot::from_datetime(dt(9, 0, 0), &cfg);
    let curr = ClockSnapshot::from_datetime(dt(9, 1, 0), &cfg);

    let w = 640;
    let h = 360;
    let layout = compute_split_flap_layout(w, h, &curr, &cfg);
    let hour_tile = layout.tiles[0];
    let hx0 = hour_tile.x.ceil() as u32;
    let hy0 = hour_tile.y.ceil() as u32;
    let hx1 = hour_tile.right().floor() as u32;
    let hy1 = hour_tile.bottom().floor() as u32;

    let mut static_prev = RenderSurface::new(w, h).expect("prev");
    let mut static_curr = RenderSurface::new(w, h).expect("curr");
    ClockRenderer::render(
        &mut static_prev,
        &RenderFrame::static_frame(prev.clone(), cfg.clone()),
    )
    .expect("render prev");
    ClockRenderer::render(
        &mut static_curr,
        &RenderFrame::static_frame(curr.clone(), cfg.clone()),
    )
    .expect("render curr");
    let static_hour_pixels = copy_rect_pixels(&static_curr, hx0, hy0, hx1, hy1);

    // Sample top-folding phase (< 140ms) and bottom-unfolding phase (>= 140ms)
    let mut fold_70 = RenderSurface::new(w, h).expect("70ms");
    let mut fold_120 = RenderSurface::new(w, h).expect("120ms");
    let mut unfold_160 = RenderSurface::new(w, h).expect("160ms");
    let mut unfold_220 = RenderSurface::new(w, h).expect("220ms");
    let mut settled_280 = RenderSurface::new(w, h).expect("280ms");

    for (surface, ms) in [
        (&mut fold_70, 70_u32),
        (&mut fold_120, 120_u32),
        (&mut unfold_160, 160_u32),
        (&mut unfold_220, 220_u32),
        (&mut settled_280, FLIP_TOTAL_MS),
    ] {
        let frame = RenderFrame::animated(prev.clone(), curr.clone(), cfg.clone(), ms);
        ClockRenderer::render(surface, &frame).expect("render animated");
    }

    assert!(count_diff_pixels(&fold_70, &static_prev) > 50);
    assert!(count_diff_pixels(&fold_70, &static_curr) > 50);
    assert!(count_diff_pixels(&fold_70, &fold_120) > 50);
    assert!(count_diff_pixels(&fold_120, &unfold_160) > 50);
    assert!(count_diff_pixels(&unfold_160, &unfold_220) > 50);
    assert!(count_diff_pixels(&unfold_220, &static_curr) > 50);

    // Selective per-tile animation: unchanged hour tile remains bit-for-bit static during minute flip
    assert_eq!(
        copy_rect_pixels(&fold_70, hx0, hy0, hx1, hy1),
        static_hour_pixels
    );
    assert_eq!(
        copy_rect_pixels(&unfold_220, hx0, hy0, hx1, hy1),
        static_hour_pixels
    );

    // Settled frame at 280ms matches static current frame bit-for-bit
    assert_eq!(settled_280.pixmap().data(), static_curr.pixmap().data());
}

#[test]
fn non_flip_skins_degrade_flip_to_crossfade_and_honor_instant() {
    for skin_id in ADDITIONAL_SKINS {
        let cfg_flip = AppConfig {
            skin_id,
            show_seconds: true,
            transition_mode: TransitionMode::Flip,
            ..AppConfig::default()
        };
        let prev = ClockSnapshot::from_datetime(dt(10, 15, 20), &cfg_flip);
        let curr = ClockSnapshot::from_datetime(dt(10, 16, 45), &cfg_flip);

        let mut s_prev = RenderSurface::new(400, 225).expect("prev");
        let mut s_curr = RenderSurface::new(400, 225).expect("curr");
        let mut s_mid = RenderSurface::new(400, 225).expect("mid");
        let mut s_done = RenderSurface::new(400, 225).expect("done");

        ClockRenderer::render(
            &mut s_prev,
            &RenderFrame::static_frame(prev.clone(), cfg_flip.clone()),
        )
        .expect("prev");
        ClockRenderer::render(
            &mut s_curr,
            &RenderFrame::static_frame(curr.clone(), cfg_flip.clone()),
        )
        .expect("curr");
        ClockRenderer::render(
            &mut s_mid,
            &RenderFrame::animated(prev.clone(), curr.clone(), cfg_flip.clone(), 90),
        )
        .expect("mid");
        ClockRenderer::render(
            &mut s_done,
            &RenderFrame::animated(prev.clone(), curr.clone(), cfg_flip.clone(), CROSSFADE_MS),
        )
        .expect("done");

        assert!(
            count_diff_pixels(&s_mid, &s_prev) > 30,
            "{skin_id} mid-fade should differ from previous"
        );
        assert!(
            count_diff_pixels(&s_mid, &s_curr) > 30,
            "{skin_id} mid-fade should differ from current"
        );
        assert_eq!(
            s_done.pixmap().data(),
            s_curr.pixmap().data(),
            "{skin_id} settled fade must match static current bit-for-bit"
        );

        let cfg_instant = AppConfig {
            transition_mode: TransitionMode::Instant,
            ..cfg_flip
        };
        let mut s_instant = RenderSurface::new(400, 225).expect("instant");
        ClockRenderer::render(
            &mut s_instant,
            &RenderFrame::animated(prev, curr, cfg_instant, 0),
        )
        .expect("instant");
        assert_eq!(s_instant.pixmap().data(), s_curr.pixmap().data());
    }
}

#[test]
fn crossfade_and_instant_transitions_work_on_split_flap_skins() {
    let prev_cfg = AppConfig {
        skin_id: SkinId::WarmPaper,
        transition_mode: TransitionMode::Fade,
        ..AppConfig::default()
    };
    let prev = ClockSnapshot::from_datetime(dt(11, 59, 0), &prev_cfg);
    let curr = ClockSnapshot::from_datetime(dt(12, 0, 0), &prev_cfg);

    let mut s_prev = RenderSurface::new(400, 225).expect("prev");
    let mut s_curr = RenderSurface::new(400, 225).expect("curr");
    let mut s_mid = RenderSurface::new(400, 225).expect("mid");
    let mut s_done = RenderSurface::new(400, 225).expect("done");

    ClockRenderer::render(
        &mut s_prev,
        &RenderFrame::static_frame(prev.clone(), prev_cfg.clone()),
    )
    .expect("prev");
    ClockRenderer::render(
        &mut s_curr,
        &RenderFrame::static_frame(curr.clone(), prev_cfg.clone()),
    )
    .expect("curr");
    ClockRenderer::render(
        &mut s_mid,
        &RenderFrame::animated(prev.clone(), curr.clone(), prev_cfg.clone(), 90),
    )
    .expect("mid");
    ClockRenderer::render(
        &mut s_done,
        &RenderFrame::animated(prev.clone(), curr.clone(), prev_cfg.clone(), CROSSFADE_MS),
    )
    .expect("done");

    assert!(count_diff_pixels(&s_mid, &s_prev) > 50);
    assert!(count_diff_pixels(&s_mid, &s_curr) > 50);
    assert_eq!(s_done.pixmap().data(), s_curr.pixmap().data());

    let instant_cfg = AppConfig {
        transition_mode: TransitionMode::Instant,
        ..prev_cfg
    };
    let mut s_instant = RenderSurface::new(400, 225).expect("instant");
    ClockRenderer::render(
        &mut s_instant,
        &RenderFrame::animated(prev, curr, instant_cfg, 0),
    )
    .expect("instant");
    assert_eq!(s_instant.pixmap().data(), s_curr.pixmap().data());
}

#[test]
fn brightness_dimming_scales_luminance_uniformly_across_all_six_skins() {
    for skin_id in ALL_SKIN_IDS {
        let mut lumas = Vec::new();
        for brightness in [100_u8, 60_u8, 20_u8] {
            let cfg = AppConfig {
                skin_id,
                brightness,
                show_seconds: matches!(skin_id, SkinId::SwissAnalog),
                show_date: true,
                ..AppConfig::default()
            };
            let snap = ClockSnapshot::from_datetime(dt(10, 10, 35), &cfg);
            let frame = RenderFrame::static_frame(snap, cfg);
            let mut surface = RenderSurface::new(400, 225).expect("surface");
            ClockRenderer::render(&mut surface, &frame).expect("render");

            if skin_id.metadata().is_oled_pure_black {
                assert_eq!(surface.pixel_rgba(0, 0), Some([0, 0, 0, 255]));
                assert_eq!(surface.pixel_rgba(399, 224), Some([0, 0, 0, 255]));
            }
            lumas.push(mean_frame_luma(&surface));
        }

        assert!(
            lumas[0] > lumas[1] && lumas[1] > lumas[2],
            "expected monotonically decreasing luminance for {skin_id}, got {lumas:?}"
        );
        let ratio_20 = lumas[2] / lumas[0];
        assert!(
            (ratio_20 - 0.20).abs() < 0.05,
            "expected ~0.20 luminance ratio at 20% brightness for {skin_id}, got {ratio_20:.3}"
        );
    }
}

#[test]
fn oled_pixel_shift_translates_all_six_skins_without_clipping() {
    for skin_id in ALL_SKIN_IDS {
        let cfg_off = AppConfig {
            skin_id,
            oled_pixel_shift: false,
            ..AppConfig::default()
        };
        let cfg_on = AppConfig {
            oled_pixel_shift: true,
            ..cfg_off.clone()
        };

        let snap_off = ClockSnapshot::from_datetime(dt(9, 0, 0), &cfg_off);
        let mut snap_on = ClockSnapshot::from_datetime(dt(9, 0, 0), &cfg_on);
        snap_on.pixel_shift = PixelOffset { x: 16, y: -12 };

        let mut s_off = RenderSurface::new(800, 450).expect("off");
        let mut s_on = RenderSurface::new(800, 450).expect("on");
        ClockRenderer::render(&mut s_off, &RenderFrame::static_frame(snap_off, cfg_off))
            .expect("render off");
        ClockRenderer::render(&mut s_on, &RenderFrame::static_frame(snap_on, cfg_on))
            .expect("render on");

        assert!(
            count_diff_pixels(&s_off, &s_on) > 400,
            "expected shifted pixels for {skin_id}"
        );
        let expected_canvas = skin_id.palette().canvas.to_rgba_bytes(255);
        assert_eq!(s_on.pixel_rgba(0, 0), Some(expected_canvas));
        assert_eq!(s_on.pixel_rgba(799, 449), Some(expected_canvas));
    }
}

#[test]
fn compact_thumbnail_swatches_are_valid_and_pairwise_distinct_for_all_six_skins() {
    let mut swatches = Vec::new();
    let mut reusable = RenderSurface::new(120, 68).expect("reusable");

    for skin_id in ALL_SKIN_IDS {
        let swatch = render_skin_swatch(skin_id, 160, 90).expect("160x90 swatch");
        assert_eq!((swatch.width(), swatch.height()), (160, 90));
        let expected_canvas = skin_id.palette().canvas.to_rgba_bytes(255);
        assert_eq!(swatch.pixel_rgba(0, 0), Some(expected_canvas));

        let non_canvas = swatch
            .pixmap()
            .data()
            .chunks_exact(4)
            .filter(|px| *px != expected_canvas)
            .count();
        assert!(non_canvas > 100, "swatch for {skin_id} appeared blank");

        // Zero-reallocation `render_skin_swatch_into` also succeeds cleanly at 120x68
        render_skin_swatch_into(&mut reusable, skin_id).expect("120x68 reusable swatch");
        assert_eq!(reusable.pixel_rgba(0, 0), Some(expected_canvas));

        swatches.push((skin_id, swatch));
    }

    // Verify every pair of skins produces a visibly distinct swatch
    for i in 0..swatches.len() {
        for j in (i + 1)..swatches.len() {
            let diff = count_diff_pixels(&swatches[i].1, &swatches[j].1);
            assert!(
                diff > 500,
                "swatches {} and {} were unexpectedly similar ({diff} diff px)",
                swatches[i].0,
                swatches[j].0
            );
        }
    }

    // Sanity check split-flap list stays covered
    assert_eq!(
        SPLIT_FLAP_SKINS.len() + ADDITIONAL_SKINS.len(),
        ALL_SKIN_IDS.len()
    );
}

#[test]
fn swiss_analog_interpolates_single_second_hand_clockwise_with_zero_ghost_trails() {
    // Wrap-around across 12 o'clock advances clockwise (+6°), never backwards (-354°).
    let wrap_mid = interpolate_clockwise_angle_deg(354.0, 0.0, 0.5);
    assert!((wrap_mid - 357.0).abs() < 1e-3, "got {wrap_mid}");
    let wrap_end = interpolate_clockwise_angle_deg(354.0, 0.0, 1.0);
    assert!(wrap_end.abs() < 1e-3 || (wrap_end - 360.0).abs() < 1e-3);

    // Render mid-transition between 00:00:00 (0° / 12 o'clock) and 00:00:10 (60° / 2 o'clock).
    // If bitmap crossfade were still used, ghost red pixels would remain at 0° AND 60°.
    let cfg = AppConfig {
        skin_id: SkinId::SwissAnalog,
        show_seconds: true,
        show_date: false,
        transition_mode: TransitionMode::Flip,
        ..AppConfig::default()
    };
    let prev = ClockSnapshot::from_datetime(dt(6, 30, 0), &cfg);
    let curr = ClockSnapshot::from_datetime(dt(6, 30, 10), &cfg);

    let size = 480_u32;
    let cx = (size as f32) * 0.5;
    let cy = (size as f32) * 0.5;
    let radius = (size as f32) * 0.72 * 0.5;
    let lollipop_dist = radius * 0.65;

    let is_swiss_red = |px: [u8; 4]| px[0] > 160 && px[1] < 90 && px[2] < 120;

    let mut surface = RenderSurface::new(size, size).expect("480x480");
    for elapsed_ms in [30_u32, 60, 90, 120] {
        let frame = RenderFrame::animated(prev.clone(), curr.clone(), cfg.clone(), elapsed_ms);
        ClockRenderer::render(&mut surface, &frame).expect("render interpolated swiss frame");

        // Zero crossfade scratch allocations: Swiss Analog draws in a single crisp pass.
        assert_eq!(surface.crossfade_scratch_allocations(), 0);

        // Previous 12-o'clock lollipop location (0°) must contain ZERO ghost red pixels.
        let prev_x = cx.round() as u32;
        let prev_y = (cy - lollipop_dist).round() as u32;
        assert!(
            !is_swiss_red(surface.pixel_rgba(prev_x, prev_y).expect("prev tip")),
            "ghost red trail remained at previous 0° hand tip at elapsed={elapsed_ms}ms"
        );

        // Single active red second hand still renders clearly on the dial.
        let total_red = surface
            .pixmap()
            .data()
            .chunks_exact(4)
            .filter(|px| is_swiss_red([px[0], px[1], px[2], px[3]]))
            .count();
        assert!(
            total_red > 150,
            "expected visible interpolated red second hand at elapsed={elapsed_ms}ms"
        );
    }

    // Settled frame matches static current render bit-for-bit.
    let mut static_curr = RenderSurface::new(size, size).expect("static curr");
    ClockRenderer::render(
        &mut static_curr,
        &RenderFrame::static_frame(curr.clone(), cfg.clone()),
    )
    .expect("static curr");
    ClockRenderer::render(
        &mut surface,
        &RenderFrame::animated(prev, curr, cfg, CROSSFADE_MS),
    )
    .expect("settled");
    assert_eq!(surface.pixmap().data(), static_curr.pixmap().data());
}

#[test]
fn split_flap_layout_is_pixel_snapped_midpoint_has_no_brightness_flash_and_reuses_cache() {
    let cfg = AppConfig {
        skin_id: SkinId::LightEdition,
        time_format: TimeFormat::Hour12,
        show_seconds: true,
        show_date: true,
        transition_mode: TransitionMode::Flip,
        ..AppConfig::default()
    };
    let prev = ClockSnapshot::from_datetime(dt(9, 12, 34), &cfg);
    let curr = ClockSnapshot::from_datetime(dt(9, 12, 35), &cfg);

    // 1. Tile coordinates are exact integers with even heights across key resolutions.
    for &(w, h) in &[(1920, 1080), (1080, 1920), (480, 270), (400, 225)] {
        let layout = compute_split_flap_layout(w, h, &curr, &cfg);
        for tile in &layout.tiles {
            assert_eq!(tile.x.fract(), 0.0, "non-integer tile.x at {w}x{h}");
            assert_eq!(tile.y.fract(), 0.0, "non-integer tile.y at {w}x{h}");
            assert_eq!(tile.width.fract(), 0.0, "non-integer tile.width at {w}x{h}");
            assert_eq!(
                tile.height.fract(),
                0.0,
                "non-integer tile.height at {w}x{h}"
            );
            assert_eq!(
                (tile.height as u32) % 2,
                0,
                "odd tile height at {w}x{h}: {}",
                tile.height
            );
        }
    }

    // 2. Across the 139ms -> 141ms midpoint, lower-half luminance stays continuous (zero flash)
    //    and reusable flip scratch allocates strictly once for the animated seconds tile.
    let w = 640_u32;
    let h = 360_u32;
    let layout = compute_split_flap_layout(w, h, &curr, &cfg);
    let sec_tile = layout.tiles[2];
    let x0 = sec_tile.x as u32;
    let x1 = sec_tile.right() as u32;
    let mid_y = (sec_tile.y + sec_tile.height * 0.5) as u32;
    let y1 = sec_tile.bottom() as u32;

    let lower_half_luma = |surface: &RenderSurface| -> f64 {
        let pixels = copy_rect_pixels(surface, x0, mid_y + 2, x1, y1 - 2);
        let sum: f64 = pixels
            .iter()
            .map(|px| f64::from(perceptual_luma([px[0], px[1], px[2]])))
            .sum();
        sum / (pixels.len().max(1) as f64)
    };

    let mut surface = RenderSurface::new(w, h).expect("640x360");
    let mut luma_139 = 0.0_f64;
    let mut luma_141 = 0.0_f64;

    for ms in [16_u32, 32, 64, 96, 128, 139, 141, 160, 192, 224, 256] {
        let frame = RenderFrame::animated(prev.clone(), curr.clone(), cfg.clone(), ms);
        ClockRenderer::render(&mut surface, &frame).expect("render split-flap frame");
        if ms == 139 {
            luma_139 = lower_half_luma(&surface);
        }
        if ms == 141 {
            luma_141 = lower_half_luma(&surface);
        }
    }

    assert_eq!(
        surface.flip_scratch_allocations(),
        1,
        "animated seconds tile should allocate its flip scratch cache only once"
    );
    assert!(
        (luma_141 - luma_139).abs() < 4.0,
        "detected midpoint brightness pop/flicker across 139ms->141ms: {luma_139:.2} vs {luma_141:.2}"
    );
}

#[test]
fn frame_zero_never_flashes_new_digit_and_retro_amber_interpolates_segments_in_single_pass() {
    for skin_id in [
        SkinId::MidnightOled,
        SkinId::RetroAmber,
        SkinId::SwissAnalog,
    ] {
        let cfg = AppConfig {
            skin_id,
            show_seconds: true,
            transition_mode: TransitionMode::Fade,
            ..AppConfig::default()
        };
        let prev = ClockSnapshot::from_datetime(dt(10, 15, 20), &cfg);
        let curr = ClockSnapshot::from_datetime(dt(10, 15, 21), &cfg);

        let mut static_prev = RenderSurface::new(480, 270).expect("static prev");
        ClockRenderer::render(
            &mut static_prev,
            &RenderFrame::static_frame(prev.clone(), cfg.clone()),
        )
        .expect("render static prev");

        let mut surface = RenderSurface::new(480, 270).expect("480x270");

        // Elapsed 0ms (opacity = 0.0) MUST match `previous` bit-for-bit (zero 1-frame flash of `current`).
        let frame_0 = RenderFrame::animated(prev.clone(), curr.clone(), cfg.clone(), 0);
        ClockRenderer::render(&mut surface, &frame_0).expect("render 0ms frame");
        assert_eq!(
            surface.pixmap().data(),
            static_prev.pixmap().data(),
            "{skin_id} flashed new digit at elapsed=0ms instead of starting from previous"
        );

        for ms in [16_u32, 32, 48, 64, 80, 96, 112, 128, 144, 160] {
            let frame = RenderFrame::animated(prev.clone(), curr.clone(), cfg.clone(), ms);
            ClockRenderer::render(&mut surface, &frame).expect("render transition frame");
            if skin_id == SkinId::MidnightOled {
                assert_eq!(surface.pixel_rgba(0, 0), Some([0, 0, 0, 255]));
                assert_eq!(surface.pixel_rgba(479, 269), Some([0, 0, 0, 255]));
            }
        }

        let expected_allocs = match skin_id {
            SkinId::MidnightOled => 1,
            SkinId::RetroAmber | SkinId::SwissAnalog => 0,
            _ => unreachable!(),
        };
        assert_eq!(
            surface.crossfade_scratch_allocations(),
            expected_allocs,
            "{skin_id} unexpected crossfade scratch allocation count"
        );
    }
}
