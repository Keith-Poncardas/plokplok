//! End-to-end integration tests for `plokplok-screensaver` runtime contracts.

use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use plokplok_core::{
    ALL_SKIN_IDS, AppConfig, ClockDateTime, MonitorMode, SkinId, TimeFormat, TransitionMode,
    Weekday, save_config_to_path,
};
use plokplok_render::{ClockRenderer, RenderSurface};
use plokplok_screensaver::{
    ANIMATION_FRAME_INTERVAL_MS, CliAction, DismissalConfig, DismissalController,
    DismissalDecision, DismissalReason, MonitorRole, TickScheduler, parse_cli_args, plan_monitors,
    resolve_run_config,
};

fn dt(hour: u8, minute: u8, second: u8, ms: u16) -> ClockDateTime {
    ClockDateTime::new(2026, 12, 28, Weekday::Mon, hour, minute, second, ms)
}

#[test]
fn scheduler_renders_every_skin_through_xrgb_pipeline_and_settles_to_idle() {
    let mut surface = RenderSurface::new(320, 180).expect("valid surface");
    let mut xrgb_buf = vec![0_u32; 320 * 180];

    for skin_id in ALL_SKIN_IDS {
        let cfg = AppConfig {
            skin_id,
            time_format: TimeFormat::Hour12,
            show_seconds: false,
            show_date: true,
            transition_mode: TransitionMode::Flip,
            oled_pixel_shift: true,
            ..AppConfig::default()
        };
        let mut sched = TickScheduler::new(cfg);

        // Initial static frame at 10:09:00.000
        let init = sched.poll(dt(10, 9, 0, 0), 0);
        assert!(init.needs_redraw);
        assert!(!init.is_animating);
        assert_eq!(init.next_wake, Duration::from_millis(60_000));

        ClockRenderer::render(&mut surface, init.frame.as_ref().expect("initial frame"))
            .expect("render initial");
        surface.copy_xrgb_u32(&mut xrgb_buf).expect("xrgb export");
        assert!(xrgb_buf.iter().any(|&px| px != 0));

        // Minute ticks at 10:10:00.000 -> steps through active transition at <=16ms cadence
        let mut now_ms = 60_000_u64;
        let mut anim_frames = 0_u32;

        let settled = loop {
            let offset_ms = (now_ms - 60_000) as u16;
            let step = sched.poll(dt(10, 10, 0, offset_ms), now_ms);
            assert!(step.needs_redraw);
            let frame = step.frame.as_ref().expect("frame during transition");
            ClockRenderer::render(&mut surface, frame).expect("render transition");
            surface
                .copy_xrgb_u32(&mut xrgb_buf)
                .expect("xrgb export during transition");

            if step.is_animating {
                assert!(
                    step.next_wake <= Duration::from_millis(u64::from(ANIMATION_FRAME_INTERVAL_MS))
                );
                anim_frames += 1;
                now_ms += step.next_wake.as_millis() as u64;
                assert!(
                    anim_frames < 40,
                    "transition for {skin_id:?} did not settle"
                );
            } else {
                break step;
            }
        };

        assert!(
            anim_frames >= 10,
            "expected smooth animation frames for {skin_id:?}"
        );
        assert!(settled.next_wake > Duration::from_secs(59));

        // Subsequent spurious wakeup does zero rendering
        let idle = sched.poll(dt(10, 10, 15, 0), now_ms + 15_000);
        assert!(!idle.needs_redraw);
        assert!(!idle.is_animating);
        assert!(idle.frame.is_none());
        assert_eq!(idle.next_wake, Duration::from_millis(45_000));
    }
}

#[test]
fn cli_preview_with_explicit_config_never_mutates_file_on_disk() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("plokplok-p3s1-test-{unique}"));
    let cfg_path = dir.join("preview-config.toml");

    let saved = AppConfig {
        skin_id: SkinId::WarmPaper,
        time_format: TimeFormat::Hour24,
        show_seconds: false,
        show_date: true,
        scale: 95,
        brightness: 80,
        transition_mode: TransitionMode::Fade,
        monitor_mode: MonitorMode::PrimaryOnly,
        oled_pixel_shift: false,
    };
    save_config_to_path(&cfg_path, &saved).expect("save temp config");
    let before_bytes = fs::read(&cfg_path).expect("read saved config");

    let action = parse_cli_args([
        "--preview",
        "--config",
        cfg_path.to_str().expect("utf8 path"),
        "--skin",
        "swiss_analog",
        "--seconds",
        "--monitors",
        "all",
    ])
    .expect("parse cli");

    let CliAction::Run(run_opts) = action else {
        panic!("expected Run");
    };
    let resolved = resolve_run_config(&run_opts);

    // Overrides applied in memory while preserving untouched fields from config file
    assert_eq!(resolved.skin_id, SkinId::SwissAnalog);
    assert_eq!(resolved.time_format, TimeFormat::Hour24);
    assert!(resolved.show_seconds);
    assert!(resolved.show_date);
    assert_eq!(resolved.scale, 95);
    assert_eq!(resolved.brightness, 80);
    assert_eq!(resolved.monitor_mode, MonitorMode::AllDisplays);

    // Config file on disk remained byte-for-byte untouched
    let after_bytes = fs::read(&cfg_path).expect("re-read config");
    assert_eq!(before_bytes, after_bytes);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn multi_monitor_primary_only_and_dismissal_flow_integrate_cleanly() {
    let roles = plan_monitors(2, Some(0), MonitorMode::PrimaryOnly);
    assert_eq!(roles, vec![MonitorRole::Clock, MonitorRole::Blank]);

    let mut ctrl = DismissalController::new(DismissalConfig::default());
    // Grace period absorbs initial cursor placement across both monitors
    assert_eq!(
        ctrl.on_cursor_moved(0, 960.0, 540.0, Duration::from_millis(50)),
        DismissalDecision::StayActive
    );
    assert_eq!(
        ctrl.on_cursor_moved(1, 500.0, 400.0, Duration::from_millis(60)),
        DismissalDecision::StayActive
    );
    // Micro-jitter after grace stays active
    assert_eq!(
        ctrl.on_cursor_moved(0, 965.0, 544.0, Duration::from_secs(5)),
        DismissalDecision::StayActive
    );
    // Intentional move on secondary monitor dismisses cleanly
    assert_eq!(
        ctrl.on_cursor_moved(1, 520.0, 400.0, Duration::from_secs(5)),
        DismissalDecision::Dismiss(DismissalReason::MouseMoved)
    );
}
