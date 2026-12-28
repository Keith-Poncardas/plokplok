//! Pure, headless-testable state reducer, dirty detection, layout labels, and shortcut mapping.

use plokplok_core::{
    ALL_SKIN_IDS, AppConfig, ConfigLoadOutcome, ConfigLoadStatus, MonitorMode, SkinId, TimeFormat,
    TransitionMode,
};

use crate::os_bridge::{
    NativeSystemBridge, OpenOsSettingsOutcome, SaveAndApplyOutcome, SystemBridge,
};

/// Default management window width in logical pixels (`docs/design/tokens.json`).
pub const WINDOW_DEFAULT_WIDTH: f32 = 700.0;

/// Default management window height in logical pixels (`docs/design/tokens.json`).
pub const WINDOW_DEFAULT_HEIGHT: f32 = 470.0;

/// Minimum management window width in logical pixels (`docs/design/tokens.json`).
pub const WINDOW_MIN_WIDTH: f32 = 620.0;

/// Minimum management window height in logical pixels (`docs/design/tokens.json`).
pub const WINDOW_MIN_HEIGHT: f32 = 440.0;

/// Maximum management window width in logical pixels (locked to compact default size).
pub const WINDOW_MAX_WIDTH: f32 = WINDOW_DEFAULT_WIDTH;

/// Maximum management window height in logical pixels (locked to compact default size).
pub const WINDOW_MAX_HEIGHT: f32 = WINDOW_DEFAULT_HEIGHT;

/// Window title displayed by the OS chrome and taskbar.
pub const WINDOW_TITLE: &str = "PlokPlok";

/// Number of columns in the compact `3 × 2` skin picker grid.
pub const SKIN_GRID_COLUMNS: usize = 3;

/// Active UI theme mode for the management window (independent of the selected clock skin).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UiThemeMode {
    #[default]
    Dark,
    Light,
}

impl UiThemeMode {
    /// Toggles between Dark and Light modes.
    pub const fn toggled(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }

    /// Plain-language button caption showing the target mode or active mode cleanly.
    pub const fn toggle_label(self) -> &'static str {
        match self {
            Self::Dark => "Light",
            Self::Light => "Dark",
        }
    }
}

/// High-level OS screensaver activation status displayed in the header pill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OsScreensaverBadge {
    Active,
    #[default]
    NotSet,
}

impl OsScreensaverBadge {
    /// Plain-language pill caption.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::NotSet => "Not Set",
        }
    }
}

/// Semantic tone for inline status notices inside the management window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Success,
    Info,
    Warning,
    Error,
}

/// Concise plain-language inline notice rendered cleanly without jarring popups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineNotice {
    pub kind: NoticeKind,
    pub text: String,
}

/// Cardinal directions for keyboard arrow navigation across the `3 × 2` skin picker grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinNavDirection {
    Left,
    Right,
    Up,
    Down,
}

/// All interactive messages processed by [`AppState::apply`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    SelectSkin(SkinId),
    NavigateSkin(SkinNavDirection),
    SetTimeFormat(TimeFormat),
    ToggleSeconds(bool),
    ToggleDate(bool),
    SetScale(u8),
    SetBrightness(u8),
    SetTransitionMode(TransitionMode),
    SetMonitorMode(MonitorMode),
    ToggleOledPixelShift(bool),
    ToggleUiTheme,
    TickPreview,
    LaunchFullscreenPreview,
    FullscreenPreviewFinished(Result<(), String>),
    ResetChanges,
    SaveAndApply,
    SaveAndApplyFinished(SaveAndApplyOutcome),
    OpenOsSettings,
    OpenOsSettingsFinished(OpenOsSettingsOutcome),
    RefreshOsStatus,
    OsStatusRefreshed(OsScreensaverBadge),
    DismissNotice,
}

/// Side effect requested by [`AppState::apply`] for the `iced` shell to execute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateEffect {
    None,
    RefreshPreview,
    LaunchFullscreenPreview(AppConfig),
    SaveAndApplyRequested(AppConfig),
    OpenOsSettingsRequested,
    RefreshOsStatus,
}

/// Plain-language UI labels shared by the `iced` view tree and automated copy audits.
pub mod copy {
    pub const APP_TITLE: &str = "PlokPlok";
    pub const FULLSCREEN_PREVIEW: &str = "Fullscreen Preview";
    pub const PREVIEWING: &str = "Previewing...";
    pub const CLOCK_STYLE_SECTION: &str = "Clock Style";
    pub const TIME_DISPLAY_SECTION: &str = "Time & Display";
    pub const APPEARANCE_SECTION: &str = "Appearance";
    pub const DISPLAYS_SECTION: &str = "Displays & Screen Care";
    pub const TIME_FORMAT: &str = "Time Format";
    pub const HOUR_12: &str = "12-Hour";
    pub const HOUR_24: &str = "24-Hour";
    pub const SHOW_SECONDS: &str = "Show Seconds";
    pub const SHOW_DATE: &str = "Show Date";
    pub const CLOCK_SIZE: &str = "Clock Size";
    pub const BRIGHTNESS: &str = "Brightness";
    pub const TRANSITION: &str = "Transition";
    pub const TRANSITION_FLIP: &str = "Flip";
    pub const TRANSITION_FADE: &str = "Fade";
    pub const TRANSITION_INSTANT: &str = "Instant";
    pub const MONITORS: &str = "Monitors";
    pub const MONITORS_ALL: &str = "All Displays";
    pub const MONITORS_PRIMARY: &str = "Primary Only";
    pub const OLED_PIXEL_SHIFT: &str = "OLED Pixel Shift";
    pub const UNSAVED_CHANGES: &str = "Unsaved changes";
    pub const RESET: &str = "Reset";
    pub const OPEN_OS_SETTINGS: &str = "Open OS Settings";
    pub const SAVE_AND_APPLY: &str = "Save & Apply";
    pub const SAVING: &str = "Saving...";
    pub const DISMISS: &str = "Dismiss";
    pub const STARTUP_LOAD_WARNING: &str =
        "Saved settings could not be read, so default settings are shown.";

    /// Returns all static visible UI strings for automated jargon auditing.
    pub const ALL_STATIC_LABELS: &[&str] = &[
        APP_TITLE,
        FULLSCREEN_PREVIEW,
        PREVIEWING,
        CLOCK_STYLE_SECTION,
        TIME_DISPLAY_SECTION,
        APPEARANCE_SECTION,
        DISPLAYS_SECTION,
        TIME_FORMAT,
        HOUR_12,
        HOUR_24,
        SHOW_SECONDS,
        SHOW_DATE,
        CLOCK_SIZE,
        BRIGHTNESS,
        TRANSITION,
        TRANSITION_FLIP,
        TRANSITION_FADE,
        TRANSITION_INSTANT,
        MONITORS,
        MONITORS_ALL,
        MONITORS_PRIMARY,
        OLED_PIXEL_SHIFT,
        UNSAVED_CHANGES,
        RESET,
        OPEN_OS_SETTINGS,
        SAVE_AND_APPLY,
        SAVING,
        DISMISS,
        STARTUP_LOAD_WARNING,
    ];
}

/// Concise single-line card caption for the `3 × 2` skin picker grid (fits cleanly at `620px`).
pub const fn skin_card_label(id: SkinId) -> &'static str {
    match id {
        SkinId::ClassicDark => "Classic Dark",
        SkinId::LightEdition => "Light Edition",
        SkinId::MidnightOled => "Midnight OLED",
        SkinId::WarmPaper => "Warm Paper",
        SkinId::RetroAmber => "Retro Amber",
        SkinId::SwissAnalog => "Swiss Analog",
    }
}

/// Full canonical skin name from `plokplok_core::SkinMetadata`.
pub const fn skin_full_name(id: SkinId) -> &'static str {
    id.metadata().display_name
}

/// Pure keyboard shortcut mapper translating normalized key names and modifiers into [`Message`].
///
/// Supported shortcuts:
/// - `Ctrl+S` / `Cmd+S` → [`Message::SaveAndApply`]
/// - `P`, `Space`, or `F11` (no command/ctrl/alt modifier) → [`Message::LaunchFullscreenPreview`]
/// - `Escape` → [`Message::DismissNotice`]
/// - `ArrowLeft` / `ArrowRight` / `ArrowUp` / `ArrowDown` (no modifiers) → [`Message::NavigateSkin`]
pub fn map_keyboard_shortcut(key_name: &str, ctrl_or_cmd: bool, alt: bool) -> Option<Message> {
    if alt {
        return None;
    }

    if !ctrl_or_cmd && key_name == " " {
        return Some(Message::LaunchFullscreenPreview);
    }

    let normalized = key_name.trim().to_ascii_lowercase();

    if ctrl_or_cmd {
        return match normalized.as_str() {
            "s" => Some(Message::SaveAndApply),
            _ => None,
        };
    }

    match normalized.as_str() {
        "p" | "space" | "f11" => Some(Message::LaunchFullscreenPreview),
        "escape" | "esc" => Some(Message::DismissNotice),
        "arrowleft" | "left" => Some(Message::NavigateSkin(SkinNavDirection::Left)),
        "arrowright" | "right" => Some(Message::NavigateSkin(SkinNavDirection::Right)),
        "arrowup" | "up" => Some(Message::NavigateSkin(SkinNavDirection::Up)),
        "arrowdown" | "down" => Some(Message::NavigateSkin(SkinNavDirection::Down)),
        _ => None,
    }
}

/// Steps from `current` inside the `3 × 2` canonical skin grid without out-of-bounds panics.
pub fn navigate_skin_grid(current: SkinId, direction: SkinNavDirection) -> SkinId {
    let total = ALL_SKIN_IDS.len();
    let idx = ALL_SKIN_IDS
        .iter()
        .position(|id| *id == current)
        .unwrap_or(0);
    let cols = SKIN_GRID_COLUMNS;
    let rows = total.div_ceil(cols);
    let row = idx / cols;
    let col = idx % cols;

    let next_idx = match direction {
        SkinNavDirection::Left => (idx + total - 1) % total,
        SkinNavDirection::Right => (idx + 1) % total,
        SkinNavDirection::Up => {
            let next_row = (row + rows - 1) % rows;
            (next_row * cols + col).min(total - 1)
        }
        SkinNavDirection::Down => {
            let next_row = (row + 1) % rows;
            (next_row * cols + col).min(total - 1)
        }
    };

    ALL_SKIN_IDS[next_idx]
}

/// Complete headless-testable state of the PlokPlok management GUI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppState {
    pub saved_config: AppConfig,
    pub draft_config: AppConfig,
    pub theme_mode: UiThemeMode,
    pub os_status: OsScreensaverBadge,
    pub preview_running: bool,
    pub is_saving: bool,
    pub notice: Option<InlineNotice>,
}

impl AppState {
    /// Constructs state from an explicit initial persisted baseline (sanitized automatically).
    pub fn from_config(config: AppConfig) -> Self {
        let sanitized = config.sanitized();
        Self {
            saved_config: sanitized.clone(),
            draft_config: sanitized,
            theme_mode: UiThemeMode::Dark,
            os_status: OsScreensaverBadge::NotSet,
            preview_running: false,
            is_saving: false,
            notice: None,
        }
    }

    /// Constructs startup state from a `plokplok-core` load outcome and live OS screensaver badge.
    pub fn from_load_outcome(outcome: ConfigLoadOutcome, os_status: OsScreensaverBadge) -> Self {
        let sanitized = outcome.config.sanitized();
        let notice = matches!(
            outcome.status,
            ConfigLoadStatus::CorruptedFallback | ConfigLoadStatus::IoFallback
        )
        .then(|| InlineNotice {
            kind: NoticeKind::Warning,
            text: copy::STARTUP_LOAD_WARNING.to_owned(),
        });

        Self {
            saved_config: sanitized.clone(),
            draft_config: sanitized,
            theme_mode: UiThemeMode::Dark,
            os_status,
            preview_running: false,
            is_saving: false,
            notice,
        }
    }

    /// Loads initial configuration and live OS screensaver status via any [`SystemBridge`].
    pub fn load_with_bridge(bridge: &dyn SystemBridge) -> Self {
        let outcome = bridge.load_config();
        let os_status = bridge.query_os_status();
        Self::from_load_outcome(outcome, os_status)
    }

    /// Loads existing user configuration and live OS status via [`NativeSystemBridge`].
    pub fn load_initial() -> Self {
        Self::load_with_bridge(&NativeSystemBridge)
    }

    /// Returns `true` iff at least one setting in `draft_config` differs from `saved_config`.
    pub fn is_dirty(&self) -> bool {
        self.draft_config != self.saved_config
    }

    /// Returns `true` iff the `Save & Apply` primary CTA is currently enabled.
    pub fn can_save(&self) -> bool {
        self.is_dirty() && !self.is_saving
    }

    /// Returns `true` iff the `Reset` button is currently enabled.
    pub fn can_reset(&self) -> bool {
        self.is_dirty() && !self.is_saving
    }

    /// Applies `message` purely to state and returns any [`StateEffect`] for the UI runtime.
    pub fn apply(&mut self, message: Message) -> StateEffect {
        match message {
            Message::SelectSkin(skin_id) => {
                if self.draft_config.skin_id != skin_id {
                    self.draft_config.skin_id = skin_id;
                    self.notice = None;
                    StateEffect::RefreshPreview
                } else {
                    StateEffect::None
                }
            }
            Message::NavigateSkin(direction) => {
                let next = navigate_skin_grid(self.draft_config.skin_id, direction);
                self.apply(Message::SelectSkin(next))
            }
            Message::SetTimeFormat(fmt) => {
                if self.draft_config.time_format != fmt {
                    self.draft_config.time_format = fmt;
                    self.notice = None;
                    StateEffect::RefreshPreview
                } else {
                    StateEffect::None
                }
            }
            Message::ToggleSeconds(enabled) => {
                if self.draft_config.show_seconds != enabled {
                    self.draft_config.show_seconds = enabled;
                    self.notice = None;
                    StateEffect::RefreshPreview
                } else {
                    StateEffect::None
                }
            }
            Message::ToggleDate(enabled) => {
                if self.draft_config.show_date != enabled {
                    self.draft_config.show_date = enabled;
                    self.notice = None;
                    StateEffect::RefreshPreview
                } else {
                    StateEffect::None
                }
            }
            Message::SetScale(raw) => {
                let clamped = AppConfig {
                    scale: raw,
                    ..self.draft_config.clone()
                }
                .sanitized()
                .scale;
                if self.draft_config.scale != clamped {
                    self.draft_config.scale = clamped;
                    self.notice = None;
                    StateEffect::RefreshPreview
                } else {
                    StateEffect::None
                }
            }
            Message::SetBrightness(raw) => {
                let clamped = AppConfig {
                    brightness: raw,
                    ..self.draft_config.clone()
                }
                .sanitized()
                .brightness;
                if self.draft_config.brightness != clamped {
                    self.draft_config.brightness = clamped;
                    self.notice = None;
                    StateEffect::RefreshPreview
                } else {
                    StateEffect::None
                }
            }
            Message::SetTransitionMode(mode) => {
                if self.draft_config.transition_mode != mode {
                    self.draft_config.transition_mode = mode;
                    self.notice = None;
                    StateEffect::RefreshPreview
                } else {
                    StateEffect::None
                }
            }
            Message::SetMonitorMode(mode) => {
                if self.draft_config.monitor_mode != mode {
                    self.draft_config.monitor_mode = mode;
                    self.notice = None;
                    StateEffect::RefreshPreview
                } else {
                    StateEffect::None
                }
            }
            Message::ToggleOledPixelShift(enabled) => {
                if self.draft_config.oled_pixel_shift != enabled {
                    self.draft_config.oled_pixel_shift = enabled;
                    self.notice = None;
                    StateEffect::RefreshPreview
                } else {
                    StateEffect::None
                }
            }
            Message::ToggleUiTheme => {
                self.theme_mode = self.theme_mode.toggled();
                StateEffect::None
            }
            Message::TickPreview => StateEffect::None,
            Message::LaunchFullscreenPreview => {
                if self.preview_running {
                    return StateEffect::None;
                }
                self.preview_running = true;
                self.notice = None;
                StateEffect::LaunchFullscreenPreview(self.draft_config.clone().sanitized())
            }
            Message::FullscreenPreviewFinished(result) => {
                self.preview_running = false;
                if let Err(msg) = result {
                    self.notice = Some(InlineNotice {
                        kind: NoticeKind::Warning,
                        text: msg,
                    });
                }
                StateEffect::None
            }
            Message::ResetChanges => {
                if self.can_reset() {
                    self.draft_config = self.saved_config.clone();
                    self.notice = None;
                    StateEffect::RefreshPreview
                } else {
                    StateEffect::None
                }
            }
            Message::SaveAndApply => {
                if self.can_save() {
                    self.is_saving = true;
                    self.notice = None;
                    StateEffect::SaveAndApplyRequested(self.draft_config.clone().sanitized())
                } else {
                    StateEffect::None
                }
            }
            Message::SaveAndApplyFinished(outcome) => {
                self.is_saving = false;
                match outcome {
                    SaveAndApplyOutcome::SaveFailed { message } => {
                        self.notice = Some(InlineNotice {
                            kind: NoticeKind::Error,
                            text: message,
                        });
                    }
                    SaveAndApplyOutcome::Saved {
                        applied_config,
                        os_outcome,
                    } => {
                        self.saved_config = applied_config.sanitized();
                        self.os_status = os_outcome.badge();
                        self.notice = Some(InlineNotice {
                            kind: os_outcome.notice_kind(),
                            text: os_outcome.message().to_owned(),
                        });
                    }
                }
                StateEffect::None
            }
            Message::OpenOsSettings => StateEffect::OpenOsSettingsRequested,
            Message::OpenOsSettingsFinished(outcome) => {
                self.os_status = outcome.refreshed_status;
                match outcome.result {
                    Ok(None) => {}
                    Ok(Some(text)) => {
                        self.notice = Some(InlineNotice {
                            kind: NoticeKind::Info,
                            text,
                        });
                    }
                    Err(text) => {
                        self.notice = Some(InlineNotice {
                            kind: NoticeKind::Error,
                            text,
                        });
                    }
                }
                StateEffect::None
            }
            Message::RefreshOsStatus => StateEffect::RefreshOsStatus,
            Message::OsStatusRefreshed(badge) => {
                self.os_status = badge;
                StateEffect::None
            }
            Message::DismissNotice => {
                self.notice = None;
                StateEffect::None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirty_tracking_clamping_and_reset_work_purely() {
        let mut state = AppState::from_config(AppConfig::default());
        assert!(!state.is_dirty());

        assert_eq!(
            state.apply(Message::SetScale(200)),
            StateEffect::RefreshPreview
        );
        assert_eq!(state.draft_config.scale, 125);
        assert!(state.is_dirty());

        assert_eq!(
            state.apply(Message::SetBrightness(5)),
            StateEffect::RefreshPreview
        );
        assert_eq!(state.draft_config.brightness, 20);

        assert_eq!(
            state.apply(Message::ResetChanges),
            StateEffect::RefreshPreview
        );
        assert!(!state.is_dirty());
        assert_eq!(state.draft_config, state.saved_config);
    }

    #[test]
    fn concurrent_preview_guard_blocks_duplicate_launches() {
        let mut state = AppState::from_config(AppConfig::default());
        assert!(matches!(
            state.apply(Message::LaunchFullscreenPreview),
            StateEffect::LaunchFullscreenPreview(_)
        ));
        assert!(state.preview_running);
        assert_eq!(
            state.apply(Message::LaunchFullscreenPreview),
            StateEffect::None
        );

        assert_eq!(
            state.apply(Message::FullscreenPreviewFinished(Err(
                "Fullscreen preview couldn't start.".to_owned()
            ))),
            StateEffect::None
        );
        assert!(!state.preview_running);
        assert!(state.notice.is_some());
        assert_eq!(state.apply(Message::DismissNotice), StateEffect::None);
        assert!(state.notice.is_none());
    }

    #[test]
    fn keyboard_shortcuts_and_grid_navigation_cover_all_bindings() {
        assert_eq!(
            map_keyboard_shortcut("s", true, false),
            Some(Message::SaveAndApply)
        );
        assert_eq!(map_keyboard_shortcut("s", false, false), None);
        assert_eq!(
            map_keyboard_shortcut("p", false, false),
            Some(Message::LaunchFullscreenPreview)
        );
        assert_eq!(
            map_keyboard_shortcut(" ", false, false),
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
        assert_eq!(
            map_keyboard_shortcut("ArrowRight", false, false),
            Some(Message::NavigateSkin(SkinNavDirection::Right))
        );
        assert_eq!(map_keyboard_shortcut("p", false, true), None);

        assert_eq!(
            navigate_skin_grid(SkinId::ClassicDark, SkinNavDirection::Right),
            SkinId::LightEdition
        );
        assert_eq!(
            navigate_skin_grid(SkinId::ClassicDark, SkinNavDirection::Down),
            SkinId::WarmPaper
        );
        assert_eq!(
            navigate_skin_grid(SkinId::ClassicDark, SkinNavDirection::Left),
            SkinId::SwissAnalog
        );
        assert_eq!(
            navigate_skin_grid(SkinId::WarmPaper, SkinNavDirection::Up),
            SkinId::ClassicDark
        );
    }

    #[test]
    fn save_concurrency_guard_failure_preservation_and_concurrent_edit_handling() {
        use crate::os_bridge::OsApplyOutcome;

        let mut state = AppState::from_config(AppConfig::default());
        assert!(!state.can_save());
        assert!(!state.can_reset());

        // Changing and reverting back clears dirty state cleanly.
        state.apply(Message::ToggleDate(true));
        assert!(state.can_save());
        assert!(state.can_reset());
        state.apply(Message::ToggleDate(false));
        assert!(!state.is_dirty());
        assert!(!state.can_save());
        assert_eq!(state.apply(Message::SaveAndApply), StateEffect::None);

        // Begin Save & Apply: blocks duplicate clicks/shortcuts and Reset while saving.
        state.apply(Message::SelectSkin(SkinId::RetroAmber));
        let expected_in_flight = state.draft_config.clone();
        assert_eq!(
            state.apply(Message::SaveAndApply),
            StateEffect::SaveAndApplyRequested(expected_in_flight.clone())
        );
        assert!(state.is_saving);
        assert!(!state.can_save());
        assert!(!state.can_reset());
        assert_eq!(state.apply(Message::SaveAndApply), StateEffect::None);
        assert_eq!(state.apply(Message::ResetChanges), StateEffect::None);

        // Stage 1 failure preserves draft edits and leaves dirty state retryable.
        state.apply(Message::SaveAndApplyFinished(
            SaveAndApplyOutcome::SaveFailed {
                message: "Could not save your settings.".to_owned(),
            },
        ));
        assert!(!state.is_saving);
        assert!(state.is_dirty());
        assert!(state.can_save());
        assert_eq!(state.draft_config.skin_id, SkinId::RetroAmber);
        assert_eq!(state.saved_config.skin_id, SkinId::ClassicDark);
        assert_eq!(
            state.notice.as_ref().map(|n| n.kind),
            Some(NoticeKind::Error)
        );

        // Retry save, edit another control mid-flight, then finish: saved_config updates without
        // overwriting the newer draft edit, so dirty remains true for the newer edit.
        assert_eq!(
            state.apply(Message::SaveAndApply),
            StateEffect::SaveAndApplyRequested(expected_in_flight.clone())
        );
        state.apply(Message::ToggleSeconds(true));
        assert!(state.draft_config.show_seconds);

        state.apply(Message::SaveAndApplyFinished(SaveAndApplyOutcome::Saved {
            applied_config: expected_in_flight.clone(),
            os_outcome: OsApplyOutcome::Applied {
                badge: OsScreensaverBadge::Active,
                message: "Saved and applied to Windows Screen Saver.".to_owned(),
            },
        }));
        assert!(!state.is_saving);
        assert_eq!(state.saved_config, expected_in_flight);
        assert!(state.draft_config.show_seconds);
        assert!(state.is_dirty());
        assert_eq!(state.os_status, OsScreensaverBadge::Active);
        assert_eq!(
            state.notice.as_ref().map(|n| n.kind),
            Some(NoticeKind::Success)
        );
    }

    #[test]
    fn startup_load_outcome_surfaces_warning_only_on_corruption_or_io_fallback() {
        let missing = AppState::from_load_outcome(
            ConfigLoadOutcome {
                config: AppConfig::default(),
                path: None,
                status: ConfigLoadStatus::MissingUsingDefault,
                warnings: Vec::new(),
            },
            OsScreensaverBadge::NotSet,
        );
        assert!(missing.notice.is_none());
        assert!(!missing.is_dirty());

        let corrupted = AppState::from_load_outcome(
            ConfigLoadOutcome {
                config: AppConfig::default(),
                path: None,
                status: ConfigLoadStatus::CorruptedFallback,
                warnings: vec!["invalid syntax".to_owned()],
            },
            OsScreensaverBadge::Active,
        );
        assert_eq!(corrupted.os_status, OsScreensaverBadge::Active);
        assert!(!corrupted.is_dirty());
        assert_eq!(
            corrupted.notice,
            Some(InlineNotice {
                kind: NoticeKind::Warning,
                text: copy::STARTUP_LOAD_WARNING.to_owned(),
            })
        );
    }
}
