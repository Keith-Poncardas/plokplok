//! Safe Windows Screen Saver status query, registration, and settings launch helpers.
//!
//! Pure `.scr` path classification, validation, and candidate resolution compile and run on all
//! platforms; Win32 Registry (`HKCU\Control Panel\Desktop`) and `SystemParametersInfoW` calls are
//! isolated under `#[cfg(windows)]` with zero administrator elevation required.

use std::fmt;
use std::path::{Path, PathBuf};

/// Current Windows per-user screensaver status returned by [`query_windows_screensaver_status`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsScreensaverStatus {
    /// Whether Windows reports screensavers as currently enabled (`SPI_GETSCREENSAVEACTIVE`).
    pub is_active: bool,
    /// Configured OS idle timeout in seconds (`SPI_GETSCREENSAVETIMEOUT`), if available.
    pub timeout_seconds: Option<u32>,
    /// Value stored in `HKCU\Control Panel\Desktop\SCRNSAVE.EXE`, if configured.
    pub configured_scr_path: Option<PathBuf>,
    /// `true` iff screensavers are active AND `SCRNSAVE.EXE` points to PlokPlok.
    pub is_plokplok_active: bool,
}

/// Structured error for Windows screensaver OS integration helpers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowsOsError {
    /// Called on a non-Windows platform.
    UnsupportedPlatform,
    /// Supplied `.scr` path is invalid, missing, or does not end in `.scr`.
    InvalidScrPath(String),
    /// Reading or writing `HKCU\Control Panel\Desktop` failed.
    RegistryError(String),
    /// `SystemParametersInfoW` call failed.
    SystemApiError(String),
    /// Launching Windows Screen Saver Settings failed.
    LaunchError(String),
}

impl fmt::Display for WindowsOsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedPlatform => {
                write!(f, "Windows screensaver integration requires Windows")
            }
            Self::InvalidScrPath(msg) => write!(f, "invalid screensaver file path: {msg}"),
            Self::RegistryError(msg) => write!(f, "Windows registry error: {msg}"),
            Self::SystemApiError(msg) => write!(f, "Windows system parameters error: {msg}"),
            Self::LaunchError(msg) => {
                write!(f, "could not open Windows Screen Saver Settings: {msg}")
            }
        }
    }
}

impl std::error::Error for WindowsOsError {}

/// Returns `true` when `path` refers to a PlokPlok `.scr` binary (supporting quotes and 8.3 names).
pub fn is_plokplok_scr_path(path: &Path) -> bool {
    let raw = path.to_string_lossy();
    let trimmed = raw.trim().trim_matches('"').trim();
    if trimmed.is_empty() {
        return false;
    }

    // Handle both Windows `\` and POSIX `/` separators deterministically across all platforms.
    let file_name = trimmed
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(trimmed)
        .to_ascii_lowercase();

    if !file_name.ends_with(".scr") {
        return false;
    }

    let stem = &file_name[..file_name.len() - 4];
    stem == "plokplok" || stem == "plokplok-screensaver" || stem.starts_with("plokpl~")
}

/// Validates that `path` has a `.scr` extension and exists as a regular file on disk.
pub fn validate_scr_registration_path(path: &Path) -> Result<PathBuf, WindowsOsError> {
    let has_scr_ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("scr"));

    if !has_scr_ext {
        return Err(WindowsOsError::InvalidScrPath(format!(
            "'{}' must have a .scr file extension",
            path.display()
        )));
    }

    if !path.is_file() {
        return Err(WindowsOsError::InvalidScrPath(format!(
            "'{}' does not exist on disk",
            path.display()
        )));
    }

    Ok(path.to_path_buf())
}

/// Returns prioritized candidate paths where `PlokPlok.scr` may be installed on Windows.
pub fn resolve_installed_scr_candidates(
    current_exe: &Path,
    local_app_data: Option<&Path>,
    program_files: Option<&Path>,
    system_root: Option<&Path>,
) -> Vec<PathBuf> {
    let mut candidates = Vec::with_capacity(4);

    if let Some(dir) = current_exe.parent() {
        let sibling = dir.join("PlokPlok.scr");
        if !candidates.contains(&sibling) {
            candidates.push(sibling);
        }
    }

    if let Some(local) = local_app_data {
        let per_user = local.join("Programs").join("PlokPlok").join("PlokPlok.scr");
        if !candidates.contains(&per_user) {
            candidates.push(per_user);
        }
    }

    if let Some(pf) = program_files {
        let machine_wide = pf.join("PlokPlok").join("PlokPlok.scr");
        if !candidates.contains(&machine_wide) {
            candidates.push(machine_wide);
        }
    }

    if let Some(sys_root) = system_root {
        let sys32 = sys_root.join("System32").join("PlokPlok.scr");
        if !candidates.contains(&sys32) {
            candidates.push(sys32);
        }
    }

    candidates
}

/// Locates an installed `PlokPlok.scr` binary on disk using standard Windows install locations.
pub fn resolve_installed_scr_path() -> Option<PathBuf> {
    let current_exe = std::env::current_exe().ok()?;
    let local_app_data = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let program_files = std::env::var_os("ProgramFiles").map(PathBuf::from);
    let system_root = std::env::var_os("SystemRoot").map(PathBuf::from);

    resolve_installed_scr_candidates(
        &current_exe,
        local_app_data.as_deref(),
        program_files.as_deref(),
        system_root.as_deref(),
    )
    .into_iter()
    .find(|candidate| candidate.is_file())
}

/// Queries the current per-user Windows screensaver status without mutating any OS setting.
pub fn query_windows_screensaver_status() -> Result<WindowsScreensaverStatus, WindowsOsError> {
    #[cfg(windows)]
    {
        win32_impl::query_status()
    }
    #[cfg(not(windows))]
    {
        Err(WindowsOsError::UnsupportedPlatform)
    }
}

/// Registers `scr_path` as the active per-user Windows screensaver (`HKCU\Control Panel\Desktop`).
///
/// Requires zero administrator elevation and preserves any existing non-zero OS idle timeout.
pub fn register_windows_screensaver(scr_path: &Path) -> Result<(), WindowsOsError> {
    let validated = validate_scr_registration_path(scr_path)?;
    #[cfg(windows)]
    {
        win32_impl::register_scr(&validated)
    }
    #[cfg(not(windows))]
    {
        let _ = validated;
        Err(WindowsOsError::UnsupportedPlatform)
    }
}

/// Opens the built-in Windows Screen Saver Settings dialog (`control.exe desk.cpl,,@screensaver`).
pub fn open_windows_screensaver_settings() -> Result<(), WindowsOsError> {
    #[cfg(windows)]
    {
        win32_impl::open_settings()
    }
    #[cfg(not(windows))]
    {
        Err(WindowsOsError::UnsupportedPlatform)
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod win32_impl {
    use std::ffi::{OsStr, OsString, c_void};
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Foundation::{BOOL, ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ, RegCloseKey,
        RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETSCREENSAVEACTIVE, SPI_GETSCREENSAVETIMEOUT, SPI_SETSCREENSAVEACTIVE,
        SPI_SETSCREENSAVETIMEOUT, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SystemParametersInfoW,
    };

    use super::{WindowsOsError, WindowsScreensaverStatus, is_plokplok_scr_path};

    const DESKTOP_SUBKEY: &str = "Control Panel\\Desktop";
    const SCRNSAVE_VALUE: &str = "SCRNSAVE.EXE";
    const DEFAULT_FALLBACK_TIMEOUT_SECS: u32 = 600;

    /// RAII wrapper guaranteeing `RegCloseKey` runs on every return path.
    struct RegKeyGuard(HKEY);

    impl Drop for RegKeyGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: `self.0` is an open registry key returned by `RegOpenKeyExW`.
                unsafe {
                    RegCloseKey(self.0);
                }
            }
        }
    }

    fn encode_wide_null(text: &OsStr) -> Vec<u16> {
        text.encode_wide().chain(std::iter::once(0)).collect()
    }

    fn open_desktop_key(access: u32) -> Result<RegKeyGuard, WindowsOsError> {
        let subkey = encode_wide_null(OsStr::new(DESKTOP_SUBKEY));
        let mut hkey: HKEY = null_mut();
        // SAFETY: `subkey` is NUL-terminated UTF-16 and `hkey` receives the opened handle.
        let status =
            unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, access, &mut hkey) };
        if status != ERROR_SUCCESS {
            return Err(WindowsOsError::RegistryError(format!(
                "failed to open HKCU\\{DESKTOP_SUBKEY} (Win32 error {status})"
            )));
        }
        Ok(RegKeyGuard(hkey))
    }

    fn read_scrnsave_exe() -> Result<Option<PathBuf>, WindowsOsError> {
        let key = open_desktop_key(KEY_QUERY_VALUE)?;
        let value_name = encode_wide_null(OsStr::new(SCRNSAVE_VALUE));
        let mut value_type: u32 = 0;
        let mut byte_len: u32 = 0;

        // SAFETY: Querying required buffer length with null data pointer.
        let first = unsafe {
            RegQueryValueExW(
                key.0,
                value_name.as_ptr(),
                null(),
                &mut value_type,
                null_mut(),
                &mut byte_len,
            )
        };

        if first == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        if first != ERROR_SUCCESS {
            return Err(WindowsOsError::RegistryError(format!(
                "failed to query {SCRNSAVE_VALUE} size (Win32 error {first})"
            )));
        }
        if byte_len == 0 {
            return Ok(None);
        }

        let u16_len = (byte_len as usize).div_ceil(2);
        let mut buffer = vec![0_u16; u16_len];
        let mut actual_bytes = (buffer.len() * 2) as u32;

        // SAFETY: `buffer` has `actual_bytes` writable bytes matching the queried registry value.
        let second = unsafe {
            RegQueryValueExW(
                key.0,
                value_name.as_ptr(),
                null(),
                &mut value_type,
                buffer.as_mut_ptr().cast::<u8>(),
                &mut actual_bytes,
            )
        };
        if second != ERROR_SUCCESS {
            return Err(WindowsOsError::RegistryError(format!(
                "failed to read {SCRNSAVE_VALUE} (Win32 error {second})"
            )));
        }

        let valid_units = (actual_bytes as usize / 2).min(buffer.len());
        let slice = &buffer[..valid_units];
        let trimmed_end = slice
            .iter()
            .rposition(|&unit| unit != 0)
            .map_or(0, |pos| pos + 1);
        if trimmed_end == 0 {
            return Ok(None);
        }

        Ok(Some(PathBuf::from(OsString::from_wide(
            &slice[..trimmed_end],
        ))))
    }

    pub(super) fn query_status() -> Result<WindowsScreensaverStatus, WindowsOsError> {
        let configured_scr_path = read_scrnsave_exe()?;

        let mut active_raw: BOOL = 0;
        // SAFETY: `active_raw` is a valid stack `BOOL` out-parameter for `SPI_GETSCREENSAVEACTIVE`.
        let active_ok = unsafe {
            SystemParametersInfoW(
                SPI_GETSCREENSAVEACTIVE,
                0,
                (&mut active_raw as *mut BOOL).cast::<c_void>(),
                0,
            )
        };
        if active_ok == 0 {
            return Err(WindowsOsError::SystemApiError(
                "SPI_GETSCREENSAVEACTIVE failed".to_owned(),
            ));
        }

        let mut timeout_raw: u32 = 0;
        // SAFETY: `timeout_raw` is a valid stack `u32` out-parameter for `SPI_GETSCREENSAVETIMEOUT`.
        let timeout_ok = unsafe {
            SystemParametersInfoW(
                SPI_GETSCREENSAVETIMEOUT,
                0,
                (&mut timeout_raw as *mut u32).cast::<c_void>(),
                0,
            )
        };
        let timeout_seconds = if timeout_ok != 0 && timeout_raw > 0 {
            Some(timeout_raw)
        } else {
            None
        };

        let is_active = active_raw != 0;
        let is_plokplok_active = is_active
            && configured_scr_path
                .as_deref()
                .is_some_and(is_plokplok_scr_path);

        Ok(WindowsScreensaverStatus {
            is_active,
            timeout_seconds,
            configured_scr_path,
            is_plokplok_active,
        })
    }

    pub(super) fn register_scr(scr_path: &Path) -> Result<(), WindowsOsError> {
        let key = open_desktop_key(KEY_SET_VALUE)?;
        let value_name = encode_wide_null(OsStr::new(SCRNSAVE_VALUE));
        let path_wide = encode_wide_null(scr_path.as_os_str());
        let byte_len = u32::try_from(path_wide.len() * 2).map_err(|_| {
            WindowsOsError::InvalidScrPath(
                "screensaver path exceeds Win32 registry limit".to_owned(),
            )
        })?;

        // SAFETY: `value_name` and `path_wide` are NUL-terminated UTF-16 buffers of `byte_len` bytes.
        let status = unsafe {
            RegSetValueExW(
                key.0,
                value_name.as_ptr(),
                0,
                REG_SZ,
                path_wide.as_ptr().cast::<u8>(),
                byte_len,
            )
        };
        if status != ERROR_SUCCESS {
            return Err(WindowsOsError::RegistryError(format!(
                "failed to write {SCRNSAVE_VALUE} (Win32 error {status})"
            )));
        }

        let flags = SPIF_UPDATEINIFILE | SPIF_SENDCHANGE;
        // SAFETY: `SPI_SETSCREENSAVEACTIVE` takes `uiParam = 1` (enable) and null `pvParam`.
        let activated =
            unsafe { SystemParametersInfoW(SPI_SETSCREENSAVEACTIVE, 1, null_mut(), flags) };
        if activated == 0 {
            return Err(WindowsOsError::SystemApiError(
                "SPI_SETSCREENSAVEACTIVE failed".to_owned(),
            ));
        }

        let mut current_timeout: u32 = 0;
        // SAFETY: `current_timeout` is a valid stack `u32` out-parameter.
        let has_timeout = unsafe {
            SystemParametersInfoW(
                SPI_GETSCREENSAVETIMEOUT,
                0,
                (&mut current_timeout as *mut u32).cast::<c_void>(),
                0,
            )
        };
        if has_timeout == 0 || current_timeout == 0 {
            // SAFETY: Sets a sensible 10-minute default timeout only when none is configured.
            let _ = unsafe {
                SystemParametersInfoW(
                    SPI_SETSCREENSAVETIMEOUT,
                    DEFAULT_FALLBACK_TIMEOUT_SECS,
                    null_mut(),
                    flags,
                )
            };
        }

        Ok(())
    }

    pub(super) fn open_settings() -> Result<(), WindowsOsError> {
        Command::new("control.exe")
            .arg("desk.cpl,,@screensaver")
            .spawn()
            .map_err(|err| WindowsOsError::LaunchError(err.to_string()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_plokplok_scr_paths_including_quotes_and_83_short_names() {
        assert!(is_plokplok_scr_path(Path::new(
            "C:\\Windows\\System32\\PlokPlok.scr"
        )));
        assert!(is_plokplok_scr_path(Path::new(
            "\"C:\\Program Files\\PlokPlok\\PLOKPLOK.SCR\""
        )));
        assert!(is_plokplok_scr_path(Path::new(
            "C:\\PROGRA~1\\PLOKPL~1\\PLOKPL~1.SCR"
        )));
        assert!(is_plokplok_scr_path(Path::new(
            "C:/Users/Alice/AppData/Local/Programs/PlokPlok/plokplok-screensaver.scr"
        )));

        assert!(!is_plokplok_scr_path(Path::new(
            "C:\\Windows\\System32\\Mystify.scr"
        )));
        assert!(!is_plokplok_scr_path(Path::new(
            "C:\\Program Files\\PlokPlok\\plokplok.exe"
        )));
        assert!(!is_plokplok_scr_path(Path::new("")));
    }

    #[test]
    fn validates_scr_extension_and_file_existence() {
        let non_scr = std::env::current_exe().unwrap();
        assert!(matches!(
            validate_scr_registration_path(&non_scr),
            Err(WindowsOsError::InvalidScrPath(_))
        ));

        let missing = std::env::temp_dir().join("plokplok-definitely-missing-test.scr");
        assert!(matches!(
            validate_scr_registration_path(&missing),
            Err(WindowsOsError::InvalidScrPath(_))
        ));

        let temp_scr =
            std::env::temp_dir().join(format!("plokplok-test-{}.scr", std::process::id()));
        std::fs::write(&temp_scr, b"stub").unwrap();
        let validated = validate_scr_registration_path(&temp_scr).unwrap();
        assert_eq!(validated, temp_scr);
        let _ = std::fs::remove_file(&temp_scr);
    }

    #[test]
    fn resolves_installed_scr_candidates_in_priority_order() {
        let current = PathBuf::from("C:/Users/Alice/AppData/Local/Programs/PlokPlok/plokplok.exe");
        let local = PathBuf::from("C:/Users/Alice/AppData/Local");
        let pf = PathBuf::from("C:/Program Files");
        let sys = PathBuf::from("C:/Windows");

        let candidates =
            resolve_installed_scr_candidates(&current, Some(&local), Some(&pf), Some(&sys));
        assert_eq!(candidates.len(), 3); // sibling deduplicates with per-user install dir
        assert_eq!(
            candidates[0],
            PathBuf::from("C:/Users/Alice/AppData/Local/Programs/PlokPlok/PlokPlok.scr")
        );
        assert_eq!(
            candidates[1],
            PathBuf::from("C:/Program Files/PlokPlok/PlokPlok.scr")
        );
        assert_eq!(
            candidates[2],
            PathBuf::from("C:/Windows/System32/PlokPlok.scr")
        );
    }
}
