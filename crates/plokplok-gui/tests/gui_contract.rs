//! Headless integration contract tests for `plokplok-gui` (`P4-S1` & `P4-S2`).
//!
//! Validates design-token parity, window chrome bounds, official icon generation, embedded live
//! preview rendering, skin swatch generation, all 8 customization settings, non-destructive
//! fullscreen preview CLI round-trip, atomic temp-dir `config.toml` persistence & relaunch,
//! cross-platform OS apply/status/settings flows, keyboard shortcuts, and plain-language UI copy
//! without requiring a display server or mutating host OS state.

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use plokplok_core::{
    ALL_SKIN_IDS, AppConfig, ClockDateTime, ConfigError, ConfigLoadOutcome, MonitorMode, SkinId,
    TimeFormat, TransitionMode, Weekday, load_config_from_path, save_config_to_path,
};
use plokplok_gui::theme::notice_container;
use plokplok_gui::{
    ANIMATION_POLL_MS, AppState, EMBEDDED_PREVIEW_HEIGHT, EMBEDDED_PREVIEW_WIDTH, EmbeddedPreview,
    IDLE_POLL_MS, Message, NoticeKind, OpenOsSettingsOutcome, OsApplyOutcome, OsScreensaverBadge,
    PreviewLaunchError, SKIN_SWATCH_HEIGHT, SKIN_SWATCH_WIDTH, SaveAndApplyOutcome,
    SkinNavDirection, StateEffect, SystemBridge, UiPalette, UiThemeMode, WINDOW_DEFAULT_HEIGHT,
    WINDOW_DEFAULT_WIDTH, WINDOW_MAX_HEIGHT, WINDOW_MAX_WIDTH, WINDOW_MIN_HEIGHT, WINDOW_MIN_WIDTH,
    build_preview_cli_args, build_skin_swatches, build_window_icon, build_window_settings,
    classify_linux_apply, classify_macos_apply, classify_windows_apply, copy,
    execute_save_and_apply, feedback, format_config_save_error, map_keyboard_shortcut,
    navigate_skin_grid, preview_poll_interval_ms, skin_card_label, skin_full_name,
};
use plokplok_screensaver::{CliAction, ScreensaverMode, parse_cli_args};

static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(0);

struct TempTestDir {
    path: PathBuf,
}

impl TempTestDir {
    fn new(label: &str) -> Self {
        let seq = TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "plokplok-gui-test-{label}-{}-{seq}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("create temp test dir");
        Self { path: dir }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempTestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn tokens_json_text() -> String {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let tokens_path = manifest_dir.join("../../docs/design/tokens.json");
    fs::read_to_string(&tokens_path)
        .unwrap_or_else(|err| panic!("failed to read '{}': {err}", tokens_path.display()))
}

fn extract_section<'a>(text: &'a str, key: &str) -> &'a str {
    let needle = format!("\"{key}\"");
    let start = text
        .find(&needle)
        .unwrap_or_else(|| panic!("missing JSON section '{key}'"));
    let brace_start = text[start..]
        .find('{')
        .map(|offset| start + offset)
        .unwrap_or_else(|| panic!("missing opening brace for '{key}'"));

    let mut depth = 0usize;
    for (idx, ch) in text[brace_start..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return &text[brace_start..=brace_start + idx];
                }
            }
            _ => {}
        }
    }
    panic!("unclosed JSON section '{key}'");
}

fn extract_string(section: &str, key: &str) -> String {
    let needle = format!("\"{key}\"");
    let pos = section
        .find(&needle)
        .unwrap_or_else(|| panic!("missing key '{key}' in section"));
    let after_colon = &section[pos + needle.len()..];
    let colon = after_colon.find(':').expect("colon after key");
    let rest = after_colon[colon + 1..].trim_start();
    assert!(
        rest.starts_with('"'),
        "expected string value for '{key}', found: {rest}"
    );
    let inner = &rest[1..];
    let end = inner.find('"').expect("closing quote");
    inner[..end].to_owned()
}

fn extract_u32(section: &str, key: &str) -> u32 {
    let needle = format!("\"{key}\"");
    let pos = section
        .find(&needle)
        .unwrap_or_else(|| panic!("missing key '{key}' in section"));
    let after_colon = &section[pos + needle.len()..];
    let colon = after_colon.find(':').expect("colon after key");
    let digits: String = after_colon[colon + 1..]
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits
        .parse::<u32>()
        .unwrap_or_else(|err| panic!("failed to parse u32 for '{key}': {err}"))
}

fn assert_palette_matches_json(palette: UiPalette, mode_section: &str) {
    let surface = extract_section(mode_section, "surface");
    let border = extract_section(mode_section, "border");
    let text = extract_section(mode_section, "text");
    let accent = extract_section(mode_section, "accent");
    let action = extract_section(mode_section, "action");
    let status = extract_section(mode_section, "status");

    assert_eq!(
        palette.surface_canvas.to_hex(),
        extract_string(surface, "canvas")
    );
    assert_eq!(
        palette.surface_card.to_hex(),
        extract_string(surface, "card")
    );
    assert_eq!(
        palette.surface_elevated.to_hex(),
        extract_string(surface, "elevated")
    );
    assert_eq!(
        palette.border_subtle.to_hex(),
        extract_string(border, "subtle")
    );
    assert_eq!(
        palette.border_strong.to_hex(),
        extract_string(border, "strong")
    );
    assert_eq!(
        palette.text_primary.to_hex(),
        extract_string(text, "primary")
    );
    assert_eq!(
        palette.text_secondary.to_hex(),
        extract_string(text, "secondary")
    );
    assert_eq!(palette.text_muted.to_hex(), extract_string(text, "muted"));
    assert_eq!(
        palette.accent_primary.to_hex(),
        extract_string(accent, "primary")
    );
    assert_eq!(
        palette.accent_primary_fg.to_hex(),
        extract_string(accent, "primaryFg")
    );
    assert_eq!(
        palette.action_primary_bg.to_hex(),
        extract_string(action, "primaryBg")
    );
    assert_eq!(
        palette.action_primary_fg.to_hex(),
        extract_string(action, "primaryFg")
    );
    assert_eq!(
        palette.status_success.to_hex(),
        extract_string(status, "success")
    );
    assert_eq!(
        palette.status_warning.to_hex(),
        extract_string(status, "warning")
    );
    assert_eq!(
        palette.status_danger.to_hex(),
        extract_string(status, "danger")
    );
}

#[test]
fn ui_palettes_and_window_bounds_match_design_tokens_json() {
    let raw = tokens_json_text();
    let ui_section = extract_section(&raw, "ui");
    let dark_section = extract_section(ui_section, "dark");
    let light_section = extract_section(ui_section, "light");
    let window_section = extract_section(&raw, "window");

    assert_palette_matches_json(UiPalette::for_mode(UiThemeMode::Dark), dark_section);
    assert_palette_matches_json(UiPalette::for_mode(UiThemeMode::Light), light_section);

    assert_eq!(
        WINDOW_DEFAULT_WIDTH as u32,
        extract_u32(window_section, "defaultWidth")
    );
    assert_eq!(
        WINDOW_DEFAULT_HEIGHT as u32,
        extract_u32(window_section, "defaultHeight")
    );
    assert_eq!(
        WINDOW_MIN_WIDTH as u32,
        extract_u32(window_section, "minWidth")
    );
    assert_eq!(
        WINDOW_MIN_HEIGHT as u32,
        extract_u32(window_section, "minHeight")
    );

    let settings = build_window_settings();
    assert_eq!(settings.size.width, WINDOW_DEFAULT_WIDTH);
    assert_eq!(settings.size.height, WINDOW_DEFAULT_HEIGHT);
    assert_eq!(settings.min_size.unwrap().width, WINDOW_MIN_WIDTH);
    assert_eq!(settings.min_size.unwrap().height, WINDOW_MIN_HEIGHT);
    assert_eq!(settings.max_size.unwrap().width, WINDOW_DEFAULT_WIDTH);
    assert_eq!(settings.max_size.unwrap().height, WINDOW_DEFAULT_HEIGHT);
    assert_eq!(WINDOW_MAX_WIDTH, WINDOW_DEFAULT_WIDTH);
    assert_eq!(WINDOW_MAX_HEIGHT, WINDOW_DEFAULT_HEIGHT);
    assert!(!settings.resizable);
    assert!(settings.icon.is_some());
    assert!(build_window_icon().is_some());
}

#[test]
fn skin_swatches_render_all_six_skins_in_canonical_order_with_distinct_pixels() {
    let swatches = build_skin_swatches().expect("skin swatches should render cleanly");
    assert_eq!(swatches.len(), ALL_SKIN_IDS.len());

    let expected_bytes = (SKIN_SWATCH_WIDTH as usize) * (SKIN_SWATCH_HEIGHT as usize) * 4;
    for (idx, (skin_id, buf)) in swatches.iter().enumerate() {
        assert_eq!(*skin_id, ALL_SKIN_IDS[idx]);
        assert_eq!(buf.width, SKIN_SWATCH_WIDTH);
        assert_eq!(buf.height, SKIN_SWATCH_HEIGHT);
        assert_eq!(buf.rgba.len(), expected_bytes);
        assert!(
            buf.rgba.chunks_exact(4).any(|px| px[3] == 255),
            "swatch for {} should contain opaque rendered pixels",
            skin_id.slug()
        );
    }

    for i in 0..swatches.len() {
        for j in (i + 1)..swatches.len() {
            assert_ne!(
                swatches[i].1.rgba,
                swatches[j].1.rgba,
                "swatches {} and {} should be visually distinct",
                swatches[i].0.slug(),
                swatches[j].0.slug()
            );
        }
    }
}

#[test]
fn every_skin_and_setting_updates_draft_config_and_re_renders_preview_immediately() {
    let mut state = AppState::from_config(AppConfig::default());
    let now = ClockDateTime::new(2026, 12, 28, Weekday::Mon, 14, 35, 22, 0);
    let mut preview = EmbeddedPreview::new(state.draft_config.clone(), now, 0)
        .expect("embedded preview initial render");

    assert_eq!(preview.width(), EMBEDDED_PREVIEW_WIDTH);
    assert_eq!(preview.height(), EMBEDDED_PREVIEW_HEIGHT);
    assert!(!state.is_dirty());

    let baseline_pixels = preview.rgba().to_vec();

    // Exercise all 8 customization settings + skin switch.
    let updates: Vec<Message> = vec![
        Message::SelectSkin(SkinId::LightEdition),
        Message::SetTimeFormat(TimeFormat::Hour24),
        Message::ToggleSeconds(true),
        Message::ToggleDate(true),
        Message::SetScale(115),
        Message::SetBrightness(70),
        Message::SetTransitionMode(TransitionMode::Fade),
        Message::SetMonitorMode(MonitorMode::PrimaryOnly),
        Message::ToggleOledPixelShift(true),
    ];

    let mut generation = preview.frame_generation();
    for msg in updates {
        let effect = state.apply(msg);
        assert_eq!(effect, StateEffect::RefreshPreview);
        preview
            .update_config(state.draft_config.clone(), now, 100)
            .expect("re-render preview");
        generation += 1;
        assert_eq!(preview.frame_generation(), generation);
    }

    assert!(state.is_dirty());
    assert!(state.can_save());
    assert!(state.can_reset());
    assert_ne!(preview.rgba(), baseline_pixels.as_slice());

    // Open OS Settings is always available regardless of dirty state.
    assert_eq!(
        state.apply(Message::OpenOsSettings),
        StateEffect::OpenOsSettingsRequested
    );

    // Save & Apply emits requested config when dirty and blocks duplicate triggers while saving.
    let edited = state.draft_config.clone();
    assert_eq!(
        state.apply(Message::SaveAndApply),
        StateEffect::SaveAndApplyRequested(edited.clone())
    );
    assert!(state.is_saving);
    assert!(!state.can_save());
    assert!(!state.can_reset());

    // Finish save with a simulated error so Reset can still be verified against original baseline.
    state.apply(Message::SaveAndApplyFinished(
        SaveAndApplyOutcome::SaveFailed {
            message: feedback::SAVE_ERR_IO.to_owned(),
        },
    ));
    assert!(!state.is_saving);
    assert!(state.is_dirty());

    assert_eq!(
        state.apply(Message::ResetChanges),
        StateEffect::RefreshPreview
    );
    assert!(!state.is_dirty());
    assert_eq!(state.draft_config, state.saved_config);
    assert_eq!(state.apply(Message::SaveAndApply), StateEffect::None);
    assert_eq!(state.apply(Message::ResetChanges), StateEffect::None);
}

#[test]
fn fullscreen_preview_cli_args_round_trip_across_configurations() {
    let cases = [
        AppConfig::default(),
        AppConfig {
            skin_id: SkinId::MidnightOled,
            time_format: TimeFormat::Hour24,
            show_seconds: true,
            show_date: true,
            scale: 50,
            brightness: 20,
            transition_mode: TransitionMode::Instant,
            monitor_mode: MonitorMode::PrimaryOnly,
            oled_pixel_shift: true,
        },
        AppConfig {
            skin_id: SkinId::RetroAmber,
            time_format: TimeFormat::Hour12,
            show_seconds: false,
            show_date: true,
            scale: 250,    // out-of-range -> must clamp to 125
            brightness: 5, // out-of-range -> must clamp to 20
            transition_mode: TransitionMode::Fade,
            monitor_mode: MonitorMode::AllDisplays,
            oled_pixel_shift: false,
        },
        AppConfig {
            skin_id: SkinId::WarmPaper,
            time_format: TimeFormat::Hour24,
            show_seconds: true,
            show_date: false,
            scale: 105,
            brightness: 95,
            transition_mode: TransitionMode::Flip,
            monitor_mode: MonitorMode::AllDisplays,
            oled_pixel_shift: true,
        },
    ];

    for raw_cfg in cases {
        let args = build_preview_cli_args(&raw_cfg);
        let parsed = parse_cli_args(&args).expect("generated preview args must parse cleanly");
        let CliAction::Run(opts) = parsed else {
            panic!("expected CliAction::Run");
        };
        assert_eq!(opts.mode, ScreensaverMode::Preview);
        assert_eq!(
            opts.overrides.apply_to(AppConfig::default()),
            raw_cfg.sanitized()
        );
    }
}

#[test]
fn keyboard_shortcuts_and_skin_grid_navigation_are_complete() {
    assert_eq!(
        map_keyboard_shortcut("s", true, false),
        Some(Message::SaveAndApply)
    );
    assert_eq!(
        map_keyboard_shortcut("P", false, false),
        Some(Message::LaunchFullscreenPreview)
    );
    assert_eq!(
        map_keyboard_shortcut("Space", false, false),
        Some(Message::LaunchFullscreenPreview)
    );
    assert_eq!(
        map_keyboard_shortcut("F11", false, false),
        Some(Message::LaunchFullscreenPreview)
    );
    assert_eq!(
        map_keyboard_shortcut("Escape", false, false),
        Some(Message::DismissNotice)
    );

    // Full 3x2 grid traversal: right through all 6 skins wraps cleanly back to ClassicDark.
    let mut cursor = SkinId::ClassicDark;
    for expected in [
        SkinId::LightEdition,
        SkinId::MidnightOled,
        SkinId::WarmPaper,
        SkinId::RetroAmber,
        SkinId::SwissAnalog,
        SkinId::ClassicDark,
    ] {
        cursor = navigate_skin_grid(cursor, SkinNavDirection::Right);
        assert_eq!(cursor, expected);
    }

    // Vertical column navigation swaps cleanly between row 0 and row 1.
    assert_eq!(
        navigate_skin_grid(SkinId::MidnightOled, SkinNavDirection::Down),
        SkinId::SwissAnalog
    );
    assert_eq!(
        navigate_skin_grid(SkinId::SwissAnalog, SkinNavDirection::Up),
        SkinId::MidnightOled
    );
}

#[test]
fn atomic_save_persists_config_and_restores_on_relaunch_with_zero_temp_files() {
    struct FileBackedMockOsBridge {
        config_path: PathBuf,
        os_active: Cell<bool>,
    }

    impl SystemBridge for FileBackedMockOsBridge {
        fn load_config(&self) -> ConfigLoadOutcome {
            load_config_from_path(&self.config_path)
        }

        fn save_config(&self, config: &AppConfig) -> Result<(), String> {
            save_config_to_path(&self.config_path, config)
                .map_err(|err| format_config_save_error(&err))
        }

        fn query_os_status(&self) -> OsScreensaverBadge {
            if self.os_active.get() {
                OsScreensaverBadge::Active
            } else {
                OsScreensaverBadge::NotSet
            }
        }

        fn apply_os_screensaver(&self, _config: &AppConfig) -> OsApplyOutcome {
            self.os_active.set(true);
            classify_windows_apply(true, true, true)
        }

        fn open_os_settings(&self) -> OpenOsSettingsOutcome {
            OpenOsSettingsOutcome {
                result: Ok(None),
                refreshed_status: self.query_os_status(),
            }
        }
    }

    let dir = TempTestDir::new("atomic-relaunch");
    let config_dir = dir.path().join("PlokPlok");
    let config_path = config_dir.join("config.toml");
    let bridge = FileBackedMockOsBridge {
        config_path: config_path.clone(),
        os_active: Cell::new(false),
    };

    // First launch: clean default state, Not Set badge, Save & Apply disabled.
    let mut state = AppState::load_with_bridge(&bridge);
    assert!(!state.is_dirty());
    assert!(!state.can_save());
    assert_eq!(state.os_status, OsScreensaverBadge::NotSet);
    assert!(state.notice.is_none());

    // Customize multiple settings and trigger Save & Apply.
    state.apply(Message::SelectSkin(SkinId::SwissAnalog));
    state.apply(Message::SetTimeFormat(TimeFormat::Hour24));
    state.apply(Message::ToggleSeconds(true));
    state.apply(Message::ToggleDate(true));
    state.apply(Message::SetScale(115));
    state.apply(Message::SetBrightness(75));
    state.apply(Message::SetTransitionMode(TransitionMode::Fade));
    state.apply(Message::SetMonitorMode(MonitorMode::PrimaryOnly));
    state.apply(Message::ToggleOledPixelShift(true));
    assert!(state.is_dirty());
    assert!(state.can_save());

    let StateEffect::SaveAndApplyRequested(to_save) = state.apply(Message::SaveAndApply) else {
        panic!("expected SaveAndApplyRequested effect");
    };
    let outcome = execute_save_and_apply(&bridge, &to_save);
    state.apply(Message::SaveAndApplyFinished(outcome));

    assert!(!state.is_saving);
    assert!(!state.is_dirty());
    assert!(!state.can_save());
    assert_eq!(state.os_status, OsScreensaverBadge::Active);
    assert_eq!(
        state.notice.as_ref().map(|n| n.kind),
        Some(NoticeKind::Success)
    );

    // Confirm atomic write left zero temporary files behind in the config folder.
    let entries: Vec<String> = fs::read_dir(&config_dir)
        .expect("read temp config dir")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(entries, vec!["config.toml".to_owned()]);

    // Simulate a fresh relaunch reading the persisted config.toml and OS status.
    let relaunched = AppState::load_with_bridge(&bridge);
    assert!(!relaunched.is_dirty());
    assert!(!relaunched.can_save());
    assert_eq!(relaunched.saved_config, to_save);
    assert_eq!(relaunched.draft_config, to_save);
    assert_eq!(relaunched.os_status, OsScreensaverBadge::Active);
    assert!(relaunched.notice.is_none());
}

#[test]
fn save_and_apply_handles_failure_partial_warning_and_open_os_settings_flows() {
    struct ConfigurableBridge {
        fail_save: Cell<bool>,
        apply_calls: Cell<usize>,
        apply_outcome: OsApplyOutcome,
        settings_outcome: OpenOsSettingsOutcome,
    }

    impl SystemBridge for ConfigurableBridge {
        fn load_config(&self) -> ConfigLoadOutcome {
            ConfigLoadOutcome {
                config: AppConfig::default(),
                path: None,
                status: plokplok_core::ConfigLoadStatus::MissingUsingDefault,
                warnings: Vec::new(),
            }
        }

        fn save_config(&self, _config: &AppConfig) -> Result<(), String> {
            if self.fail_save.get() {
                Err(feedback::SAVE_ERR_IO.to_owned())
            } else {
                Ok(())
            }
        }

        fn query_os_status(&self) -> OsScreensaverBadge {
            self.settings_outcome.refreshed_status
        }

        fn apply_os_screensaver(&self, _config: &AppConfig) -> OsApplyOutcome {
            self.apply_calls.set(self.apply_calls.get() + 1);
            self.apply_outcome.clone()
        }

        fn open_os_settings(&self) -> OpenOsSettingsOutcome {
            self.settings_outcome.clone()
        }
    }

    // 1. Stage 1 failure skips Stage 2 and preserves edits.
    let bridge = ConfigurableBridge {
        fail_save: Cell::new(true),
        apply_calls: Cell::new(0),
        apply_outcome: classify_windows_apply(false, false, false),
        settings_outcome: OpenOsSettingsOutcome {
            result: Ok(Some(feedback::LINUX_SETTINGS_GUIDANCE.to_owned())),
            refreshed_status: OsScreensaverBadge::NotSet,
        },
    };
    let mut state = AppState::load_with_bridge(&bridge);
    state.apply(Message::SelectSkin(SkinId::MidnightOled));
    let StateEffect::SaveAndApplyRequested(cfg) = state.apply(Message::SaveAndApply) else {
        panic!("expected SaveAndApplyRequested");
    };
    let fail_outcome = execute_save_and_apply(&bridge, &cfg);
    assert_eq!(bridge.apply_calls.get(), 0);
    state.apply(Message::SaveAndApplyFinished(fail_outcome));
    assert!(state.is_dirty());
    assert_eq!(state.draft_config.skin_id, SkinId::MidnightOled);
    assert_eq!(state.saved_config.skin_id, SkinId::ClassicDark);
    assert_eq!(
        state.notice.as_ref().map(|n| n.kind),
        Some(NoticeKind::Error)
    );

    // 2. Stage 1 succeeds while Stage 2 needs install -> config marked saved, honest NotSet + Warning.
    bridge.fail_save.set(false);
    let StateEffect::SaveAndApplyRequested(cfg) = state.apply(Message::SaveAndApply) else {
        panic!("expected SaveAndApplyRequested on retry");
    };
    let partial_outcome = execute_save_and_apply(&bridge, &cfg);
    assert_eq!(bridge.apply_calls.get(), 1);
    state.apply(Message::SaveAndApplyFinished(partial_outcome));
    assert!(!state.is_dirty());
    assert_eq!(state.saved_config.skin_id, SkinId::MidnightOled);
    assert_eq!(state.os_status, OsScreensaverBadge::NotSet);
    assert_eq!(
        state.notice.as_ref().map(|n| n.kind),
        Some(NoticeKind::Warning)
    );

    // 3. Open OS Settings guidance + focus refresh updates header status cleanly.
    assert_eq!(
        state.apply(Message::OpenOsSettings),
        StateEffect::OpenOsSettingsRequested
    );
    let settings_res = bridge.open_os_settings();
    state.apply(Message::OpenOsSettingsFinished(settings_res));
    assert_eq!(
        state.notice.as_ref().map(|n| n.kind),
        Some(NoticeKind::Info)
    );

    assert_eq!(
        state.apply(Message::RefreshOsStatus),
        StateEffect::RefreshOsStatus
    );
    state.apply(Message::OsStatusRefreshed(OsScreensaverBadge::Active));
    assert_eq!(state.os_status, OsScreensaverBadge::Active);
}

#[test]
fn notice_container_uses_semantic_success_warning_danger_colors_in_both_themes() {
    for mode in [UiThemeMode::Dark, UiThemeMode::Light] {
        let palette = UiPalette::for_mode(mode);

        let success = notice_container(palette, NoticeKind::Success);
        assert_eq!(success.text_color, Some(palette.status_success.to_color()));

        let warning = notice_container(palette, NoticeKind::Warning);
        assert_eq!(warning.text_color, Some(palette.status_warning.to_color()));

        let error = notice_container(palette, NoticeKind::Error);
        assert_eq!(error.text_color, Some(palette.status_danger.to_color()));

        let info = notice_container(palette, NoticeKind::Info);
        assert_eq!(info.text_color, Some(palette.text_primary.to_color()));
    }
}

#[test]
fn embedded_preview_poll_interval_stays_steady_during_seconds_to_avoid_timer_teardown() {
    assert_eq!(preview_poll_interval_ms(true, false), ANIMATION_POLL_MS);
    assert_eq!(preview_poll_interval_ms(true, true), ANIMATION_POLL_MS);
    assert_eq!(preview_poll_interval_ms(false, true), ANIMATION_POLL_MS);
    assert_eq!(preview_poll_interval_ms(false, false), IDLE_POLL_MS);
    const {
        assert!(IDLE_POLL_MS <= 50);
    }
}

#[test]
fn user_facing_ui_copy_contains_zero_technical_jargon() {
    let forbidden = [
        "tiny-skia",
        "toml",
        "config.toml",
        "winit",
        "hwnd",
        "objc2",
        "softbuffer",
        "wgpu",
        "stderr",
        "rgba",
        "cli",
        "registry",
        "hkcu",
        "win32",
        "spi_",
        ".scr",
        ".saver",
        "xdg",
        "syscall",
    ];

    let mut samples: Vec<String> = copy::ALL_STATIC_LABELS
        .iter()
        .map(|s| (*s).to_owned())
        .collect();

    for msg in feedback::ALL_FEEDBACK_MESSAGES {
        samples.push((*msg).to_owned());
    }

    for skin in ALL_SKIN_IDS {
        samples.push(skin_card_label(skin).to_owned());
        samples.push(skin_full_name(skin).to_owned());
    }

    samples.push(OsScreensaverBadge::Active.label().to_owned());
    samples.push(OsScreensaverBadge::NotSet.label().to_owned());
    samples.push(UiThemeMode::Dark.toggle_label().to_owned());
    samples.push(UiThemeMode::Light.toggle_label().to_owned());
    samples.push(
        PreviewLaunchError::SpawnFailed {
            path: PathBuf::from("plokplok-screensaver"),
            reason: "not found".to_owned(),
        }
        .user_message(),
    );
    samples.push(PreviewLaunchError::NonZeroExit { code: Some(1) }.user_message());
    samples.push(format_config_save_error(&ConfigError::ConfigDirUnavailable));
    samples.push(format_config_save_error(&ConfigError::Io {
        path: PathBuf::from("config.toml"),
        source: std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied"),
    }));

    for outcome in [
        classify_windows_apply(true, true, true),
        classify_windows_apply(true, true, false),
        classify_windows_apply(false, false, false),
        classify_windows_apply(true, false, false),
        classify_macos_apply(true, Some(true), true),
        classify_macos_apply(true, None, true),
        classify_macos_apply(false, None, true),
        classify_macos_apply(false, None, false),
        classify_linux_apply(true, true),
        classify_linux_apply(false, false),
    ] {
        samples.push(outcome.message().to_owned());
    }

    for label in &samples {
        let lower = label.to_ascii_lowercase();
        for banned in forbidden {
            assert!(
                !lower.contains(banned),
                "user-facing label '{label}' leaked forbidden technical jargon '{banned}'"
            );
        }
    }
}
