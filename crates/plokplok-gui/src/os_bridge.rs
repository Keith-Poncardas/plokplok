//! Pure-Rust persistence and native OS screensaver integration bridge for `plokplok-gui`.
//!
//! Keeps `plokplok-gui` 100% safe (`#![forbid(unsafe_code)]`) by delegating atomic `config.toml`
//! persistence to `plokplok-core` and platform screensaver APIs to `plokplok-screensaver`, while
//! exposing a testable [`SystemBridge`] trait and deterministic cross-platform outcome classifiers.

use plokplok_core::{AppConfig, ConfigError, ConfigLoadOutcome, load_config, save_config};

use crate::state::{NoticeKind, OsScreensaverBadge};

/// Plain-language feedback strings centralized for deterministic testing and zero-jargon audits.
pub mod feedback {
    pub const SAVE_ERR_DIR_UNAVAILABLE: &str =
        "Could not find your settings folder. Check your account permissions and try again.";
    pub const SAVE_ERR_SERIALIZE: &str =
        "Could not prepare your settings for saving. Please try again.";
    pub const SAVE_ERR_IO: &str =
        "Could not save your settings. Check folder permissions and try again.";

    pub const WIN_APPLIED: &str = "Saved and applied to Windows Screen Saver.";
    pub const WIN_NEEDS_INSTALL: &str =
        "Settings saved. Install PlokPlok to activate it in Windows Screen Saver.";
    pub const WIN_NEEDS_CONFIRM: &str =
        "Settings saved. Open OS Settings to confirm PlokPlok as your screensaver.";
    pub const WIN_REGISTER_FAILED: &str = "Settings saved, but Windows Screen Saver could not be updated. Open OS Settings to choose PlokPlok.";
    pub const WIN_OPEN_SETTINGS_FAILED: &str = "Could not open Windows Screen Saver settings.";

    pub const MAC_APPLIED: &str = "Saved and active in macOS Screen Saver.";
    pub const MAC_NEEDS_SELECTION: &str =
        "Settings saved. Open OS Settings to choose PlokPlok as your screensaver.";
    pub const MAC_NEEDS_INSTALL: &str =
        "Settings saved. Install PlokPlok to enable it in macOS Screen Saver.";
    pub const MAC_INSTALL_FAILED: &str = "Settings saved, but the macOS screensaver could not be installed. Reinstall PlokPlok to enable it.";
    pub const MAC_OPEN_SETTINGS_FAILED: &str = "Could not open System Settings for Screen Saver.";

    pub const LINUX_APPLIED: &str = "Saved and configured to start when idle.";
    pub const LINUX_APPLY_FAILED: &str =
        "Settings saved, but automatic idle setup could not be updated.";
    pub const LINUX_SETTINGS_GUIDANCE: &str =
        "Adjust idle timing in your desktop Power or Screen Lock settings.";

    pub const UNSUPPORTED_SAVED: &str =
        "Settings saved. Configure screensaver activation in your system settings.";
    pub const UNSUPPORTED_OPEN_SETTINGS: &str = "Could not open your system screensaver settings.";

    /// All static plain-language feedback messages for automated zero-jargon verification.
    pub const ALL_FEEDBACK_MESSAGES: &[&str] = &[
        SAVE_ERR_DIR_UNAVAILABLE,
        SAVE_ERR_SERIALIZE,
        SAVE_ERR_IO,
        WIN_APPLIED,
        WIN_NEEDS_INSTALL,
        WIN_NEEDS_CONFIRM,
        WIN_REGISTER_FAILED,
        WIN_OPEN_SETTINGS_FAILED,
        MAC_APPLIED,
        MAC_NEEDS_SELECTION,
        MAC_NEEDS_INSTALL,
        MAC_INSTALL_FAILED,
        MAC_OPEN_SETTINGS_FAILED,
        LINUX_APPLIED,
        LINUX_APPLY_FAILED,
        LINUX_SETTINGS_GUIDANCE,
        UNSUPPORTED_SAVED,
        UNSUPPORTED_OPEN_SETTINGS,
    ];
}

/// Outcome of Stage 2 (native OS screensaver registration / activation) after config save succeeds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OsApplyOutcome {
    /// Settings saved and OS screensaver confirmed active.
    Applied {
        badge: OsScreensaverBadge,
        message: String,
    },
    /// Settings saved cleanly, but a user step or full installation is needed in OS settings.
    NeedsUserAction {
        badge: OsScreensaverBadge,
        kind: NoticeKind,
        message: String,
    },
    /// Settings saved cleanly, but automated OS registration encountered an error.
    Failed {
        badge: OsScreensaverBadge,
        message: String,
    },
}

impl OsApplyOutcome {
    /// Returns the refreshed OS screensaver status pill badge.
    pub const fn badge(&self) -> OsScreensaverBadge {
        match self {
            Self::Applied { badge, .. }
            | Self::NeedsUserAction { badge, .. }
            | Self::Failed { badge, .. } => *badge,
        }
    }

    /// Returns the semantic notice tone matching this outcome.
    pub const fn notice_kind(&self) -> NoticeKind {
        match self {
            Self::Applied { .. } => NoticeKind::Success,
            Self::NeedsUserAction { kind, .. } => *kind,
            Self::Failed { .. } => NoticeKind::Warning,
        }
    }

    /// Returns the plain-language user feedback message.
    pub fn message(&self) -> &str {
        match self {
            Self::Applied { message, .. }
            | Self::NeedsUserAction { message, .. }
            | Self::Failed { message, .. } => message,
        }
    }
}

/// Complete outcome of the two-stage `Save & Apply` pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveAndApplyOutcome {
    /// Stage 1 atomic persistence failed; disk state unchanged and draft edits preserved.
    SaveFailed { message: String },
    /// Stage 1 persisted `applied_config` atomically; Stage 2 produced `os_outcome`.
    Saved {
        applied_config: AppConfig,
        os_outcome: OsApplyOutcome,
    },
}

/// Outcome of clicking the footer `Open OS Settings` utility action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenOsSettingsOutcome {
    /// `Ok(None)` = settings opened silently; `Ok(Some(msg))` = plain-language info guidance;
    /// `Err(msg)` = plain-language error notice.
    pub result: Result<Option<String>, String>,
    /// Freshly queried OS screensaver badge.
    pub refreshed_status: OsScreensaverBadge,
}

/// Injectable persistence and OS screensaver integration boundary.
pub trait SystemBridge {
    /// Loads existing user configuration without mutating disk state.
    fn load_config(&self) -> ConfigLoadOutcome;

    /// Sanitizes and atomically persists `config`, mapping errors to plain-language text.
    fn save_config(&self, config: &AppConfig) -> Result<(), String>;

    /// Queries current OS screensaver activation status (read-only).
    fn query_os_status(&self) -> OsScreensaverBadge;

    /// Applies/registers PlokPlok with the host OS screensaver subsystem after config persistence.
    fn apply_os_screensaver(&self, config: &AppConfig) -> OsApplyOutcome;

    /// Opens the host OS Screen Saver settings panel and returns refreshed status.
    fn open_os_settings(&self) -> OpenOsSettingsOutcome;
}

/// Maps a low-level [`ConfigError`] into plain user-facing language with zero technical jargon.
pub fn format_config_save_error(err: &ConfigError) -> String {
    match err {
        ConfigError::ConfigDirUnavailable => feedback::SAVE_ERR_DIR_UNAVAILABLE.to_owned(),
        ConfigError::Serialize(_) => feedback::SAVE_ERR_SERIALIZE.to_owned(),
        ConfigError::Io { .. } => feedback::SAVE_ERR_IO.to_owned(),
    }
}

/// Executes the deterministic two-stage `Save & Apply` pipeline against any [`SystemBridge`].
///
/// Stage 2 (`apply_os_screensaver`) is skipped if Stage 1 (`save_config`) fails.
pub fn execute_save_and_apply(
    bridge: &dyn SystemBridge,
    config: &AppConfig,
) -> SaveAndApplyOutcome {
    let sanitized = config.clone().sanitized();
    if let Err(message) = bridge.save_config(&sanitized) {
        return SaveAndApplyOutcome::SaveFailed { message };
    }

    let os_outcome = bridge.apply_os_screensaver(&sanitized);
    SaveAndApplyOutcome::Saved {
        applied_config: sanitized,
        os_outcome,
    }
}

/// Classifies Windows screensaver apply results into a deterministic [`OsApplyOutcome`].
pub fn classify_windows_apply(
    scr_found: bool,
    register_ok: bool,
    status_active: bool,
) -> OsApplyOutcome {
    let badge = if status_active {
        OsScreensaverBadge::Active
    } else {
        OsScreensaverBadge::NotSet
    };

    if !scr_found {
        return OsApplyOutcome::NeedsUserAction {
            badge,
            kind: NoticeKind::Warning,
            message: feedback::WIN_NEEDS_INSTALL.to_owned(),
        };
    }

    if !register_ok {
        return OsApplyOutcome::Failed {
            badge,
            message: feedback::WIN_REGISTER_FAILED.to_owned(),
        };
    }

    if status_active {
        OsApplyOutcome::Applied {
            badge: OsScreensaverBadge::Active,
            message: feedback::WIN_APPLIED.to_owned(),
        }
    } else {
        OsApplyOutcome::NeedsUserAction {
            badge: OsScreensaverBadge::NotSet,
            kind: NoticeKind::Info,
            message: feedback::WIN_NEEDS_CONFIRM.to_owned(),
        }
    }
}

/// Classifies macOS screensaver apply results into a deterministic [`OsApplyOutcome`].
pub fn classify_macos_apply(
    installed: bool,
    is_active: Option<bool>,
    install_attempted_ok: bool,
) -> OsApplyOutcome {
    if is_active == Some(true) {
        return OsApplyOutcome::Applied {
            badge: OsScreensaverBadge::Active,
            message: feedback::MAC_APPLIED.to_owned(),
        };
    }

    if installed {
        return OsApplyOutcome::NeedsUserAction {
            badge: OsScreensaverBadge::NotSet,
            kind: NoticeKind::Info,
            message: feedback::MAC_NEEDS_SELECTION.to_owned(),
        };
    }

    if !install_attempted_ok {
        OsApplyOutcome::Failed {
            badge: OsScreensaverBadge::NotSet,
            message: feedback::MAC_INSTALL_FAILED.to_owned(),
        }
    } else {
        OsApplyOutcome::NeedsUserAction {
            badge: OsScreensaverBadge::NotSet,
            kind: NoticeKind::Warning,
            message: feedback::MAC_NEEDS_INSTALL.to_owned(),
        }
    }
}

/// Classifies Linux XDG desktop + idle autostart apply results into a deterministic [`OsApplyOutcome`].
pub fn classify_linux_apply(desktop_ok: bool, autostart_ok: bool) -> OsApplyOutcome {
    if desktop_ok && autostart_ok {
        OsApplyOutcome::Applied {
            badge: OsScreensaverBadge::Active,
            message: feedback::LINUX_APPLIED.to_owned(),
        }
    } else {
        OsApplyOutcome::Failed {
            badge: OsScreensaverBadge::NotSet,
            message: feedback::LINUX_APPLY_FAILED.to_owned(),
        }
    }
}

/// Production [`SystemBridge`] wired to `plokplok-core` and native `plokplok-screensaver` OS APIs.
#[derive(Debug, Default, Clone, Copy)]
pub struct NativeSystemBridge;

impl SystemBridge for NativeSystemBridge {
    fn load_config(&self) -> ConfigLoadOutcome {
        load_config()
    }

    fn save_config(&self, config: &AppConfig) -> Result<(), String> {
        save_config(config)
            .map(|_| ())
            .map_err(|err| format_config_save_error(&err))
    }

    fn query_os_status(&self) -> OsScreensaverBadge {
        native_platform::query_os_status()
    }

    fn apply_os_screensaver(&self, config: &AppConfig) -> OsApplyOutcome {
        let _ = config;
        native_platform::apply_os_screensaver()
    }

    fn open_os_settings(&self) -> OpenOsSettingsOutcome {
        native_platform::open_os_settings()
    }
}

#[cfg(windows)]
mod native_platform {
    use plokplok_screensaver::{
        open_windows_screensaver_settings, query_windows_screensaver_status,
        register_windows_screensaver, resolve_installed_scr_path,
    };

    use super::{OpenOsSettingsOutcome, OsApplyOutcome, classify_windows_apply, feedback};
    use crate::state::OsScreensaverBadge;

    pub(super) fn query_os_status() -> OsScreensaverBadge {
        if query_windows_screensaver_status().is_ok_and(|status| status.is_plokplok_active) {
            OsScreensaverBadge::Active
        } else {
            OsScreensaverBadge::NotSet
        }
    }

    pub(super) fn apply_os_screensaver() -> OsApplyOutcome {
        match resolve_installed_scr_path() {
            Some(scr_path) => {
                let register_ok = register_windows_screensaver(&scr_path).is_ok();
                let active = query_os_status() == OsScreensaverBadge::Active;
                classify_windows_apply(true, register_ok, active)
            }
            None => {
                let active = query_os_status() == OsScreensaverBadge::Active;
                classify_windows_apply(false, false, active)
            }
        }
    }

    pub(super) fn open_os_settings() -> OpenOsSettingsOutcome {
        let result = open_windows_screensaver_settings()
            .map(|()| None)
            .map_err(|_| feedback::WIN_OPEN_SETTINGS_FAILED.to_owned());
        OpenOsSettingsOutcome {
            result,
            refreshed_status: query_os_status(),
        }
    }
}

#[cfg(target_os = "macos")]
mod native_platform {
    use plokplok_screensaver::{
        install_macos_saver_bundle, open_macos_screensaver_settings,
        query_macos_screensaver_status, resolve_macos_saver_source_candidates,
        validate_saver_bundle_dir,
    };

    use super::{OpenOsSettingsOutcome, OsApplyOutcome, classify_macos_apply, feedback};
    use crate::state::OsScreensaverBadge;

    pub(super) fn query_os_status() -> OsScreensaverBadge {
        if query_macos_screensaver_status().is_ok_and(|status| status.is_active == Some(true)) {
            OsScreensaverBadge::Active
        } else {
            OsScreensaverBadge::NotSet
        }
    }

    pub(super) fn apply_os_screensaver() -> OsApplyOutcome {
        let initial = query_macos_screensaver_status().ok();
        let mut install_attempted_ok = true;

        if !initial.as_ref().is_some_and(|s| s.is_installed) {
            if let Ok(current_exe) = std::env::current_exe() {
                let source = resolve_macos_saver_source_candidates(&current_exe)
                    .into_iter()
                    .find(|candidate| validate_saver_bundle_dir(candidate).is_ok());

                if let Some(bundle_src) = source {
                    install_attempted_ok = install_macos_saver_bundle(&bundle_src).is_ok();
                }
            }
        }

        let refreshed = query_macos_screensaver_status().ok();
        let installed = refreshed.as_ref().is_some_and(|s| s.is_installed);
        let is_active = refreshed.and_then(|s| s.is_active);
        classify_macos_apply(installed, is_active, install_attempted_ok)
    }

    pub(super) fn open_os_settings() -> OpenOsSettingsOutcome {
        let result = open_macos_screensaver_settings()
            .map(|()| None)
            .map_err(|_| feedback::MAC_OPEN_SETTINGS_FAILED.to_owned());
        OpenOsSettingsOutcome {
            result,
            refreshed_status: query_os_status(),
        }
    }
}

#[cfg(target_os = "linux")]
mod native_platform {
    use std::path::PathBuf;
    use std::process::Command;

    use plokplok_screensaver::{
        DEFAULT_LINUX_IDLE_TIMEOUT_SECS, install_autostart_idle_in, install_desktop_entry_in,
        query_linux_integration_status, resolve_linux_xdg_paths,
    };

    use super::{OpenOsSettingsOutcome, OsApplyOutcome, classify_linux_apply, feedback};
    use crate::launcher::resolve_screensaver_executable_candidates_for;
    use crate::state::OsScreensaverBadge;

    const LINUX_SETTINGS_CANDIDATES: &[(&str, &[&str])] = &[
        ("gnome-control-center", &["screen"]),
        ("systemsettings", &["kcm_screenlocker"]),
        ("xfce4-screensaver-preferences", &[]),
        ("xscreensaver-settings", &[]),
    ];

    pub(super) fn query_os_status() -> OsScreensaverBadge {
        if query_linux_integration_status()
            .is_ok_and(|s| s.desktop_entry_installed && s.autostart_entry_installed)
        {
            OsScreensaverBadge::Active
        } else {
            OsScreensaverBadge::NotSet
        }
    }

    pub(super) fn apply_os_screensaver() -> OsApplyOutcome {
        let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
            return classify_linux_apply(false, false);
        };
        let xdg_config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
        let xdg_data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
        let paths = resolve_linux_xdg_paths(&home, xdg_config.as_deref(), xdg_data.as_deref());

        let current_exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("plokplok"));
        let gui_exec = current_exe.to_string_lossy().into_owned();
        let screensaver_exec =
            resolve_screensaver_executable_candidates_for(false, &current_exe, None, None)
                .into_iter()
                .find(|p| p.is_file())
                .map_or_else(
                    || "plokplok-screensaver".to_owned(),
                    |p| p.to_string_lossy().into_owned(),
                );

        let backend = query_linux_integration_status()
            .map(|s| s.recommended_backend)
            .unwrap_or(plokplok_screensaver::LinuxIdleBackend::XdgAutostart);

        let desktop_ok = install_desktop_entry_in(&paths, &gui_exec).is_ok();
        let autostart_ok = install_autostart_idle_in(
            &paths,
            &screensaver_exec,
            DEFAULT_LINUX_IDLE_TIMEOUT_SECS,
            backend,
        )
        .is_ok();

        classify_linux_apply(desktop_ok, autostart_ok)
    }

    pub(super) fn open_os_settings() -> OpenOsSettingsOutcome {
        for (binary, args) in LINUX_SETTINGS_CANDIDATES {
            if Command::new(binary).args(*args).spawn().is_ok() {
                return OpenOsSettingsOutcome {
                    result: Ok(None),
                    refreshed_status: query_os_status(),
                };
            }
        }

        OpenOsSettingsOutcome {
            result: Ok(Some(feedback::LINUX_SETTINGS_GUIDANCE.to_owned())),
            refreshed_status: query_os_status(),
        }
    }
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
mod native_platform {
    use super::{OpenOsSettingsOutcome, OsApplyOutcome, feedback};
    use crate::state::{NoticeKind, OsScreensaverBadge};

    pub(super) fn query_os_status() -> OsScreensaverBadge {
        OsScreensaverBadge::NotSet
    }

    pub(super) fn apply_os_screensaver() -> OsApplyOutcome {
        OsApplyOutcome::NeedsUserAction {
            badge: OsScreensaverBadge::NotSet,
            kind: NoticeKind::Info,
            message: feedback::UNSUPPORTED_SAVED.to_owned(),
        }
    }

    pub(super) fn open_os_settings() -> OpenOsSettingsOutcome {
        OpenOsSettingsOutcome {
            result: Err(feedback::UNSUPPORTED_OPEN_SETTINGS.to_owned()),
            refreshed_status: OsScreensaverBadge::NotSet,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use plokplok_core::{ConfigLoadStatus, SkinId};

    use super::*;

    struct StubBridge {
        fail_save: bool,
        apply_calls: Cell<usize>,
        apply_outcome: OsApplyOutcome,
    }

    impl SystemBridge for StubBridge {
        fn load_config(&self) -> ConfigLoadOutcome {
            ConfigLoadOutcome {
                config: AppConfig::default(),
                path: None,
                status: ConfigLoadStatus::MissingUsingDefault,
                warnings: Vec::new(),
            }
        }

        fn save_config(&self, _config: &AppConfig) -> Result<(), String> {
            if self.fail_save {
                Err(feedback::SAVE_ERR_IO.to_owned())
            } else {
                Ok(())
            }
        }

        fn query_os_status(&self) -> OsScreensaverBadge {
            self.apply_outcome.badge()
        }

        fn apply_os_screensaver(&self, _config: &AppConfig) -> OsApplyOutcome {
            self.apply_calls.set(self.apply_calls.get() + 1);
            self.apply_outcome.clone()
        }

        fn open_os_settings(&self) -> OpenOsSettingsOutcome {
            OpenOsSettingsOutcome {
                result: Ok(None),
                refreshed_status: OsScreensaverBadge::NotSet,
            }
        }
    }

    #[test]
    fn stage_one_failure_skips_stage_two_os_apply() {
        let bridge = StubBridge {
            fail_save: true,
            apply_calls: Cell::new(0),
            apply_outcome: OsApplyOutcome::Applied {
                badge: OsScreensaverBadge::Active,
                message: feedback::WIN_APPLIED.to_owned(),
            },
        };

        let outcome = execute_save_and_apply(&bridge, &AppConfig::default());
        assert_eq!(
            outcome,
            SaveAndApplyOutcome::SaveFailed {
                message: feedback::SAVE_ERR_IO.to_owned()
            }
        );
        assert_eq!(bridge.apply_calls.get(), 0);
    }

    #[test]
    fn stage_one_sanitizes_before_saving_and_runs_stage_two() {
        let bridge = StubBridge {
            fail_save: false,
            apply_calls: Cell::new(0),
            apply_outcome: OsApplyOutcome::Applied {
                badge: OsScreensaverBadge::Active,
                message: feedback::WIN_APPLIED.to_owned(),
            },
        };

        let raw = AppConfig {
            skin_id: SkinId::WarmPaper,
            scale: 250,
            brightness: 5,
            ..AppConfig::default()
        };

        let outcome = execute_save_and_apply(&bridge, &raw);
        assert_eq!(bridge.apply_calls.get(), 1);
        let SaveAndApplyOutcome::Saved {
            applied_config,
            os_outcome,
        } = outcome
        else {
            panic!("expected SaveAndApplyOutcome::Saved");
        };
        assert_eq!(applied_config.scale, 125);
        assert_eq!(applied_config.brightness, 20);
        assert_eq!(os_outcome.badge(), OsScreensaverBadge::Active);
        assert_eq!(os_outcome.notice_kind(), NoticeKind::Success);
    }

    #[test]
    fn cross_platform_classifiers_cover_all_success_warning_and_failure_states() {
        // Windows
        let win_ok = classify_windows_apply(true, true, true);
        assert_eq!(win_ok.badge(), OsScreensaverBadge::Active);
        assert_eq!(win_ok.notice_kind(), NoticeKind::Success);

        let win_confirm = classify_windows_apply(true, true, false);
        assert_eq!(win_confirm.badge(), OsScreensaverBadge::NotSet);
        assert_eq!(win_confirm.notice_kind(), NoticeKind::Info);

        let win_missing = classify_windows_apply(false, false, false);
        assert_eq!(win_missing.badge(), OsScreensaverBadge::NotSet);
        assert_eq!(win_missing.notice_kind(), NoticeKind::Warning);

        let win_fail = classify_windows_apply(true, false, false);
        assert_eq!(win_fail.badge(), OsScreensaverBadge::NotSet);
        assert_eq!(win_fail.notice_kind(), NoticeKind::Warning);

        // macOS
        let mac_active = classify_macos_apply(true, Some(true), true);
        assert_eq!(mac_active.badge(), OsScreensaverBadge::Active);
        assert_eq!(mac_active.notice_kind(), NoticeKind::Success);

        let mac_select = classify_macos_apply(true, None, true);
        assert_eq!(mac_select.badge(), OsScreensaverBadge::NotSet);
        assert_eq!(mac_select.notice_kind(), NoticeKind::Info);

        let mac_missing = classify_macos_apply(false, None, true);
        assert_eq!(mac_missing.badge(), OsScreensaverBadge::NotSet);
        assert_eq!(mac_missing.notice_kind(), NoticeKind::Warning);

        let mac_fail = classify_macos_apply(false, None, false);
        assert_eq!(mac_fail.badge(), OsScreensaverBadge::NotSet);
        assert_eq!(mac_fail.notice_kind(), NoticeKind::Warning);

        // Linux
        let linux_ok = classify_linux_apply(true, true);
        assert_eq!(linux_ok.badge(), OsScreensaverBadge::Active);
        assert_eq!(linux_ok.notice_kind(), NoticeKind::Success);

        let linux_fail = classify_linux_apply(true, false);
        assert_eq!(linux_fail.badge(), OsScreensaverBadge::NotSet);
        assert_eq!(linux_fail.notice_kind(), NoticeKind::Warning);
    }

    #[test]
    fn config_error_formatting_is_plain_language() {
        assert_eq!(
            format_config_save_error(&ConfigError::ConfigDirUnavailable),
            feedback::SAVE_ERR_DIR_UNAVAILABLE
        );
        let io_err = ConfigError::Io {
            path: std::path::PathBuf::from("C:/secret/config.toml"),
            source: std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied"),
        };
        let formatted = format_config_save_error(&io_err);
        assert_eq!(formatted, feedback::SAVE_ERR_IO);
        assert!(!formatted.contains("config.toml"));
    }
}
