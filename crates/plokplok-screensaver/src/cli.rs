//! Zero-dependency CLI argument parser and read-only configuration resolver for `plokplok-screensaver`.

use std::fmt;
use std::path::PathBuf;

use plokplok_core::{
    APP_NAME, APP_VERSION, AppConfig, MonitorMode, SkinId, TimeFormat, TransitionMode, load_config,
    load_config_from_path,
};

use crate::linux_os::{DEFAULT_LINUX_IDLE_TIMEOUT_SECS, clamp_idle_timeout_secs};
use crate::runtime::ScreensaverMode;
use crate::windows_args::{WindowsScrFlag, is_scr_program_name, try_parse_windows_scr_flag};

/// Target format for `--linux-snippet`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxSnippetTarget {
    Desktop,
    Autostart,
    XScreensaver,
    Swayidle,
    Hypridle,
}

impl LinuxSnippetTarget {
    /// Parses a CLI target slug (case-insensitive).
    pub fn from_slug(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "desktop" => Some(Self::Desktop),
            "autostart" => Some(Self::Autostart),
            "xscreensaver" => Some(Self::XScreensaver),
            "swayidle" => Some(Self::Swayidle),
            "hypridle" => Some(Self::Hypridle),
            _ => None,
        }
    }
}

/// In-memory configuration overrides supplied on the command line (never persisted to disk).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CliOverrides {
    pub skin_id: Option<SkinId>,
    pub time_format: Option<TimeFormat>,
    pub show_seconds: Option<bool>,
    pub show_date: Option<bool>,
    pub scale: Option<u8>,
    pub brightness: Option<u8>,
    pub transition_mode: Option<TransitionMode>,
    pub monitor_mode: Option<MonitorMode>,
    pub oled_pixel_shift: Option<bool>,
}

impl CliOverrides {
    /// Applies all present CLI overrides on top of `base` and returns a sanitized [`AppConfig`].
    pub fn apply_to(&self, mut base: AppConfig) -> AppConfig {
        if let Some(skin_id) = self.skin_id {
            base.skin_id = skin_id;
        }
        if let Some(time_format) = self.time_format {
            base.time_format = time_format;
        }
        if let Some(show_seconds) = self.show_seconds {
            base.show_seconds = show_seconds;
        }
        if let Some(show_date) = self.show_date {
            base.show_date = show_date;
        }
        if let Some(scale) = self.scale {
            base.scale = scale;
        }
        if let Some(brightness) = self.brightness {
            base.brightness = brightness;
        }
        if let Some(transition_mode) = self.transition_mode {
            base.transition_mode = transition_mode;
        }
        if let Some(monitor_mode) = self.monitor_mode {
            base.monitor_mode = monitor_mode;
        }
        if let Some(oled_pixel_shift) = self.oled_pixel_shift {
            base.oled_pixel_shift = oled_pixel_shift;
        }
        base.sanitized()
    }
}

/// Parsed runtime launch options from the CLI.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CliRunOptions {
    pub mode: ScreensaverMode,
    pub config_path: Option<PathBuf>,
    pub overrides: CliOverrides,
}

/// Top-level action returned by [`parse_cli_args`] and [`parse_cli_args_with_program`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliAction {
    Run(CliRunOptions),
    Configure {
        parent_hwnd: Option<usize>,
    },
    EmbedPreview {
        parent_hwnd: usize,
    },
    PrintLinuxSnippet {
        target: LinuxSnippetTarget,
        timeout_secs: u32,
    },
    ShowHelp,
    ShowVersion,
}

/// Structured CLI argument parsing error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    UnknownArgument(String),
    MissingValue(&'static str),
    InvalidValue { flag: &'static str, value: String },
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownArgument(arg) => {
                write!(f, "unknown argument '{arg}' (run with --help for usage)")
            }
            Self::MissingValue(flag) => write!(f, "missing value for {flag}"),
            Self::InvalidValue { flag, value } => write!(f, "invalid value '{value}' for {flag}"),
        }
    }
}

impl std::error::Error for CliError {}

/// Parses CLI arguments (excluding argv[0]) into a [`CliAction`].
///
/// Equivalent to `parse_cli_args_with_program(None, args)`.
pub fn parse_cli_args<I, S>(args: I) -> Result<CliAction, CliError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    parse_cli_args_with_program(None, args)
}

/// Parses CLI arguments using optional `program_name` (`argv[0]`) to enforce the Windows `.scr`
/// no-argument fallback to configuration mode when invoked as `*.scr`.
pub fn parse_cli_args_with_program<I, S>(
    program_name: Option<&str>,
    args: I,
) -> Result<CliAction, CliError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let items: Vec<String> = args.into_iter().map(|s| s.as_ref().to_owned()).collect();
    if items.is_empty() && program_name.is_some_and(is_scr_program_name) {
        return Ok(CliAction::Configure { parent_hwnd: None });
    }

    let mut run = CliRunOptions::default();
    let mut linux_snippet: Option<LinuxSnippetTarget> = None;
    let mut idle_timeout_secs = DEFAULT_LINUX_IDLE_TIMEOUT_SECS;
    let mut idx = 0;

    while idx < items.len() {
        if let Some(scr_flag) = try_parse_windows_scr_flag(&items, &mut idx)? {
            match scr_flag {
                WindowsScrFlag::RunFullscreen => {
                    run.mode = ScreensaverMode::Normal;
                    idx += 1;
                    continue;
                }
                WindowsScrFlag::Configure { parent_hwnd } => {
                    return Ok(CliAction::Configure { parent_hwnd });
                }
                WindowsScrFlag::EmbedPreview { parent_hwnd } => {
                    return Ok(CliAction::EmbedPreview { parent_hwnd });
                }
            }
        }

        let raw = &items[idx];
        let (flag, inline_val) = match raw.split_once('=') {
            Some((k, v)) if k.starts_with("--") => (k, Some(v)),
            _ => (raw.as_str(), None),
        };

        let next_value = |flag_name: &'static str, i: &mut usize| -> Result<String, CliError> {
            if let Some(v) = inline_val {
                if v.is_empty() {
                    return Err(CliError::MissingValue(flag_name));
                }
                return Ok(v.to_owned());
            }
            *i += 1;
            items
                .get(*i)
                .cloned()
                .ok_or(CliError::MissingValue(flag_name))
        };

        match flag {
            "-h" | "--help" => return Ok(CliAction::ShowHelp),
            "-V" | "--version" => return Ok(CliAction::ShowVersion),
            "--preview" => run.mode = ScreensaverMode::Preview,
            "--config" => {
                let value = next_value("--config", &mut idx)?;
                run.config_path = Some(PathBuf::from(value));
            }
            "--skin" => {
                let value = next_value("--skin", &mut idx)?;
                let skin = SkinId::from_slug(&value).ok_or(CliError::InvalidValue {
                    flag: "--skin",
                    value,
                })?;
                run.overrides.skin_id = Some(skin);
            }
            "--12h" => run.overrides.time_format = Some(TimeFormat::Hour12),
            "--24h" => run.overrides.time_format = Some(TimeFormat::Hour24),
            "--seconds" => run.overrides.show_seconds = Some(true),
            "--no-seconds" => run.overrides.show_seconds = Some(false),
            "--date" => run.overrides.show_date = Some(true),
            "--no-date" => run.overrides.show_date = Some(false),
            "--scale" => {
                let value = next_value("--scale", &mut idx)?;
                let parsed = value.parse::<u8>().map_err(|_| CliError::InvalidValue {
                    flag: "--scale",
                    value,
                })?;
                run.overrides.scale = Some(parsed);
            }
            "--brightness" => {
                let value = next_value("--brightness", &mut idx)?;
                let parsed = value.parse::<u8>().map_err(|_| CliError::InvalidValue {
                    flag: "--brightness",
                    value,
                })?;
                run.overrides.brightness = Some(parsed);
            }
            "--transition" => {
                let value = next_value("--transition", &mut idx)?;
                let mode = match value.to_ascii_lowercase().as_str() {
                    "flip" => TransitionMode::Flip,
                    "fade" => TransitionMode::Fade,
                    "instant" => TransitionMode::Instant,
                    _ => {
                        return Err(CliError::InvalidValue {
                            flag: "--transition",
                            value,
                        });
                    }
                };
                run.overrides.transition_mode = Some(mode);
            }
            "--monitors" => {
                let value = next_value("--monitors", &mut idx)?;
                let mode = match value.to_ascii_lowercase().as_str() {
                    "all" | "all_displays" => MonitorMode::AllDisplays,
                    "primary" | "primary_only" => MonitorMode::PrimaryOnly,
                    _ => {
                        return Err(CliError::InvalidValue {
                            flag: "--monitors",
                            value,
                        });
                    }
                };
                run.overrides.monitor_mode = Some(mode);
            }
            "--oled-shift" => run.overrides.oled_pixel_shift = Some(true),
            "--no-oled-shift" => run.overrides.oled_pixel_shift = Some(false),
            "--linux-snippet" => {
                let value = next_value("--linux-snippet", &mut idx)?;
                let target =
                    LinuxSnippetTarget::from_slug(&value).ok_or(CliError::InvalidValue {
                        flag: "--linux-snippet",
                        value,
                    })?;
                linux_snippet = Some(target);
            }
            "--idle-timeout" => {
                let value = next_value("--idle-timeout", &mut idx)?;
                let parsed = value.parse::<u32>().map_err(|_| CliError::InvalidValue {
                    flag: "--idle-timeout",
                    value,
                })?;
                idle_timeout_secs = clamp_idle_timeout_secs(parsed);
            }
            _ => return Err(CliError::UnknownArgument(raw.clone())),
        }

        idx += 1;
    }

    if let Some(target) = linux_snippet {
        return Ok(CliAction::PrintLinuxSnippet {
            target,
            timeout_secs: idle_timeout_secs,
        });
    }

    Ok(CliAction::Run(run))
}

/// Resolves the effective runtime [`AppConfig`] without ever writing to disk.
pub fn resolve_run_config(options: &CliRunOptions) -> AppConfig {
    let base = match &options.config_path {
        Some(path) => load_config_from_path(path).config,
        None => load_config().config,
    };
    options.overrides.apply_to(base)
}

/// Returns human-readable CLI help text.
pub fn help_text() -> String {
    format!(
        "{APP_NAME} Screensaver v{APP_VERSION}\n\
Usage: plokplok-screensaver [OPTIONS]\n\
\n\
Options:\n\
  --preview                    Launch in non-destructive fullscreen preview mode\n\
  --config <PATH>              Read configuration from an explicit TOML file (read-only)\n\
  --skin <SLUG>                classic_dark | light_edition | midnight_oled | warm_paper |\n\
                               retro_amber | swiss_analog\n\
  --12h / --24h                Override 12-hour or 24-hour time format\n\
  --seconds / --no-seconds     Show or hide seconds\n\
  --date / --no-date           Show or hide date caption\n\
  --scale <50..125>            Override clock size percentage\n\
  --brightness <20..100>       Override brightness dimming percentage\n\
  --transition <MODE>          flip | fade | instant\n\
  --monitors <MODE>            all | primary\n\
  --oled-shift / --no-oled-shift  Toggle OLED burn-in pixel shift\n\
  --linux-snippet <TARGET>     Print Linux config snippet (desktop | autostart |\n\
                               xscreensaver | swayidle | hypridle)\n\
  --idle-timeout <60..7200>    Idle timeout in seconds for --linux-snippet (default 300)\n\
  -h, --help                   Show this help message\n\
  -V, --version                Show version information\n\
\n\
Windows .scr flags:\n\
  /s                           Launch fullscreen screensaver\n\
  /c[:<HWND>]                  Open PlokPlok configuration window\n\
  /p <HWND>                    Render live preview inside Screen Saver Settings"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_default_help_version_and_preview_overrides() {
        assert_eq!(
            parse_cli_args(std::iter::empty::<&str>()).unwrap(),
            CliAction::Run(CliRunOptions::default())
        );
        assert_eq!(parse_cli_args(["--help"]).unwrap(), CliAction::ShowHelp);
        assert_eq!(parse_cli_args(["-h"]).unwrap(), CliAction::ShowHelp);
        assert_eq!(
            parse_cli_args(["--version"]).unwrap(),
            CliAction::ShowVersion
        );
        assert_eq!(parse_cli_args(["-V"]).unwrap(), CliAction::ShowVersion);

        let action = parse_cli_args([
            "--preview",
            "--skin=retro_amber",
            "--24h",
            "--seconds",
            "--date",
            "--scale",
            "140",
            "--brightness=75",
            "--transition",
            "fade",
            "--monitors",
            "primary",
            "--oled-shift",
        ])
        .unwrap();

        let CliAction::Run(opts) = action else {
            panic!("expected Run action");
        };
        assert_eq!(opts.mode, ScreensaverMode::Preview);
        let resolved = opts.overrides.apply_to(AppConfig::default());
        assert_eq!(resolved.skin_id, SkinId::RetroAmber);
        assert_eq!(resolved.time_format, TimeFormat::Hour24);
        assert!(resolved.show_seconds);
        assert!(resolved.show_date);
        assert_eq!(resolved.scale, 125); // safely clamped
        assert_eq!(resolved.brightness, 75);
        assert_eq!(resolved.transition_mode, TransitionMode::Fade);
        assert_eq!(resolved.monitor_mode, MonitorMode::PrimaryOnly);
        assert!(resolved.oled_pixel_shift);
    }

    #[test]
    fn rejects_unknown_flags_and_invalid_values() {
        assert!(matches!(
            parse_cli_args(["--bogus"]),
            Err(CliError::UnknownArgument(_))
        ));
        assert!(matches!(
            parse_cli_args(["--skin"]),
            Err(CliError::MissingValue("--skin"))
        ));
        assert!(matches!(
            parse_cli_args(["--skin", "neon_vapor"]),
            Err(CliError::InvalidValue { flag: "--skin", .. })
        ));
        assert!(matches!(
            parse_cli_args(["--scale", "abc"]),
            Err(CliError::InvalidValue {
                flag: "--scale",
                ..
            })
        ));
        assert!(matches!(
            parse_cli_args(["--transition", "bounce"]),
            Err(CliError::InvalidValue {
                flag: "--transition",
                ..
            })
        ));
        assert!(matches!(
            parse_cli_args(["--monitors", "secondary"]),
            Err(CliError::InvalidValue {
                flag: "--monitors",
                ..
            })
        ));
    }

    #[test]
    fn parses_windows_scr_flags_and_no_arg_fallback() {
        assert_eq!(
            parse_cli_args_with_program(Some("PlokPlok.scr"), std::iter::empty::<&str>()).unwrap(),
            CliAction::Configure { parent_hwnd: None }
        );
        assert_eq!(
            parse_cli_args_with_program(
                Some("plokplok-screensaver.exe"),
                std::iter::empty::<&str>()
            )
            .unwrap(),
            CliAction::Run(CliRunOptions::default())
        );
        assert_eq!(
            parse_cli_args(["/S"]).unwrap(),
            CliAction::Run(CliRunOptions::default())
        );
        assert_eq!(
            parse_cli_args(["/c:1234"]).unwrap(),
            CliAction::Configure {
                parent_hwnd: Some(1234)
            }
        );
        assert_eq!(
            parse_cli_args(["/p", "5678"]).unwrap(),
            CliAction::EmbedPreview { parent_hwnd: 5678 }
        );
    }
}
