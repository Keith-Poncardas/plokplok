//! Non-destructive child-process launcher for one-click Fullscreen Preview.
//!
//! Spawns `plokplok-screensaver` (or `PlokPlok.scr` on Windows) in `--preview` mode with exact
//! in-memory override flags so `iced`'s own event loop is never recreated and `config.toml` is
//! never modified during previewing.

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

use plokplok_core::{AppConfig, MonitorMode, TimeFormat, TransitionMode};

const WINDOWS_SCREENSAVER_EXE: &str = "plokplok-screensaver.exe";
const WINDOWS_SCR_NAME: &str = "PlokPlok.scr";
const UNIX_SCREENSAVER_BIN: &str = "plokplok-screensaver";

/// Errors returned while locating, spawning, or waiting on the fullscreen preview process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviewLaunchError {
    /// Could not spawn the screensaver executable.
    SpawnFailed { path: PathBuf, reason: String },
    /// Preview process exited with a non-zero status code.
    NonZeroExit { code: Option<i32> },
    /// Waiting on the spawned child process failed.
    WaitFailed(String),
}

impl PreviewLaunchError {
    /// Returns a concise, plain-language message safe to show directly in the GUI.
    pub fn user_message(&self) -> String {
        match self {
            Self::SpawnFailed { .. } => {
                "Fullscreen preview couldn't start. Make sure PlokPlok Screensaver is installed."
                    .to_owned()
            }
            Self::NonZeroExit { .. } | Self::WaitFailed(_) => {
                "Fullscreen preview closed unexpectedly. Please try again.".to_owned()
            }
        }
    }
}

impl fmt::Display for PreviewLaunchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SpawnFailed { path, reason } => {
                write!(
                    f,
                    "failed to launch fullscreen preview '{}': {reason}",
                    path.display()
                )
            }
            Self::NonZeroExit { code } => {
                write!(f, "fullscreen preview exited with status {code:?}")
            }
            Self::WaitFailed(reason) => {
                write!(f, "failed waiting for fullscreen preview: {reason}")
            }
        }
    }
}

impl std::error::Error for PreviewLaunchError {}

/// Builds deterministic `--preview` arguments reflecting every setting in `config` (sanitized)
/// without writing anything to disk.
pub fn build_preview_cli_args(config: &AppConfig) -> Vec<String> {
    let cfg = config.clone().sanitized();

    let time_flag = match cfg.time_format {
        TimeFormat::Hour12 => "--12h",
        TimeFormat::Hour24 => "--24h",
    };
    let seconds_flag = if cfg.show_seconds {
        "--seconds"
    } else {
        "--no-seconds"
    };
    let date_flag = if cfg.show_date { "--date" } else { "--no-date" };
    let transition_val = match cfg.transition_mode {
        TransitionMode::Flip => "flip",
        TransitionMode::Fade => "fade",
        TransitionMode::Instant => "instant",
    };
    let monitors_val = match cfg.monitor_mode {
        MonitorMode::AllDisplays => "all",
        MonitorMode::PrimaryOnly => "primary",
    };
    let oled_flag = if cfg.oled_pixel_shift {
        "--oled-shift"
    } else {
        "--no-oled-shift"
    };

    vec![
        "--preview".to_owned(),
        "--skin".to_owned(),
        cfg.skin_id.slug().to_owned(),
        time_flag.to_owned(),
        seconds_flag.to_owned(),
        date_flag.to_owned(),
        "--scale".to_owned(),
        cfg.scale.to_string(),
        "--brightness".to_owned(),
        cfg.brightness.to_string(),
        "--transition".to_owned(),
        transition_val.to_owned(),
        "--monitors".to_owned(),
        monitors_val.to_owned(),
        oled_flag.to_owned(),
    ]
}

/// Returns prioritized executable candidates for locating the screensaver host on the current OS.
pub fn resolve_screensaver_executable_candidates(
    current_exe: &Path,
    local_app_data: Option<&Path>,
    program_files: Option<&Path>,
) -> Vec<PathBuf> {
    resolve_screensaver_executable_candidates_for(
        cfg!(windows),
        current_exe,
        local_app_data,
        program_files,
    )
}

/// Platform-parameterized candidate resolver for deterministic cross-platform testing.
pub fn resolve_screensaver_executable_candidates_for(
    is_windows: bool,
    current_exe: &Path,
    local_app_data: Option<&Path>,
    program_files: Option<&Path>,
) -> Vec<PathBuf> {
    let mut candidates = Vec::with_capacity(7);
    let mut push_unique = |path: PathBuf| {
        if !candidates.contains(&path) {
            candidates.push(path);
        }
    };

    if is_windows {
        if let Some(dir) = current_exe.parent() {
            push_unique(dir.join(WINDOWS_SCREENSAVER_EXE));
            push_unique(dir.join(WINDOWS_SCR_NAME));
        }
        if let Some(local) = local_app_data {
            let install_dir = local.join("Programs").join("PlokPlok");
            push_unique(install_dir.join(WINDOWS_SCREENSAVER_EXE));
            push_unique(install_dir.join(WINDOWS_SCR_NAME));
        }
        if let Some(pf) = program_files {
            let install_dir = pf.join("PlokPlok");
            push_unique(install_dir.join(WINDOWS_SCREENSAVER_EXE));
            push_unique(install_dir.join(WINDOWS_SCR_NAME));
        }
        push_unique(PathBuf::from(WINDOWS_SCREENSAVER_EXE));
    } else {
        if let Some(dir) = current_exe.parent() {
            push_unique(dir.join(UNIX_SCREENSAVER_BIN));
        }
        push_unique(PathBuf::from("/usr/local/bin").join(UNIX_SCREENSAVER_BIN));
        push_unique(PathBuf::from("/usr/bin").join(UNIX_SCREENSAVER_BIN));
        push_unique(PathBuf::from(UNIX_SCREENSAVER_BIN));
    }

    candidates
}

/// Spawns `plokplok-screensaver` directly (zero shell interpolation) in non-destructive preview mode.
pub fn spawn_fullscreen_preview(config: &AppConfig) -> Result<Child, PreviewLaunchError> {
    let current_exe = std::env::current_exe().unwrap_or_else(|_| {
        PathBuf::from(if cfg!(windows) {
            WINDOWS_SCREENSAVER_EXE
        } else {
            UNIX_SCREENSAVER_BIN
        })
    });
    let local_app_data = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let program_files = std::env::var_os("ProgramFiles").map(PathBuf::from);

    let candidates = resolve_screensaver_executable_candidates(
        &current_exe,
        local_app_data.as_deref(),
        program_files.as_deref(),
    );

    let selected = candidates
        .iter()
        .find(|path| path.is_file())
        .cloned()
        .unwrap_or_else(|| {
            PathBuf::from(if cfg!(windows) {
                WINDOWS_SCREENSAVER_EXE
            } else {
                UNIX_SCREENSAVER_BIN
            })
        });

    let args = build_preview_cli_args(config);
    Command::new(&selected)
        .args(&args)
        .spawn()
        .map_err(|err| PreviewLaunchError::SpawnFailed {
            path: selected,
            reason: err.to_string(),
        })
}

/// Launches the fullscreen preview child process and blocks the calling worker thread until exit.
pub fn run_fullscreen_preview_blocking(config: &AppConfig) -> Result<(), PreviewLaunchError> {
    let mut child = spawn_fullscreen_preview(config)?;
    let status = child
        .wait()
        .map_err(|err| PreviewLaunchError::WaitFailed(err.to_string()))?;
    if status.success() {
        Ok(())
    } else {
        Err(PreviewLaunchError::NonZeroExit {
            code: status.code(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plokplok_core::SkinId;
    use plokplok_screensaver::{CliAction, ScreensaverMode, parse_cli_args};

    #[test]
    fn preview_cli_args_round_trip_through_screensaver_parser() {
        let cfg = AppConfig {
            skin_id: SkinId::SwissAnalog,
            time_format: TimeFormat::Hour24,
            show_seconds: true,
            show_date: true,
            scale: 120,
            brightness: 65,
            transition_mode: TransitionMode::Fade,
            monitor_mode: MonitorMode::PrimaryOnly,
            oled_pixel_shift: true,
        };

        let args = build_preview_cli_args(&cfg);
        let parsed = parse_cli_args(&args).expect("parse preview args");
        let CliAction::Run(opts) = parsed else {
            panic!("expected CliAction::Run");
        };
        assert_eq!(opts.mode, ScreensaverMode::Preview);
        assert_eq!(opts.overrides.apply_to(AppConfig::default()), cfg);
    }

    #[test]
    fn candidate_resolution_prioritizes_sibling_for_windows_and_unix() {
        let win = resolve_screensaver_executable_candidates_for(
            true,
            Path::new("C:/dev/target/debug/plokplok.exe"),
            Some(Path::new("C:/Users/Alice/AppData/Local")),
            Some(Path::new("C:/Program Files")),
        );
        assert_eq!(
            win[0],
            PathBuf::from("C:/dev/target/debug/plokplok-screensaver.exe")
        );
        assert_eq!(win[1], PathBuf::from("C:/dev/target/debug/PlokPlok.scr"));
        assert_eq!(
            win.last().unwrap(),
            &PathBuf::from("plokplok-screensaver.exe")
        );

        let unix = resolve_screensaver_executable_candidates_for(
            false,
            Path::new("/Applications/PlokPlok.app/Contents/MacOS/plokplok"),
            None,
            None,
        );
        assert_eq!(
            unix[0],
            PathBuf::from("/Applications/PlokPlok.app/Contents/MacOS/plokplok-screensaver")
        );
        assert_eq!(unix.last().unwrap(), &PathBuf::from("plokplok-screensaver"));
    }
}
