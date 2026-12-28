//! Persisted user configuration schema (`AppConfig`), clamping bounds, and resilient TOML codec.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::clock::{CROSSFADE_MS, FLIP_TOTAL_MS, INSTANT_MS};
use crate::skin::SkinId;

/// Minimum allowed clock scale percentage.
pub const SCALE_MIN: u8 = 50;
/// Maximum allowed clock scale percentage.
pub const SCALE_MAX: u8 = 125;
/// Default clock scale percentage.
pub const SCALE_DEFAULT: u8 = 100;

/// Minimum allowed clock brightness percentage.
pub const BRIGHTNESS_MIN: u8 = 20;
/// Maximum allowed clock brightness percentage.
pub const BRIGHTNESS_MAX: u8 = 100;
/// Default clock brightness percentage.
pub const BRIGHTNESS_DEFAULT: u8 = 100;

/// Header written at the top of generated `config.toml` files.
const CONFIG_HEADER: &str = "# PlokPlok configuration\n";

/// Hour display format preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TimeFormat {
    /// 12-hour clock (`1`–`12`) with `AM`/`PM` indicator.
    #[default]
    #[serde(rename = "12h")]
    Hour12,
    /// 24-hour clock (`00`–`23`) with no meridiem indicator.
    #[serde(rename = "24h")]
    Hour24,
}

impl TimeFormat {
    /// Canonical TOML string value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hour12 => "12h",
            Self::Hour24 => "24h",
        }
    }

    /// Parses a TOML string into `TimeFormat`.
    pub fn from_str_value(value: &str) -> Option<Self> {
        match value.trim() {
            "12h" => Some(Self::Hour12),
            "24h" => Some(Self::Hour24),
            _ => None,
        }
    }
}

impl fmt::Display for TimeFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Visual transition mode between clock ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransitionMode {
    /// 2.5D mechanical split-flap animation (`280ms` total / `140ms` per half).
    #[default]
    Flip,
    /// Smooth linear crossfade (`180ms`).
    Fade,
    /// Immediate frame swap (`0ms`).
    Instant,
}

impl TransitionMode {
    /// Canonical TOML string value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Flip => "flip",
            Self::Fade => "fade",
            Self::Instant => "instant",
        }
    }

    /// Parses a TOML string into `TransitionMode`.
    pub fn from_str_value(value: &str) -> Option<Self> {
        match value.trim() {
            "flip" => Some(Self::Flip),
            "fade" => Some(Self::Fade),
            "instant" => Some(Self::Instant),
            _ => None,
        }
    }

    /// Returns the total animation duration in milliseconds matching `docs/design/tokens.json`.
    pub const fn duration_ms(self) -> u32 {
        match self {
            Self::Flip => FLIP_TOTAL_MS,
            Self::Fade => CROSSFADE_MS,
            Self::Instant => INSTANT_MS,
        }
    }
}

impl fmt::Display for TransitionMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Multi-monitor display behavior when the screensaver is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MonitorMode {
    /// Render the clock across every connected display.
    #[default]
    AllDisplays,
    /// Render the clock on the primary display and blank secondary displays.
    PrimaryOnly,
}

impl MonitorMode {
    /// Canonical TOML string value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AllDisplays => "all_displays",
            Self::PrimaryOnly => "primary_only",
        }
    }

    /// Parses a TOML string into `MonitorMode`.
    pub fn from_str_value(value: &str) -> Option<Self> {
        match value.trim() {
            "all_displays" => Some(Self::AllDisplays),
            "primary_only" => Some(Self::PrimaryOnly),
            _ => None,
        }
    }
}

impl fmt::Display for MonitorMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Complete user configuration persisted in `config.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppConfig {
    pub skin_id: SkinId,
    pub time_format: TimeFormat,
    pub show_seconds: bool,
    pub show_date: bool,
    pub scale: u8,
    pub brightness: u8,
    pub transition_mode: TransitionMode,
    pub monitor_mode: MonitorMode,
    pub oled_pixel_shift: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            skin_id: SkinId::ClassicDark,
            time_format: TimeFormat::Hour12,
            show_seconds: false,
            show_date: false,
            scale: SCALE_DEFAULT,
            brightness: BRIGHTNESS_DEFAULT,
            transition_mode: TransitionMode::Flip,
            monitor_mode: MonitorMode::AllDisplays,
            oled_pixel_shift: false,
        }
    }
}

impl AppConfig {
    /// Clamps numeric settings in place to their documented valid bounds.
    pub fn sanitize(&mut self) {
        self.scale = self.scale.clamp(SCALE_MIN, SCALE_MAX);
        self.brightness = self.brightness.clamp(BRIGHTNESS_MIN, BRIGHTNESS_MAX);
    }

    /// Consumes `self` and returns a copy with numeric bounds safely clamped.
    pub fn sanitized(mut self) -> Self {
        self.sanitize();
        self
    }

    /// Returns the clamped scale multiplier (`0.50..=1.25`).
    pub fn scale_factor(&self) -> f32 {
        f32::from(self.scale.clamp(SCALE_MIN, SCALE_MAX)) / 100.0
    }

    /// Returns the clamped brightness multiplier (`0.20..=1.00`).
    pub fn brightness_factor(&self) -> f32 {
        f32::from(self.brightness.clamp(BRIGHTNESS_MIN, BRIGHTNESS_MAX)) / 100.0
    }
}

/// Result of resiliently deserializing TOML text into [`AppConfig`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeserializedConfig {
    /// Sanitized configuration ready for immediate use.
    pub config: AppConfig,
    /// Non-fatal per-field warnings (clamped numbers, unknown enum values, type mismatches).
    pub warnings: Vec<String>,
    /// Populated when the input was not valid TOML syntax; `config` falls back to defaults.
    pub syntax_error: Option<String>,
}

/// Serializes `config` (after sanitizing bounds) into human-readable TOML.
pub fn serialize_config(config: &AppConfig) -> Result<String, toml::ser::Error> {
    let clean = config.clone().sanitized();
    let body = toml::to_string_pretty(&clean)?;
    Ok(format!("{CONFIG_HEADER}{body}"))
}

/// Deserializes TOML text into a guaranteed-valid [`AppConfig`] without panicking.
///
/// - Missing fields inherit defaults.
/// - Unknown future keys are safely ignored.
/// - Out-of-range integers clamp to documented bounds with a warning.
/// - Invalid enum strings or wrong value types fall back per-field with a warning while
///   preserving valid sibling settings.
/// - Unparseable TOML syntax returns [`AppConfig::default()`] with `syntax_error` populated.
pub fn deserialize_config(input: &str) -> DeserializedConfig {
    let table = match toml::from_str::<toml::Table>(input) {
        Ok(table) => table,
        Err(err) => {
            return DeserializedConfig {
                config: AppConfig::default(),
                warnings: Vec::new(),
                syntax_error: Some(err.to_string()),
            };
        }
    };

    let mut config = AppConfig::default();
    let mut warnings = Vec::new();

    if let Some(val) = table.get("skin_id") {
        match val.as_str().and_then(SkinId::from_slug) {
            Some(skin) => config.skin_id = skin,
            None => warnings.push(format!(
                "Unknown or invalid skin_id ({val}); fell back to '{}'.",
                config.skin_id.slug()
            )),
        }
    }

    if let Some(val) = table.get("time_format") {
        match val.as_str().and_then(TimeFormat::from_str_value) {
            Some(format) => config.time_format = format,
            None => warnings.push(format!(
                "Unknown or invalid time_format ({val}); fell back to '{}'.",
                config.time_format.as_str()
            )),
        }
    }

    if let Some(val) = table.get("show_seconds") {
        match val.as_bool() {
            Some(flag) => config.show_seconds = flag,
            None => warnings.push(format!(
                "Invalid show_seconds ({val}); fell back to {}.",
                config.show_seconds
            )),
        }
    }

    if let Some(val) = table.get("show_date") {
        match val.as_bool() {
            Some(flag) => config.show_date = flag,
            None => warnings.push(format!(
                "Invalid show_date ({val}); fell back to {}.",
                config.show_date
            )),
        }
    }

    if let Some(val) = table.get("scale") {
        config.scale = parse_clamped_u8(
            "scale",
            val,
            SCALE_MIN,
            SCALE_MAX,
            SCALE_DEFAULT,
            &mut warnings,
        );
    }

    if let Some(val) = table.get("brightness") {
        config.brightness = parse_clamped_u8(
            "brightness",
            val,
            BRIGHTNESS_MIN,
            BRIGHTNESS_MAX,
            BRIGHTNESS_DEFAULT,
            &mut warnings,
        );
    }

    if let Some(val) = table.get("transition_mode") {
        match val.as_str().and_then(TransitionMode::from_str_value) {
            Some(mode) => config.transition_mode = mode,
            None => warnings.push(format!(
                "Unknown or invalid transition_mode ({val}); fell back to '{}'.",
                config.transition_mode.as_str()
            )),
        }
    }

    if let Some(val) = table.get("monitor_mode") {
        match val.as_str().and_then(MonitorMode::from_str_value) {
            Some(mode) => config.monitor_mode = mode,
            None => warnings.push(format!(
                "Unknown or invalid monitor_mode ({val}); fell back to '{}'.",
                config.monitor_mode.as_str()
            )),
        }
    }

    if let Some(val) = table.get("oled_pixel_shift") {
        match val.as_bool() {
            Some(flag) => config.oled_pixel_shift = flag,
            None => warnings.push(format!(
                "Invalid oled_pixel_shift ({val}); fell back to {}.",
                config.oled_pixel_shift
            )),
        }
    }

    config.sanitize();

    DeserializedConfig {
        config,
        warnings,
        syntax_error: None,
    }
}

fn parse_clamped_u8(
    key: &str,
    val: &toml::Value,
    min: u8,
    max: u8,
    default: u8,
    warnings: &mut Vec<String>,
) -> u8 {
    let Some(raw) = val.as_integer() else {
        warnings.push(format!("Invalid {key} ({val}); fell back to {default}."));
        return default;
    };
    let min_i64 = i64::from(min);
    let max_i64 = i64::from(max);
    if raw < min_i64 || raw > max_i64 {
        let clamped = raw.clamp(min_i64, max_i64) as u8;
        warnings.push(format!(
            "Out-of-range {key} ({raw}); clamped to {clamped} (valid range {min}..={max})."
        ));
        clamped
    } else {
        raw as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_matches_documented_defaults() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.skin_id, SkinId::ClassicDark);
        assert_eq!(cfg.time_format, TimeFormat::Hour12);
        assert!(!cfg.show_seconds);
        assert!(!cfg.show_date);
        assert_eq!(cfg.scale, 100);
        assert_eq!(cfg.brightness, 100);
        assert_eq!(cfg.transition_mode, TransitionMode::Flip);
        assert_eq!(cfg.monitor_mode, MonitorMode::AllDisplays);
        assert!(!cfg.oled_pixel_shift);
    }

    #[test]
    fn sanitize_clamps_scale_and_brightness() {
        let low = AppConfig {
            scale: 0,
            brightness: 5,
            ..AppConfig::default()
        }
        .sanitized();
        assert_eq!(low.scale, SCALE_MIN);
        assert_eq!(low.brightness, BRIGHTNESS_MIN);

        let high = AppConfig {
            scale: 250,
            brightness: 200,
            ..AppConfig::default()
        }
        .sanitized();
        assert_eq!(high.scale, SCALE_MAX);
        assert_eq!(high.brightness, BRIGHTNESS_MAX);
    }

    #[test]
    fn scale_and_brightness_factors_respect_bounds() {
        let cfg = AppConfig {
            scale: 10,
            brightness: 250,
            ..AppConfig::default()
        };
        assert!((cfg.scale_factor() - 0.50).abs() < f32::EPSILON);
        assert!((cfg.brightness_factor() - 1.00).abs() < f32::EPSILON);
    }

    #[test]
    fn round_trip_default_and_custom_configs() {
        let default_cfg = AppConfig::default();
        let toml_default = serialize_config(&default_cfg).expect("serialize default");
        let parsed_default = deserialize_config(&toml_default);
        assert!(parsed_default.syntax_error.is_none());
        assert!(parsed_default.warnings.is_empty());
        assert_eq!(parsed_default.config, default_cfg);

        let custom_cfg = AppConfig {
            skin_id: SkinId::SwissAnalog,
            time_format: TimeFormat::Hour24,
            show_seconds: true,
            show_date: true,
            scale: 125,
            brightness: 20,
            transition_mode: TransitionMode::Fade,
            monitor_mode: MonitorMode::PrimaryOnly,
            oled_pixel_shift: true,
        };
        let toml_custom = serialize_config(&custom_cfg).expect("serialize custom");
        let parsed_custom = deserialize_config(&toml_custom);
        assert!(parsed_custom.syntax_error.is_none());
        assert!(parsed_custom.warnings.is_empty());
        assert_eq!(parsed_custom.config, custom_cfg);
    }

    #[test]
    fn partial_and_unknown_key_toml_loads_cleanly() {
        let input = r#"
            skin_id = "warm_paper"
            show_date = true
            future_setting = "ignored"
        "#;
        let parsed = deserialize_config(input);
        assert!(parsed.syntax_error.is_none());
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.config.skin_id, SkinId::WarmPaper);
        assert!(parsed.config.show_date);
        assert_eq!(parsed.config.time_format, TimeFormat::Hour12);
        assert_eq!(parsed.config.scale, SCALE_DEFAULT);
    }

    #[test]
    fn out_of_range_and_invalid_fields_clamp_and_preserve_siblings() {
        let input = r#"
            skin_id = "neon_laser"
            time_format = "24h"
            show_seconds = "yes"
            scale = -42
            brightness = 999
            transition_mode = "bounce"
            monitor_mode = "primary_only"
            oled_pixel_shift = true
        "#;
        let parsed = deserialize_config(input);
        assert!(parsed.syntax_error.is_none());
        assert_eq!(parsed.warnings.len(), 5);
        assert_eq!(parsed.config.skin_id, SkinId::ClassicDark);
        assert_eq!(parsed.config.time_format, TimeFormat::Hour24);
        assert!(!parsed.config.show_seconds);
        assert_eq!(parsed.config.scale, SCALE_MIN);
        assert_eq!(parsed.config.brightness, BRIGHTNESS_MAX);
        assert_eq!(parsed.config.transition_mode, TransitionMode::Flip);
        assert_eq!(parsed.config.monitor_mode, MonitorMode::PrimaryOnly);
        assert!(parsed.config.oled_pixel_shift);
    }

    #[test]
    fn malformed_toml_falls_back_to_default_without_panicking() {
        let parsed = deserialize_config("[[[broken = toml");
        assert!(parsed.syntax_error.is_some());
        assert_eq!(parsed.config, AppConfig::default());
    }

    #[test]
    fn empty_toml_returns_clean_default() {
        let parsed = deserialize_config("");
        assert!(parsed.syntax_error.is_none());
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.config, AppConfig::default());
    }
}
