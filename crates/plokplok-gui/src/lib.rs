//! Compact native management GUI for PlokPlok.

#![forbid(unsafe_code)]

pub mod app;
pub mod launcher;
pub mod os_bridge;
pub mod preview;
pub mod state;
pub mod theme;

pub use app::{
    ANIMATION_POLL_MS, GuiError, IDLE_POLL_MS, WINDOW_ICON_SIZE_PX, build_window_icon,
    build_window_settings, preview_poll_interval_ms, run_gui,
};
pub use launcher::{
    PreviewLaunchError, build_preview_cli_args, resolve_screensaver_executable_candidates,
    resolve_screensaver_executable_candidates_for, run_fullscreen_preview_blocking,
    spawn_fullscreen_preview,
};
pub use os_bridge::{
    NativeSystemBridge, OpenOsSettingsOutcome, OsApplyOutcome, SaveAndApplyOutcome, SystemBridge,
    classify_linux_apply, classify_macos_apply, classify_windows_apply, execute_save_and_apply,
    feedback, format_config_save_error,
};
pub use preview::{
    EMBEDDED_PREVIEW_HEIGHT, EMBEDDED_PREVIEW_WIDTH, EmbeddedPreview, PreviewBuffer, PreviewTick,
    SKIN_SWATCH_HEIGHT, SKIN_SWATCH_WIDTH, build_skin_swatches, local_clock_datetime,
};
pub use state::{
    AppState, InlineNotice, Message, NoticeKind, OsScreensaverBadge, SKIN_GRID_COLUMNS,
    SkinNavDirection, StateEffect, UiThemeMode, WINDOW_DEFAULT_HEIGHT, WINDOW_DEFAULT_WIDTH,
    WINDOW_MAX_HEIGHT, WINDOW_MAX_WIDTH, WINDOW_MIN_HEIGHT, WINDOW_MIN_WIDTH, WINDOW_TITLE, copy,
    map_keyboard_shortcut, navigate_skin_grid, skin_card_label, skin_full_name,
};
pub use theme::{BUTTON_HEIGHT, RADIUS_CARD, RADIUS_CONTROL, TokenRgb, UiPalette};

use plokplok_core::APP_NAME;
use plokplok_render::renderer_info;
use plokplok_screensaver::runtime_info;

/// Returns a descriptive identifier for the management GUI wired to core, render, and screensaver.
pub fn gui_info() -> String {
    format!(
        "{APP_NAME} Management GUI [{} | {}]",
        renderer_info(),
        runtime_info()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gui_info_links_upstream_workspace_crates() {
        let info = gui_info();
        assert!(info.contains(APP_NAME));
        assert!(info.contains(&renderer_info()));
        assert!(info.contains(&runtime_info()));
    }
}
