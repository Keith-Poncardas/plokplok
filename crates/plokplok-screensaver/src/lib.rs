//! Lightweight cross-platform screensaver runtime and OS integration for PlokPlok.

pub mod cli;
pub mod dismissal;
pub mod linux_os;
pub mod macos_os;
pub mod runtime;
pub mod scheduler;
pub mod windows_args;
pub mod windows_config;
pub mod windows_os;
pub mod windows_preview;

pub use cli::{
    CliAction, CliError, CliOverrides, CliRunOptions, LinuxSnippetTarget, help_text,
    parse_cli_args, parse_cli_args_with_program, resolve_run_config,
};
pub use dismissal::{
    DEFAULT_JITTER_THRESHOLD_PX, DEFAULT_STARTUP_GRACE, DismissalConfig, DismissalController,
    DismissalDecision, DismissalReason,
};
pub use linux_os::{
    DEFAULT_LINUX_IDLE_TIMEOUT_SECS, LINUX_AUTOSTART_FILE_NAME, LINUX_DESKTOP_FILE_NAME,
    LinuxDisplayServer, LinuxIdleBackend, LinuxIntegrationStatus, LinuxOsError, LinuxXdgPaths,
    MAX_LINUX_IDLE_TIMEOUT_SECS, MIN_LINUX_IDLE_TIMEOUT_SECS, clamp_idle_timeout_secs,
    detect_display_server, detect_display_server_from_env, generate_autostart_desktop_entry,
    generate_desktop_entry, generate_hypridle_snippet, generate_swayidle_command,
    generate_xscreensaver_entry, install_autostart_idle_in, install_desktop_entry_in,
    query_linux_integration_status, query_linux_integration_status_in, quote_desktop_exec,
    recommend_idle_backend, remove_autostart_idle_in, resolve_linux_xdg_paths, validate_exec_path,
};
pub use macos_os::{
    MACOS_SAVER_BUNDLE_NAME, MACOS_SAVER_EXECUTABLE_NAME, MacOsError, MacOsScreensaverStatus,
    install_macos_saver_bundle, is_plokplok_saver_bundle, open_macos_screensaver_settings,
    parse_macos_defaults_module_dict, query_macos_screensaver_status,
    resolve_macos_saver_install_dirs, resolve_macos_saver_source_candidates,
    validate_saver_bundle_dir,
};
pub use runtime::{
    MonitorRole, RuntimeError, ScreensaverExitReason, ScreensaverMode, ScreensaverOptions,
    plan_monitors, run_fullscreen_preview, run_screensaver,
};
pub use scheduler::{
    ANIMATION_FRAME_INTERVAL_MS, ScheduleStep, TickScheduler, duration_until_next_minute,
    duration_until_next_second, duration_until_next_tick,
};
pub use windows_args::{WindowsScrFlag, is_scr_program_name};
pub use windows_config::{launch_configuration_ui, resolve_gui_executable_candidates};
pub use windows_os::{
    WindowsOsError, WindowsScreensaverStatus, is_plokplok_scr_path,
    open_windows_screensaver_settings, query_windows_screensaver_status,
    register_windows_screensaver, resolve_installed_scr_candidates, resolve_installed_scr_path,
    validate_scr_registration_path,
};
pub use windows_preview::{
    PREVIEW_LIVENESS_CAP_MS, compute_preview_timer_ms, run_embedded_preview,
    run_embedded_preview_with_timeout,
};

use plokplok_core::APP_NAME;
use plokplok_render::renderer_info;

/// Returns a descriptive identifier for the screensaver runtime wired to core and render crates.
pub fn runtime_info() -> String {
    format!("{APP_NAME} Screensaver Runtime ({})", renderer_info())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_info_links_core_and_render() {
        let info = runtime_info();
        assert!(info.contains(APP_NAME));
        assert!(info.contains(&renderer_info()));
    }
}
