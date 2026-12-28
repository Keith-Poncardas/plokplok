//! Safe macOS Screen Saver status inspection, bundle installation, and System Settings helpers.
//!
//! Pure `.saver` path classification, install-directory resolution, `defaults` output parsing,
//! and structural bundle validation compile and run on all platforms. Live macOS queries,
//! per-user bundle installation into `~/Library/Screen Savers/PlokPlok.saver`, and System
//! Settings launches are isolated under `#[cfg(target_os = "macos")]` with zero root privileges.

use std::fmt;
use std::path::{Path, PathBuf};

/// Official macOS `.saver` bundle directory name.
pub const MACOS_SAVER_BUNDLE_NAME: &str = "PlokPlok.saver";

/// Expected executable name inside `PlokPlok.saver/Contents/MacOS/`.
pub const MACOS_SAVER_EXECUTABLE_NAME: &str = "PlokPlok";

/// Current macOS screensaver installation & activation status returned by
/// [`query_macos_screensaver_status`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacOsScreensaverStatus {
    /// Path to `~/Library/Screen Savers/PlokPlok.saver` when installed per-user.
    pub user_bundle_path: Option<PathBuf>,
    /// Path to `/Library/Screen Savers/PlokPlok.saver` when installed system-wide.
    pub system_bundle_path: Option<PathBuf>,
    /// Preferred active installed bundle path (user install takes precedence over system).
    pub installed_bundle_path: Option<PathBuf>,
    /// `true` iff a valid `PlokPlok.saver` bundle is installed in user or system Library.
    pub is_installed: bool,
    /// Best-effort indicator from `defaults -currentHost read com.apple.screensaver moduleDict`.
    /// `None` if macOS (e.g., Sonoma+ wallpaper subsystem) does not expose legacy `moduleDict`.
    pub is_active: Option<bool>,
}

/// Structured error for macOS screensaver OS integration helpers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MacOsError {
    /// Called on a non-macOS platform.
    UnsupportedPlatform,
    /// Supplied `.saver` bundle directory is missing or structurally incomplete.
    InvalidBundlePath(String),
    /// Copying or replacing `~/Library/Screen Savers/PlokPlok.saver` failed.
    InstallError(String),
    /// Launching macOS Screen Saver System Settings failed.
    LaunchError(String),
}

impl fmt::Display for MacOsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedPlatform => {
                write!(f, "macOS screensaver integration requires macOS")
            }
            Self::InvalidBundlePath(msg) => write!(f, "invalid macOS saver bundle: {msg}"),
            Self::InstallError(msg) => write!(f, "could not install macOS screensaver: {msg}"),
            Self::LaunchError(msg) => {
                write!(f, "could not open macOS Screen Saver settings: {msg}")
            }
        }
    }
}

impl std::error::Error for MacOsError {}

/// Returns `true` when `path` refers to a `PlokPlok.saver` bundle (case-insensitive).
pub fn is_plokplok_saver_bundle(path: &Path) -> bool {
    let raw = path.to_string_lossy();
    let trimmed = raw
        .trim()
        .trim_matches('"')
        .trim_end_matches(['/', '\\'])
        .trim();
    if trimmed.is_empty() {
        return false;
    }

    let file_name = trimmed
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(trimmed)
        .to_ascii_lowercase();

    if !file_name.ends_with(".saver") {
        return false;
    }

    let stem = &file_name[..file_name.len() - 6];
    stem == "plokplok" || stem == "plokplok-saver"
}

/// Resolves the canonical per-user (`~/Library/Screen Savers/PlokPlok.saver`) and system-wide
/// (`/Library/Screen Savers/PlokPlok.saver`) bundle paths.
pub fn resolve_macos_saver_install_dirs(home_dir: Option<&Path>) -> (Option<PathBuf>, PathBuf) {
    let user_path = home_dir.map(|home| {
        home.join("Library")
            .join("Screen Savers")
            .join(MACOS_SAVER_BUNDLE_NAME)
    });
    let system_path = PathBuf::from("/Library")
        .join("Screen Savers")
        .join(MACOS_SAVER_BUNDLE_NAME);
    (user_path, system_path)
}

/// Returns prioritized, deduplicated source paths where a staged `PlokPlok.saver` bundle may
/// live alongside the running executable (e.g., inside `PlokPlok.app/Contents/Resources/`).
pub fn resolve_macos_saver_source_candidates(current_exe: &Path) -> Vec<PathBuf> {
    let mut candidates = Vec::with_capacity(4);
    let mut push_unique = |candidate: PathBuf| {
        if !candidates.contains(&candidate) {
            candidates.push(candidate);
        }
    };

    if let Some(exe_dir) = current_exe.parent() {
        // Inside `PlokPlok.app/Contents/MacOS/plokplok` -> `../Resources/PlokPlok.saver`
        if let Some(contents_dir) = exe_dir.parent() {
            push_unique(contents_dir.join("Resources").join(MACOS_SAVER_BUNDLE_NAME));
        }
        // Directly next to the executable (standalone archive / dev build)
        push_unique(exe_dir.join(MACOS_SAVER_BUNDLE_NAME));
        // Dev build in `target/<profile>/plokplok` -> `target/macos-bundle/PlokPlok.saver`
        if let Some(target_dir) = exe_dir.parent() {
            push_unique(
                target_dir
                    .join("macos-bundle")
                    .join(MACOS_SAVER_BUNDLE_NAME),
            );
        }
    }

    candidates
}

/// Parses output from `defaults -currentHost read com.apple.screensaver moduleDict` and returns
/// `true` when it references PlokPlok (`moduleName = PlokPlok` or `PlokPlok.saver`).
pub fn parse_macos_defaults_module_dict(output: &str) -> bool {
    let lower = output.to_ascii_lowercase();
    lower.contains("plokplok.saver")
        || lower.lines().any(|line| {
            let trimmed = line.trim();
            trimmed.contains("modulename") && trimmed.contains("plokplok")
        })
}

/// Validates that `path` is an existing `.saver` bundle directory containing `Contents/Info.plist`
/// and a non-empty `Contents/MacOS/PlokPlok` executable.
pub fn validate_saver_bundle_dir(path: &Path) -> Result<PathBuf, MacOsError> {
    if !is_plokplok_saver_bundle(path) {
        return Err(MacOsError::InvalidBundlePath(format!(
            "'{}' must be named '{MACOS_SAVER_BUNDLE_NAME}'",
            path.display()
        )));
    }
    if !path.is_dir() {
        return Err(MacOsError::InvalidBundlePath(format!(
            "'{}' does not exist as a directory",
            path.display()
        )));
    }

    let info_plist = path.join("Contents").join("Info.plist");
    if !info_plist.is_file() {
        return Err(MacOsError::InvalidBundlePath(format!(
            "missing '{}'",
            info_plist.display()
        )));
    }

    let executable = path
        .join("Contents")
        .join("MacOS")
        .join(MACOS_SAVER_EXECUTABLE_NAME);
    let exec_ok = std::fs::metadata(&executable).is_ok_and(|meta| meta.is_file() && meta.len() > 0);
    if !exec_ok {
        return Err(MacOsError::InvalidBundlePath(format!(
            "missing or empty executable '{}'",
            executable.display()
        )));
    }

    Ok(path.to_path_buf())
}

/// Queries the current macOS screensaver installation and best-effort active status (read-only).
pub fn query_macos_screensaver_status() -> Result<MacOsScreensaverStatus, MacOsError> {
    #[cfg(target_os = "macos")]
    {
        macos_impl::query_status()
    }
    #[cfg(not(target_os = "macos"))]
    {
        Err(MacOsError::UnsupportedPlatform)
    }
}

/// Installs `source_bundle` into `~/Library/Screen Savers/PlokPlok.saver` without root privileges.
pub fn install_macos_saver_bundle(source_bundle: &Path) -> Result<PathBuf, MacOsError> {
    let validated = validate_saver_bundle_dir(source_bundle)?;
    #[cfg(target_os = "macos")]
    {
        macos_impl::install_bundle(&validated)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = validated;
        Err(MacOsError::UnsupportedPlatform)
    }
}

/// Opens macOS Screen Saver settings via System Settings URL scheme with legacy prefPane fallback.
pub fn open_macos_screensaver_settings() -> Result<(), MacOsError> {
    #[cfg(target_os = "macos")]
    {
        macos_impl::open_settings()
    }
    #[cfg(not(target_os = "macos"))]
    {
        Err(MacOsError::UnsupportedPlatform)
    }
}

#[cfg(target_os = "macos")]
mod macos_impl {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use super::{
        MACOS_SAVER_BUNDLE_NAME, MacOsError, MacOsScreensaverStatus,
        parse_macos_defaults_module_dict, resolve_macos_saver_install_dirs,
        validate_saver_bundle_dir,
    };

    const MODERN_SETTINGS_URI: &str =
        "x-apple.systempreferences:com.apple.ScreenSaver-Settings.extension";
    const LEGACY_PREFPANE_PATH: &str =
        "/System/Library/PreferencePanes/DesktopScreenEffectsPref.prefPane";

    fn home_dir() -> Option<PathBuf> {
        std::env::var_os("HOME").map(PathBuf::from)
    }

    pub(super) fn query_status() -> Result<MacOsScreensaverStatus, MacOsError> {
        let home = home_dir();
        let (user_candidate, system_candidate) = resolve_macos_saver_install_dirs(home.as_deref());

        let user_bundle_path =
            user_candidate.filter(|path| validate_saver_bundle_dir(path).is_ok());
        let system_bundle_path =
            (validate_saver_bundle_dir(&system_candidate).is_ok()).then_some(system_candidate);
        let installed_bundle_path = user_bundle_path
            .clone()
            .or_else(|| system_bundle_path.clone());
        let is_installed = installed_bundle_path.is_some();

        let is_active = Command::new("defaults")
            .args([
                "-currentHost",
                "read",
                "com.apple.screensaver",
                "moduleDict",
            ])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| {
                let text = String::from_utf8_lossy(&out.stdout);
                parse_macos_defaults_module_dict(&text)
            });

        Ok(MacOsScreensaverStatus {
            user_bundle_path,
            system_bundle_path,
            installed_bundle_path,
            is_installed,
            is_active,
        })
    }

    fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            let target = dst.join(entry.file_name());
            if file_type.is_dir() {
                copy_dir_recursive(&entry.path(), &target)?;
            } else if file_type.is_file() {
                fs::copy(entry.path(), &target)?;
            }
        }
        Ok(())
    }

    pub(super) fn install_bundle(source_bundle: &Path) -> Result<PathBuf, MacOsError> {
        let home = home_dir().ok_or_else(|| {
            MacOsError::InstallError("HOME environment variable is not set".to_owned())
        })?;
        let (Some(dest_bundle), _) = resolve_macos_saver_install_dirs(Some(&home)) else {
            return Err(MacOsError::InstallError(
                "could not resolve ~/Library/Screen Savers directory".to_owned(),
            ));
        };
        let parent_dir = dest_bundle.parent().ok_or_else(|| {
            MacOsError::InstallError("invalid destination bundle path".to_owned())
        })?;
        fs::create_dir_all(parent_dir).map_err(|err| MacOsError::InstallError(err.to_string()))?;

        let staging = parent_dir.join(format!(
            ".{MACOS_SAVER_BUNDLE_NAME}.staging-{}",
            std::process::id()
        ));
        if staging.exists() {
            let _ = fs::remove_dir_all(&staging);
        }

        if let Err(err) = copy_dir_recursive(source_bundle, &staging) {
            let _ = fs::remove_dir_all(&staging);
            return Err(MacOsError::InstallError(err.to_string()));
        }

        if dest_bundle.exists() {
            fs::remove_dir_all(&dest_bundle).map_err(|err| {
                let _ = fs::remove_dir_all(&staging);
                MacOsError::InstallError(err.to_string())
            })?;
        }

        fs::rename(&staging, &dest_bundle).map_err(|err| {
            let _ = fs::remove_dir_all(&staging);
            MacOsError::InstallError(err.to_string())
        })?;

        Ok(dest_bundle)
    }

    pub(super) fn open_settings() -> Result<(), MacOsError> {
        let modern = Command::new("open").arg(MODERN_SETTINGS_URI).status();
        if matches!(modern, Ok(status) if status.success()) {
            return Ok(());
        }

        let legacy = Command::new("open")
            .arg(LEGACY_PREFPANE_PATH)
            .status()
            .map_err(|err| MacOsError::LaunchError(err.to_string()))?;
        if legacy.success() {
            Ok(())
        } else {
            Err(MacOsError::LaunchError(
                "macOS `open` returned a non-zero exit status".to_owned(),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_plokplok_saver_bundle_names() {
        assert!(is_plokplok_saver_bundle(Path::new(
            "/Users/alice/Library/Screen Savers/PlokPlok.saver"
        )));
        assert!(is_plokplok_saver_bundle(Path::new(
            "\"/Library/Screen Savers/PLOKPLOK.SAVER/\""
        )));
        assert!(is_plokplok_saver_bundle(Path::new(
            "target/macos-bundle/plokplok-saver.saver"
        )));

        assert!(!is_plokplok_saver_bundle(Path::new(
            "/System/Library/Screen Savers/Flurry.saver"
        )));
        assert!(!is_plokplok_saver_bundle(Path::new(
            "/Applications/PlokPlok.app"
        )));
        assert!(!is_plokplok_saver_bundle(Path::new("")));
    }

    #[test]
    fn resolves_install_dirs_and_source_candidates() {
        let home = PathBuf::from("/Users/alice");
        let (user_dir, sys_dir) = resolve_macos_saver_install_dirs(Some(&home));
        assert_eq!(
            user_dir.unwrap(),
            PathBuf::from("/Users/alice/Library/Screen Savers/PlokPlok.saver")
        );
        assert_eq!(
            sys_dir,
            PathBuf::from("/Library/Screen Savers/PlokPlok.saver")
        );

        let app_exe = PathBuf::from("/Applications/PlokPlok.app/Contents/MacOS/plokplok");
        let candidates = resolve_macos_saver_source_candidates(&app_exe);
        assert_eq!(
            candidates[0],
            PathBuf::from("/Applications/PlokPlok.app/Contents/Resources/PlokPlok.saver")
        );
        assert_eq!(
            candidates[1],
            PathBuf::from("/Applications/PlokPlok.app/Contents/MacOS/PlokPlok.saver")
        );
    }

    #[test]
    fn parses_defaults_module_dict_output() {
        let active_sample = r#"{
            moduleName = PlokPlok;
            path = "/Users/alice/Library/Screen Savers/PlokPlok.saver";
            type = 0;
        }"#;
        assert!(parse_macos_defaults_module_dict(active_sample));

        let other_sample = r#"{
            moduleName = Flurry;
            path = "/System/Library/Screen Savers/Flurry.saver";
            type = 0;
        }"#;
        assert!(!parse_macos_defaults_module_dict(other_sample));
    }
}
