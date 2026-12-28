//! Atomic, OS-standard `config.toml` persistence helpers for PlokPlok.

use std::error::Error;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use directories::BaseDirs;

use crate::config::{AppConfig, deserialize_config, serialize_config};

/// Standard configuration file name persisted inside the OS config directory.
pub const CONFIG_FILE_NAME: &str = "config.toml";

/// Process-wide monotonic counter guaranteeing unique sibling temporary file names.
static TEMP_FILE_SEQ: AtomicU64 = AtomicU64::new(0);

/// Platform-specific configuration directory name inside the OS config root.
#[cfg(any(target_os = "windows", target_os = "macos"))]
const PLATFORM_CONFIG_DIR_NAME: &str = "PlokPlok";

/// Platform-specific configuration directory name inside the XDG config root on Linux/Unix.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
const PLATFORM_CONFIG_DIR_NAME: &str = "plokplok";

/// Errors returned when resolving, serializing, or atomically writing configuration files.
#[derive(Debug)]
pub enum ConfigError {
    /// The operating system did not expose a standard user configuration directory.
    ConfigDirUnavailable,
    /// TOML serialization failed.
    Serialize(toml::ser::Error),
    /// Filesystem I/O failed while creating directories, writing, syncing, or renaming.
    Io { path: PathBuf, source: io::Error },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConfigDirUnavailable => f.write_str(
                "Could not determine the standard operating system configuration folder.",
            ),
            Self::Serialize(err) => write!(f, "Failed to serialize configuration: {err}"),
            Self::Io { path, source } => {
                write!(
                    f,
                    "Failed to write configuration at '{}': {source}",
                    path.display()
                )
            }
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::ConfigDirUnavailable => None,
            Self::Serialize(err) => Some(err),
            Self::Io { source, .. } => Some(source),
        }
    }
}

/// Outcome classification produced by [`load_config`] and [`load_config_from_path`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigLoadStatus {
    /// Existing file loaded cleanly with zero warnings.
    Loaded,
    /// Existing file loaded, with one or more invalid/out-of-range fields clamped or defaulted.
    LoadedWithWarnings,
    /// No configuration file existed yet; defaults returned without creating a file.
    MissingUsingDefault,
    /// Existing file contained invalid UTF-8 or malformed TOML syntax; defaults returned safely.
    CorruptedFallback,
    /// Reading the configuration file failed due to an OS I/O or config-dir lookup error.
    IoFallback,
}

/// Non-panicking configuration load result including diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigLoadOutcome {
    /// Guaranteed-valid, sanitized configuration ready for rendering or GUI display.
    pub config: AppConfig,
    /// Path attempted during load (`None` only if OS config directory resolution failed).
    pub path: Option<PathBuf>,
    /// Classification of how the configuration was obtained.
    pub status: ConfigLoadStatus,
    /// Human-readable warnings or fallback diagnostics.
    pub warnings: Vec<String>,
}

/// Returns the standard OS configuration directory for PlokPlok:
/// - Windows: `%APPDATA%\PlokPlok`
/// - macOS: `~/Library/Application Support/PlokPlok`
/// - Linux/Unix: `$XDG_CONFIG_HOME/plokplok` (or `~/.config/plokplok`)
pub fn default_config_dir() -> Result<PathBuf, ConfigError> {
    let base_dirs = BaseDirs::new().ok_or(ConfigError::ConfigDirUnavailable)?;
    Ok(base_dirs.config_dir().join(PLATFORM_CONFIG_DIR_NAME))
}

/// Returns the full path to the default `config.toml` file for the current OS.
pub fn default_config_path() -> Result<PathBuf, ConfigError> {
    Ok(default_config_dir()?.join(CONFIG_FILE_NAME))
}

/// Loads [`AppConfig`] from the standard OS configuration path without panicking.
///
/// Never creates or overwrites the file on disk.
pub fn load_config() -> ConfigLoadOutcome {
    match default_config_path() {
        Ok(path) => load_config_from_path(&path),
        Err(err) => ConfigLoadOutcome {
            config: AppConfig::default(),
            path: None,
            status: ConfigLoadStatus::IoFallback,
            warnings: vec![err.to_string()],
        },
    }
}

/// Loads [`AppConfig`] from an explicit file path without panicking or mutating disk state.
pub fn load_config_from_path(path: &Path) -> ConfigLoadOutcome {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return ConfigLoadOutcome {
                config: AppConfig::default(),
                path: Some(path.to_path_buf()),
                status: ConfigLoadStatus::MissingUsingDefault,
                warnings: Vec::new(),
            };
        }
        Err(err) => {
            return ConfigLoadOutcome {
                config: AppConfig::default(),
                path: Some(path.to_path_buf()),
                status: ConfigLoadStatus::IoFallback,
                warnings: vec![format!("Unable to read configuration file: {err}")],
            };
        }
    };

    let content = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(err) => {
            return ConfigLoadOutcome {
                config: AppConfig::default(),
                path: Some(path.to_path_buf()),
                status: ConfigLoadStatus::CorruptedFallback,
                warnings: vec![format!("Configuration file is not valid UTF-8: {err}")],
            };
        }
    };

    let parsed = deserialize_config(&content);
    if let Some(syntax_err) = parsed.syntax_error {
        return ConfigLoadOutcome {
            config: parsed.config,
            path: Some(path.to_path_buf()),
            status: ConfigLoadStatus::CorruptedFallback,
            warnings: vec![format!(
                "Configuration file contains invalid syntax: {syntax_err}"
            )],
        };
    }

    let status = if parsed.warnings.is_empty() {
        ConfigLoadStatus::Loaded
    } else {
        ConfigLoadStatus::LoadedWithWarnings
    };

    ConfigLoadOutcome {
        config: parsed.config,
        path: Some(path.to_path_buf()),
        status,
        warnings: parsed.warnings,
    }
}

/// Sanitizes and atomically saves `config` to the standard OS `config.toml` path.
pub fn save_config(config: &AppConfig) -> Result<PathBuf, ConfigError> {
    let path = default_config_path()?;
    save_config_to_path(&path, config)?;
    Ok(path)
}

/// Sanitizes and atomically writes `config` to `path` via a unique same-directory temporary file.
pub fn save_config_to_path(path: &Path, config: &AppConfig) -> Result<(), ConfigError> {
    let serialized = serialize_config(config).map_err(ConfigError::Serialize)?;

    let parent_dir = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            fs::create_dir_all(parent).map_err(|source| ConfigError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
            parent
        }
        _ => Path::new("."),
    };

    let base_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(CONFIG_FILE_NAME);
    let pid = std::process::id();
    let seq = TEMP_FILE_SEQ.fetch_add(1, Ordering::Relaxed);
    let temp_path = parent_dir.join(format!(".{base_name}.{pid}.{seq}.tmp"));

    let write_result = (|| -> io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)?;
        file.write_all(serialized.as_bytes())?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(source) = write_result {
        let _ = fs::remove_file(&temp_path);
        return Err(ConfigError::Io {
            path: temp_path,
            source,
        });
    }

    if let Err(source) = fs::rename(&temp_path, path) {
        let _ = fs::remove_file(&temp_path);
        return Err(ConfigError::Io {
            path: path.to_path_buf(),
            source,
        });
    }

    Ok(())
}

/// Resets the standard OS configuration file to [`AppConfig::default()`] atomically.
pub fn reset_config() -> Result<AppConfig, ConfigError> {
    let path = default_config_path()?;
    reset_config_at_path(&path)
}

/// Resets the configuration file at `path` to [`AppConfig::default()`] atomically.
pub fn reset_config_at_path(path: &Path) -> Result<AppConfig, ConfigError> {
    let defaults = AppConfig::default();
    save_config_to_path(path, &defaults)?;
    Ok(defaults)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{MonitorMode, TimeFormat, TransitionMode};
    use crate::skin::SkinId;

    struct TempTestDir {
        path: PathBuf,
    }

    impl TempTestDir {
        fn new(label: &str) -> Self {
            let seq = TEMP_FILE_SEQ.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "plokplok-core-test-{label}-{}-{seq}",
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

    #[test]
    fn default_config_path_uses_platform_directory_and_filename() {
        let path = default_config_path().expect("resolve platform config path");
        assert_eq!(
            path.file_name().and_then(|s| s.to_str()),
            Some("config.toml")
        );
        let parent_name = path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str());
        assert_eq!(parent_name, Some(PLATFORM_CONFIG_DIR_NAME));
    }

    #[test]
    fn load_missing_file_returns_default_without_creating_file() {
        let dir = TempTestDir::new("missing");
        let path = dir.path().join("nested").join("config.toml");

        let outcome = load_config_from_path(&path);
        assert_eq!(outcome.status, ConfigLoadStatus::MissingUsingDefault);
        assert_eq!(outcome.config, AppConfig::default());
        assert!(outcome.warnings.is_empty());
        assert!(!path.exists());
    }

    #[test]
    fn atomic_save_load_overwrite_and_reset_leave_no_temp_files() {
        let dir = TempTestDir::new("atomic");
        let nested_dir = dir.path().join("deep").join("PlokPlok");
        let path = nested_dir.join("config.toml");

        let custom = AppConfig {
            skin_id: SkinId::RetroAmber,
            time_format: TimeFormat::Hour24,
            show_seconds: true,
            show_date: true,
            scale: 115,
            brightness: 65,
            transition_mode: TransitionMode::Instant,
            monitor_mode: MonitorMode::PrimaryOnly,
            oled_pixel_shift: true,
        };

        save_config_to_path(&path, &custom).expect("save custom config");
        let loaded = load_config_from_path(&path);
        assert_eq!(loaded.status, ConfigLoadStatus::Loaded);
        assert_eq!(loaded.config, custom);
        assert!(loaded.warnings.is_empty());

        // Overwrite with out-of-range values to confirm save sanitizes before writing.
        let unclamped = AppConfig {
            scale: 240,
            brightness: 5,
            ..custom
        };
        save_config_to_path(&path, &unclamped).expect("overwrite config");
        let reloaded = load_config_from_path(&path);
        assert_eq!(reloaded.status, ConfigLoadStatus::Loaded);
        assert_eq!(reloaded.config.scale, 125);
        assert_eq!(reloaded.config.brightness, 20);

        // Reset restores defaults atomically.
        let defaults = reset_config_at_path(&path).expect("reset config");
        assert_eq!(defaults, AppConfig::default());
        let after_reset = load_config_from_path(&path);
        assert_eq!(after_reset.status, ConfigLoadStatus::Loaded);
        assert_eq!(after_reset.config, AppConfig::default());

        // Confirm zero leftover temporary files exist in the config directory.
        let entries: Vec<String> = fs::read_dir(&nested_dir)
            .expect("list config dir")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, vec!["config.toml".to_string()]);
    }

    #[test]
    fn corrupted_syntax_and_invalid_utf8_fallback_without_overwriting() {
        let dir = TempTestDir::new("corrupt");

        let syntax_path = dir.path().join("bad-syntax.toml");
        let broken_body = b"[[[unclosed = section";
        fs::write(&syntax_path, broken_body).expect("write broken toml");
        let syntax_outcome = load_config_from_path(&syntax_path);
        assert_eq!(syntax_outcome.status, ConfigLoadStatus::CorruptedFallback);
        assert_eq!(syntax_outcome.config, AppConfig::default());
        assert!(!syntax_outcome.warnings.is_empty());
        assert_eq!(fs::read(&syntax_path).expect("read back"), broken_body);

        let utf8_path = dir.path().join("bad-utf8.toml");
        let bad_bytes = [0xFF, 0xFE, 0x00, 0x80];
        fs::write(&utf8_path, bad_bytes).expect("write invalid utf8");
        let utf8_outcome = load_config_from_path(&utf8_path);
        assert_eq!(utf8_outcome.status, ConfigLoadStatus::CorruptedFallback);
        assert_eq!(utf8_outcome.config, AppConfig::default());
        assert!(!utf8_outcome.warnings.is_empty());
        assert_eq!(fs::read(&utf8_path).expect("read back"), bad_bytes);
    }

    #[test]
    fn loaded_with_warnings_status_reported_for_clamped_file() {
        let dir = TempTestDir::new("warnings");
        let path = dir.path().join("config.toml");
        fs::write(&path, "skin_id = \"light_edition\"\nscale = 999\n").expect("write partial");

        let outcome = load_config_from_path(&path);
        assert_eq!(outcome.status, ConfigLoadStatus::LoadedWithWarnings);
        assert_eq!(outcome.config.skin_id, SkinId::LightEdition);
        assert_eq!(outcome.config.scale, 125);
        assert_eq!(outcome.warnings.len(), 1);
    }
}
