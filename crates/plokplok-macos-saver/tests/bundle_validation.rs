//! Cross-platform integration tests for `plokplok-macos-saver` bundle validation and frame driver.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use plokplok_core::{
    ALL_SKIN_IDS, AppConfig, ClockDateTime, FLIP_TOTAL_MS, TransitionMode, Weekday,
};
use plokplok_macos_saver::{
    ANIMATION_INTERVAL_SECS, BundleValidationError, MACOS_SAVER_BUNDLE_ID, MACOS_SAVER_BUNDLE_NAME,
    MACOS_SAVER_EXECUTABLE, MACOS_SAVER_PRINCIPAL_CLASS, SaverBundleMetadata, SaverRenderDriver,
    generate_info_plist, validate_saver_bundle,
};

static NEXT_TEST_ID: AtomicU64 = AtomicU64::new(0);

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn fresh_temp_dir(prefix: &str) -> PathBuf {
    let id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("plokplok-{prefix}-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp test dir");
    dir
}

fn stage_valid_saver_bundle(parent: &Path) -> PathBuf {
    let root = workspace_root();
    let bundle = parent.join(MACOS_SAVER_BUNDLE_NAME);
    let macos_dir = bundle.join("Contents").join("MacOS");
    let resources_dir = bundle.join("Contents").join("Resources");
    fs::create_dir_all(&macos_dir).expect("create MacOS dir");
    fs::create_dir_all(&resources_dir).expect("create Resources dir");

    let plist = generate_info_plist(&SaverBundleMetadata::default());
    fs::write(bundle.join("Contents").join("Info.plist"), plist).expect("write Info.plist");

    // Non-empty placeholder Mach-O/cdylib payload for cross-platform bundle structure testing.
    fs::write(
        macos_dir.join(MACOS_SAVER_EXECUTABLE),
        b"\xcf\xfa\xed\xfeplokplok",
    )
    .expect("write executable");

    fs::copy(
        root.join("assets/icons/macos/thumbnail.png"),
        resources_dir.join("thumbnail.png"),
    )
    .expect("copy real thumbnail.png");
    fs::copy(
        root.join("assets/icons/macos/thumbnail@2x.png"),
        resources_dir.join("thumbnail@2x.png"),
    )
    .expect("copy real thumbnail@2x.png");

    bundle
}

#[test]
fn validates_staged_bundle_with_real_macos_thumbnails_and_rejects_corrupt_variants() {
    let temp = fresh_temp_dir("macos-bundle");
    let bundle = stage_valid_saver_bundle(&temp);

    let report = validate_saver_bundle(&bundle).expect("staged bundle should validate");
    assert_eq!(report.bundle_identifier, MACOS_SAVER_BUNDLE_ID);
    assert_eq!(report.principal_class, MACOS_SAVER_PRINCIPAL_CLASS);
    assert!(report.executable_bytes > 0);
    assert!(report.thumbnail_1x_path.is_file());
    assert!(report.thumbnail_2x_path.is_file());

    // Corrupt thumbnail signature -> InvalidThumbnail
    fs::write(&report.thumbnail_2x_path, b"not-a-png").unwrap();
    assert!(matches!(
        validate_saver_bundle(&bundle),
        Err(BundleValidationError::InvalidThumbnail { .. })
    ));

    // Restore thumbnail, empty executable -> MissingOrEmptyExecutable
    fs::copy(
        workspace_root().join("assets/icons/macos/thumbnail@2x.png"),
        &report.thumbnail_2x_path,
    )
    .unwrap();
    fs::write(&report.executable_path, b"").unwrap();
    assert!(matches!(
        validate_saver_bundle(&bundle),
        Err(BundleValidationError::MissingOrEmptyExecutable(_))
    ));

    // Corrupt principal class in Info.plist -> InvalidInfoPlist
    fs::write(&report.executable_path, b"nonempty").unwrap();
    let bad_plist = generate_info_plist(&SaverBundleMetadata::default())
        .replace(MACOS_SAVER_PRINCIPAL_CLASS, "WrongClass");
    fs::write(&report.info_plist_path, bad_plist).unwrap();
    assert!(matches!(
        validate_saver_bundle(&bundle),
        Err(BundleValidationError::InvalidInfoPlist(_))
    ));

    let _ = fs::remove_dir_all(&temp);
}

#[test]
fn bundle_assembly_script_exists_and_references_canonical_bundle_metadata() {
    let script_path = workspace_root().join("scripts/macos/build_saver_bundle.sh");
    let script = fs::read_to_string(&script_path).expect("read build_saver_bundle.sh");
    assert!(script.contains("cargo build -p plokplok-macos-saver"));
    assert!(script.contains(MACOS_SAVER_BUNDLE_NAME));
    assert!(script.contains(MACOS_SAVER_BUNDLE_ID));
    assert!(script.contains(MACOS_SAVER_PRINCIPAL_CLASS));
    assert!(script.contains("thumbnail.png"));
    assert!(script.contains("thumbnail@2x.png"));
}

#[test]
fn saver_render_driver_renders_all_six_skins_and_completes_flip_cycle() {
    let t0 = Instant::now();
    let dt_start = ClockDateTime::new(2026, 12, 28, Weekday::Mon, 9, 41, 0, 0);
    let dt_next = ClockDateTime::new(2026, 12, 28, Weekday::Mon, 9, 42, 0, 0);

    for &skin_id in &ALL_SKIN_IDS {
        let cfg = AppConfig {
            skin_id,
            show_seconds: false,
            show_date: true,
            transition_mode: TransitionMode::Flip,
            ..AppConfig::default()
        };
        let mut driver = SaverRenderDriver::with_config(cfg, false);
        let initial = driver.render_frame(400, 225, dt_start, t0).unwrap();
        assert_eq!(initial.rgba.len(), 400 * 225 * 4);
        assert!(!initial.is_animating);

        let flip_begin = driver
            .render_frame(400, 225, dt_next, t0 + Duration::from_secs(60))
            .unwrap();
        assert!(flip_begin.is_animating);
        assert!((flip_begin.next_interval_secs - ANIMATION_INTERVAL_SECS).abs() < 0.0001);

        let settled = driver
            .render_frame(
                400,
                225,
                ClockDateTime::new(2026, 12, 28, Weekday::Mon, 9, 42, 0, 280),
                t0 + Duration::from_secs(60) + Duration::from_millis(u64::from(FLIP_TOTAL_MS)),
            )
            .unwrap();
        assert!(!settled.is_animating);
        assert!(settled.next_interval_secs > 59.0);
    }
}
