//! Safe Linux X11/Wayland display detection, idle-daemon snippet generation, and XDG helpers.
//!
//! 100% safe pure Rust. Path resolution, Freedesktop `.desktop` / autostart / `xscreensaver` /
//! `swayidle` / `hypridle` generators, and atomic temp-dir installers execute deterministically
//! on every host OS so full unit and integration tests run cross-platform without root access.

use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Default Linux idle timeout in seconds (5 minutes).
pub const DEFAULT_LINUX_IDLE_TIMEOUT_SECS: u32 = 300;

/// Minimum supported Linux idle timeout in seconds (1 minute).
pub const MIN_LINUX_IDLE_TIMEOUT_SECS: u32 = 60;

/// Maximum supported Linux idle timeout in seconds (2 hours).
pub const MAX_LINUX_IDLE_TIMEOUT_SECS: u32 = 7200;

/// Desktop entry filename installed under `$XDG_DATA_HOME/applications/`.
pub const LINUX_DESKTOP_FILE_NAME: &str = "plokplok.desktop";

/// XDG autostart idle launcher filename installed under `$XDG_CONFIG_HOME/autostart/`.
pub const LINUX_AUTOSTART_FILE_NAME: &str = "plokplok-idle.desktop";

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Detected Linux display server protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxDisplayServer {
    Wayland,
    X11,
    Unknown,
}

impl fmt::Display for LinuxDisplayServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wayland => write!(f, "Wayland"),
            Self::X11 => write!(f, "X11"),
            Self::Unknown => write!(f, "Unknown"),
        }
    }
}

/// Supported Linux idle-trigger backends for launching `plokplok-screensaver`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxIdleBackend {
    XScreensaver,
    Swayidle,
    Hypridle,
    XdgAutostart,
}

impl LinuxIdleBackend {
    /// Canonical lowercase identifier for CLI/logging.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::XScreensaver => "xscreensaver",
            Self::Swayidle => "swayidle",
            Self::Hypridle => "hypridle",
            Self::XdgAutostart => "autostart",
        }
    }
}

/// Resolved user-scoped XDG directories and config paths on Linux.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinuxXdgPaths {
    pub applications_dir: PathBuf,
    pub autostart_dir: PathBuf,
    pub xscreensaver_config: PathBuf,
    pub hypridle_config: PathBuf,
}

impl LinuxXdgPaths {
    /// Full path to the user's `plokplok.desktop` application entry.
    pub fn desktop_entry_path(&self) -> PathBuf {
        self.applications_dir.join(LINUX_DESKTOP_FILE_NAME)
    }

    /// Full path to the user's `plokplok-idle.desktop` XDG autostart entry.
    pub fn autostart_entry_path(&self) -> PathBuf {
        self.autostart_dir.join(LINUX_AUTOSTART_FILE_NAME)
    }
}

/// Current Linux desktop & idle-daemon integration status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinuxIntegrationStatus {
    pub display_server: LinuxDisplayServer,
    pub desktop_entry_installed: bool,
    pub autostart_entry_installed: bool,
    pub detected_idle_daemons: Vec<LinuxIdleBackend>,
    pub recommended_backend: LinuxIdleBackend,
}

/// Structured error returned by Linux OS integration helpers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinuxOsError {
    /// Called live OS inspection on a non-Linux platform.
    UnsupportedPlatform,
    /// Provided executable path is empty or contains disallowed control characters.
    InvalidExecutable(String),
    /// Could not resolve user home / XDG directories.
    MissingHomeDirectory,
    /// Filesystem I/O failure while reading or atomically writing XDG files.
    IoError(String),
}

impl fmt::Display for LinuxOsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedPlatform => {
                write!(f, "Linux screensaver integration requires Linux")
            }
            Self::InvalidExecutable(msg) => write!(f, "invalid executable command: {msg}"),
            Self::MissingHomeDirectory => {
                write!(f, "could not locate user home directory (HOME is unset)")
            }
            Self::IoError(msg) => write!(f, "Linux integration I/O error: {msg}"),
        }
    }
}

impl std::error::Error for LinuxOsError {}

/// Clamps an idle timeout value to `60..=7200` seconds.
pub const fn clamp_idle_timeout_secs(secs: u32) -> u32 {
    if secs < MIN_LINUX_IDLE_TIMEOUT_SECS {
        MIN_LINUX_IDLE_TIMEOUT_SECS
    } else if secs > MAX_LINUX_IDLE_TIMEOUT_SECS {
        MAX_LINUX_IDLE_TIMEOUT_SECS
    } else {
        secs
    }
}

/// Validates that an executable command/path is non-empty and free of control characters
/// (`\n`, `\r`, `\0`, etc.) to prevent desktop-entry or shell-config injection.
pub fn validate_exec_path(exec_path: &str) -> Result<&str, LinuxOsError> {
    let trimmed = exec_path.trim();
    if trimmed.is_empty() {
        return Err(LinuxOsError::InvalidExecutable(
            "executable path cannot be empty".to_owned(),
        ));
    }
    if trimmed.chars().any(char::is_control) {
        return Err(LinuxOsError::InvalidExecutable(
            "executable path must not contain newlines or control characters".to_owned(),
        ));
    }
    Ok(trimmed)
}

/// Deterministically classifies the active Linux display server from environment values.
pub fn detect_display_server_from_env(
    xdg_session_type: Option<&str>,
    wayland_display: Option<&str>,
    x11_display: Option<&str>,
) -> LinuxDisplayServer {
    fn non_empty(val: Option<&str>) -> Option<&str> {
        val.map(str::trim).filter(|s| !s.is_empty())
    }

    if non_empty(wayland_display).is_some()
        || non_empty(xdg_session_type).is_some_and(|v| v.eq_ignore_ascii_case("wayland"))
    {
        return LinuxDisplayServer::Wayland;
    }

    if non_empty(x11_display).is_some()
        || non_empty(xdg_session_type).is_some_and(|v| v.eq_ignore_ascii_case("x11"))
    {
        return LinuxDisplayServer::X11;
    }

    LinuxDisplayServer::Unknown
}

/// Detects the current process's Linux display server from live environment variables.
pub fn detect_display_server() -> LinuxDisplayServer {
    let session = std::env::var("XDG_SESSION_TYPE").ok();
    let wayland = std::env::var("WAYLAND_DISPLAY").ok();
    let x11 = std::env::var("DISPLAY").ok();
    detect_display_server_from_env(session.as_deref(), wayland.as_deref(), x11.as_deref())
}

/// Recommends the best available idle-daemon backend for `display_server` given `available_tools`.
pub fn recommend_idle_backend(
    display_server: LinuxDisplayServer,
    available_tools: &[&str],
) -> LinuxIdleBackend {
    let has = |tool: &str| {
        available_tools
            .iter()
            .any(|&t| t.eq_ignore_ascii_case(tool))
    };

    match display_server {
        LinuxDisplayServer::Wayland => {
            if has("hypridle") {
                LinuxIdleBackend::Hypridle
            } else if has("swayidle") {
                LinuxIdleBackend::Swayidle
            } else {
                LinuxIdleBackend::XdgAutostart
            }
        }
        LinuxDisplayServer::X11 => {
            if has("xscreensaver") {
                LinuxIdleBackend::XScreensaver
            } else {
                LinuxIdleBackend::XdgAutostart
            }
        }
        LinuxDisplayServer::Unknown => {
            if has("hypridle") {
                LinuxIdleBackend::Hypridle
            } else if has("swayidle") {
                LinuxIdleBackend::Swayidle
            } else if has("xscreensaver") {
                LinuxIdleBackend::XScreensaver
            } else {
                LinuxIdleBackend::XdgAutostart
            }
        }
    }
}

/// Quotes an executable path per the Freedesktop Desktop Entry Specification (`Exec=` key).
///
/// Simple unquoted tokens like `plokplok` or `/usr/bin/plokplok-screensaver` are returned as-is;
/// paths containing whitespace or reserved characters are double-quoted with `\"`, `\\`, `` \` ``,
/// and `\$` escaped. Control characters are stripped if called directly without prior validation.
pub fn quote_desktop_exec(path: &str) -> String {
    let cleaned: String = path.trim().chars().filter(|c| !c.is_control()).collect();
    if cleaned.is_empty() {
        return String::new();
    }

    let needs_quotes = cleaned.chars().any(|c| {
        matches!(
            c,
            ' ' | '\t'
                | '"'
                | '\''
                | '\\'
                | '>'
                | '<'
                | '~'
                | '|'
                | '&'
                | ';'
                | '$'
                | '*'
                | '?'
                | '#'
                | '('
                | ')'
                | '`'
        )
    });

    if !needs_quotes {
        return cleaned;
    }

    let mut out = String::with_capacity(cleaned.len() + 2);
    out.push('"');
    for ch in cleaned.chars() {
        match ch {
            '"' | '`' | '$' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

/// Quotes a command safely for POSIX single-quoted shell arguments (used in `swayidle` commands).
fn quote_posix_single(input: &str) -> String {
    let cleaned: String = input.trim().chars().filter(|c| !c.is_control()).collect();
    let escaped = cleaned.replace('\'', "'\\''");
    format!("'{escaped}'")
}

/// Generates a Freedesktop Desktop Entry 1.5 file (`plokplok.desktop`) for the PlokPlok GUI.
pub fn generate_desktop_entry(gui_exec: &str) -> String {
    let exec = quote_desktop_exec(gui_exec);
    format!(
        "[Desktop Entry]\n\
Version=1.5\n\
Type=Application\n\
Name=PlokPlok\n\
GenericName=Clock Screensaver\n\
Comment=Minimalist flip clock screensaver\n\
Exec={exec}\n\
Icon=plokplok\n\
Terminal=false\n\
Categories=Utility;Clock;\n\
StartupWMClass=plokplok\n"
    )
}

/// Generates a `~/.xscreensaver` `programs:` entry invoking `plokplok-screensaver`.
pub fn generate_xscreensaver_entry(screensaver_exec: &str) -> String {
    let exec = quote_desktop_exec(screensaver_exec);
    format!("  \"PlokPlok\"  {exec} \\n\\\n")
}

/// Generates a Wayland `swayidle` command invoking `plokplok-screensaver` after `timeout_secs`.
pub fn generate_swayidle_command(screensaver_exec: &str, timeout_secs: u32) -> String {
    let clamped = clamp_idle_timeout_secs(timeout_secs);
    let quoted_cmd = quote_posix_single(screensaver_exec);
    format!("swayidle -w timeout {clamped} {quoted_cmd}")
}

/// Generates a Wayland `hypridle.conf` `listener` block invoking `plokplok-screensaver`.
pub fn generate_hypridle_snippet(screensaver_exec: &str, timeout_secs: u32) -> String {
    let clamped = clamp_idle_timeout_secs(timeout_secs);
    let exec = quote_desktop_exec(screensaver_exec);
    format!(
        "listener {{\n\
    timeout = {clamped}\n\
    on-timeout = {exec}\n\
}}\n"
    )
}

/// Generates an XDG Autostart `[Desktop Entry]` (`plokplok-idle.desktop`) that starts the
/// selected idle trigger cleanly on user login without requiring root privileges.
pub fn generate_autostart_desktop_entry(
    screensaver_exec: &str,
    timeout_secs: u32,
    backend: LinuxIdleBackend,
) -> String {
    let exec_line = match backend {
        LinuxIdleBackend::Hypridle => "hypridle".to_owned(),
        LinuxIdleBackend::XScreensaver => "xscreensaver -no-splash".to_owned(),
        LinuxIdleBackend::Swayidle | LinuxIdleBackend::XdgAutostart => {
            generate_swayidle_command(screensaver_exec, timeout_secs)
        }
    };

    format!(
        "[Desktop Entry]\n\
Version=1.5\n\
Type=Application\n\
Name=PlokPlok Idle Watcher\n\
Comment=Start PlokPlok clock screensaver when idle\n\
Exec={exec_line}\n\
Icon=plokplok\n\
Terminal=false\n\
X-GNOME-Autostart-enabled=true\n"
    )
}

/// Resolves user-scoped XDG directories from `home_dir` and optional `XDG_CONFIG_HOME` /
/// `XDG_DATA_HOME` overrides (ignoring empty env values per the XDG Base Directory Spec).
pub fn resolve_linux_xdg_paths(
    home_dir: &Path,
    xdg_config_home: Option<&Path>,
    xdg_data_home: Option<&Path>,
) -> LinuxXdgPaths {
    let non_empty_path = |opt: Option<&Path>| {
        opt.filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
    };

    let config_home = non_empty_path(xdg_config_home).unwrap_or_else(|| home_dir.join(".config"));
    let data_home =
        non_empty_path(xdg_data_home).unwrap_or_else(|| home_dir.join(".local").join("share"));

    LinuxXdgPaths {
        applications_dir: data_home.join("applications"),
        autostart_dir: config_home.join("autostart"),
        xscreensaver_config: home_dir.join(".xscreensaver"),
        hypridle_config: config_home.join("hypr").join("hypridle.conf"),
    }
}

/// Evaluates Linux integration status against an explicit [`LinuxXdgPaths`], display server,
/// and detected tool list (deterministic & cross-platform testable).
pub fn query_linux_integration_status_in(
    paths: &LinuxXdgPaths,
    display_server: LinuxDisplayServer,
    available_tools: &[&str],
) -> LinuxIntegrationStatus {
    let mut detected = Vec::new();
    for (tool, backend) in [
        ("hypridle", LinuxIdleBackend::Hypridle),
        ("swayidle", LinuxIdleBackend::Swayidle),
        ("xscreensaver", LinuxIdleBackend::XScreensaver),
    ] {
        if available_tools
            .iter()
            .any(|&t| t.eq_ignore_ascii_case(tool))
        {
            detected.push(backend);
        }
    }

    let recommended_backend = recommend_idle_backend(display_server, available_tools);

    LinuxIntegrationStatus {
        display_server,
        desktop_entry_installed: paths.desktop_entry_path().is_file(),
        autostart_entry_installed: paths.autostart_entry_path().is_file(),
        detected_idle_daemons: detected,
        recommended_backend,
    }
}

/// Atomically writes `content` to `dest_path` using a unique same-directory temporary file.
fn atomic_write_file(dest_path: &Path, content: &str) -> Result<(), LinuxOsError> {
    let parent = dest_path.parent().ok_or_else(|| {
        LinuxOsError::IoError(format!(
            "destination '{}' has no parent directory",
            dest_path.display()
        ))
    })?;
    fs::create_dir_all(parent).map_err(|err| LinuxOsError::IoError(err.to_string()))?;

    let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let file_name = dest_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("plokplok");
    let temp_path = parent.join(format!(".{file_name}.tmp-{}-{seq}", std::process::id()));

    let write_res = (|| -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&temp_path);
        return Err(LinuxOsError::IoError(err.to_string()));
    }

    if let Err(err) = fs::rename(&temp_path, dest_path) {
        let _ = fs::remove_file(&temp_path);
        return Err(LinuxOsError::IoError(err.to_string()));
    }

    Ok(())
}

/// Installs `plokplok.desktop` atomically inside `paths.applications_dir` (zero root required).
pub fn install_desktop_entry_in(
    paths: &LinuxXdgPaths,
    gui_exec: &str,
) -> Result<PathBuf, LinuxOsError> {
    let valid_exec = validate_exec_path(gui_exec)?;
    let content = generate_desktop_entry(valid_exec);
    let dest = paths.desktop_entry_path();
    atomic_write_file(&dest, &content)?;
    Ok(dest)
}

/// Installs `plokplok-idle.desktop` atomically inside `paths.autostart_dir` (zero root required).
pub fn install_autostart_idle_in(
    paths: &LinuxXdgPaths,
    screensaver_exec: &str,
    timeout_secs: u32,
    backend: LinuxIdleBackend,
) -> Result<PathBuf, LinuxOsError> {
    let valid_exec = validate_exec_path(screensaver_exec)?;
    let content = generate_autostart_desktop_entry(valid_exec, timeout_secs, backend);
    let dest = paths.autostart_entry_path();
    atomic_write_file(&dest, &content)?;
    Ok(dest)
}

/// Removes `plokplok-idle.desktop` from `paths.autostart_dir`. Returns `Ok(true)` if removed or
/// `Ok(false)` if it did not exist.
pub fn remove_autostart_idle_in(paths: &LinuxXdgPaths) -> Result<bool, LinuxOsError> {
    let dest = paths.autostart_entry_path();
    if !dest.exists() {
        return Ok(false);
    }
    fs::remove_file(&dest).map_err(|err| LinuxOsError::IoError(err.to_string()))?;
    Ok(true)
}

/// Queries live Linux desktop/idle-daemon integration status on `#[cfg(target_os = "linux")]`.
pub fn query_linux_integration_status() -> Result<LinuxIntegrationStatus, LinuxOsError> {
    #[cfg(target_os = "linux")]
    {
        linux_impl::query_status()
    }
    #[cfg(not(target_os = "linux"))]
    {
        Err(LinuxOsError::UnsupportedPlatform)
    }
}

#[cfg(target_os = "linux")]
mod linux_impl {
    use std::path::PathBuf;

    use super::{
        LinuxIntegrationStatus, LinuxOsError, detect_display_server,
        query_linux_integration_status_in, resolve_linux_xdg_paths,
    };

    fn is_executable_in_path(binary: &str) -> bool {
        let Some(path_var) = std::env::var_os("PATH") else {
            return false;
        };
        std::env::split_paths(&path_var).any(|dir| dir.join(binary).is_file())
    }

    pub(super) fn query_status() -> Result<LinuxIntegrationStatus, LinuxOsError> {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or(LinuxOsError::MissingHomeDirectory)?;
        let xdg_config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
        let xdg_data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
        let paths = resolve_linux_xdg_paths(&home, xdg_config.as_deref(), xdg_data.as_deref());

        let mut tools: Vec<&str> = Vec::new();
        for tool in ["hypridle", "swayidle", "xscreensaver"] {
            if is_executable_in_path(tool) {
                tools.push(tool);
            }
        }

        let display_server = detect_display_server();
        Ok(query_linux_integration_status_in(
            &paths,
            display_server,
            &tools,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_display_server_from_env_precedence() {
        assert_eq!(
            detect_display_server_from_env(Some("wayland"), Some("wayland-0"), Some(":0")),
            LinuxDisplayServer::Wayland
        );
        assert_eq!(
            detect_display_server_from_env(None, Some("wayland-1"), None),
            LinuxDisplayServer::Wayland
        );
        assert_eq!(
            detect_display_server_from_env(Some("x11"), None, Some(":0")),
            LinuxDisplayServer::X11
        );
        assert_eq!(
            detect_display_server_from_env(None, Some("  "), Some(":1")),
            LinuxDisplayServer::X11
        );
        assert_eq!(
            detect_display_server_from_env(Some("tty"), None, None),
            LinuxDisplayServer::Unknown
        );
    }

    #[test]
    fn recommends_idle_backend_by_display_server_and_installed_tools() {
        assert_eq!(
            recommend_idle_backend(LinuxDisplayServer::Wayland, &["swayidle", "hypridle"]),
            LinuxIdleBackend::Hypridle
        );
        assert_eq!(
            recommend_idle_backend(LinuxDisplayServer::Wayland, &["swayidle"]),
            LinuxIdleBackend::Swayidle
        );
        assert_eq!(
            recommend_idle_backend(LinuxDisplayServer::Wayland, &["xscreensaver"]),
            LinuxIdleBackend::XdgAutostart
        );
        assert_eq!(
            recommend_idle_backend(LinuxDisplayServer::X11, &["xscreensaver"]),
            LinuxIdleBackend::XScreensaver
        );
        assert_eq!(
            recommend_idle_backend(LinuxDisplayServer::X11, &[]),
            LinuxIdleBackend::XdgAutostart
        );
    }

    #[test]
    fn clamps_timeouts_and_quotes_exec_safely() {
        assert_eq!(clamp_idle_timeout_secs(5), MIN_LINUX_IDLE_TIMEOUT_SECS);
        assert_eq!(clamp_idle_timeout_secs(300), 300);
        assert_eq!(clamp_idle_timeout_secs(99_999), MAX_LINUX_IDLE_TIMEOUT_SECS);

        assert_eq!(
            quote_desktop_exec("/usr/bin/plokplok-screensaver"),
            "/usr/bin/plokplok-screensaver"
        );
        assert_eq!(
            quote_desktop_exec("/home/alice/My Apps/plokplok"),
            "\"/home/alice/My Apps/plokplok\""
        );
        assert!(matches!(
            validate_exec_path("plokplok\nExec=evil"),
            Err(LinuxOsError::InvalidExecutable(_))
        ));
        assert!(matches!(
            validate_exec_path("   "),
            Err(LinuxOsError::InvalidExecutable(_))
        ));
    }

    #[test]
    fn generates_valid_desktop_and_idle_daemon_snippets() {
        let desktop = generate_desktop_entry("/usr/bin/plokplok");
        assert!(desktop.starts_with("[Desktop Entry]\n"));
        assert!(desktop.contains("Exec=/usr/bin/plokplok\n"));
        assert!(desktop.contains("Icon=plokplok\n"));
        assert!(desktop.contains("StartupWMClass=plokplok\n"));

        let xss = generate_xscreensaver_entry("/usr/bin/plokplok-screensaver");
        assert!(xss.contains("\"PlokPlok\""));
        assert!(xss.contains("/usr/bin/plokplok-screensaver"));

        let sway = generate_swayidle_command("/usr/bin/plokplok-screensaver", 10);
        assert_eq!(
            sway,
            "swayidle -w timeout 60 '/usr/bin/plokplok-screensaver'"
        );

        let hypr = generate_hypridle_snippet("/usr/bin/plokplok-screensaver", 600);
        assert!(hypr.contains("listener {"));
        assert!(hypr.contains("timeout = 600"));
        assert!(hypr.contains("on-timeout = /usr/bin/plokplok-screensaver"));

        let autostart = generate_autostart_desktop_entry(
            "/usr/bin/plokplok-screensaver",
            300,
            LinuxIdleBackend::Swayidle,
        );
        assert!(autostart.contains("X-GNOME-Autostart-enabled=true"));
        assert!(autostart.contains("Exec=swayidle -w timeout 300 '/usr/bin/plokplok-screensaver'"));
    }

    #[test]
    fn resolves_xdg_paths_with_fallbacks_and_overrides() {
        let home = PathBuf::from("/home/alice");
        let defaults = resolve_linux_xdg_paths(&home, None, Some(Path::new("")));
        assert_eq!(
            defaults.applications_dir,
            PathBuf::from("/home/alice/.local/share/applications")
        );
        assert_eq!(
            defaults.autostart_dir,
            PathBuf::from("/home/alice/.config/autostart")
        );

        let custom = resolve_linux_xdg_paths(
            &home,
            Some(Path::new("/custom/cfg")),
            Some(Path::new("/custom/data")),
        );
        assert_eq!(
            custom.desktop_entry_path(),
            PathBuf::from("/custom/data/applications/plokplok.desktop")
        );
        assert_eq!(
            custom.autostart_entry_path(),
            PathBuf::from("/custom/cfg/autostart/plokplok-idle.desktop")
        );
    }
}
