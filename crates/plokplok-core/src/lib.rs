//! Shared domain models, configuration contracts, clock state, and `ClockSkin` primitives for PlokPlok.

pub mod clock;
pub mod config;
pub mod persistence;
pub mod skin;

pub use clock::{
    CROSSFADE_MS, ChangedFields, ClockDateTime, ClockSnapshot, ClockTransition, FLIP_HALF_MS,
    FLIP_TOTAL_MS, INSTANT_MS, Meridiem, OLED_SHIFT_DEFAULT_MAX_PX, OLED_SHIFT_HARD_LIMIT_PX,
    PixelOffset, TransitionPhase, Weekday, ease_flip_bottom_unfold, ease_flip_top_fold,
    oled_pixel_shift_for_minute, oled_pixel_shift_offset,
};
pub use config::{
    AppConfig, BRIGHTNESS_DEFAULT, BRIGHTNESS_MAX, BRIGHTNESS_MIN, DeserializedConfig, MonitorMode,
    SCALE_DEFAULT, SCALE_MAX, SCALE_MIN, TimeFormat, TransitionMode, deserialize_config,
    serialize_config,
};
pub use persistence::{
    CONFIG_FILE_NAME, ConfigError, ConfigLoadOutcome, ConfigLoadStatus, default_config_dir,
    default_config_path, load_config, load_config_from_path, reset_config, reset_config_at_path,
    save_config, save_config_to_path,
};
pub use skin::{
    ALL_SKIN_IDS, ALL_SKINS, ClockSkin, RgbColor, SkinId, SkinKind, SkinMetadata, SkinPalette,
};

/// Official application display name.
pub const APP_NAME: &str = "PlokPlok";

/// Semantic version of the workspace crate.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Returns the formatted application identity string (`"PlokPlok <version>"`).
pub fn app_identity() -> String {
    format!("{APP_NAME} {APP_VERSION}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_identity_includes_name_and_version() {
        let identity = app_identity();
        assert!(identity.starts_with(APP_NAME));
        assert!(identity.ends_with(APP_VERSION));
        assert_eq!(identity, format!("{APP_NAME} {APP_VERSION}"));
    }
}
