//! Configuration UI launcher for Windows `.scr` `/c` and no-arg invocations.
//!
//! Resolves the sibling or installed `plokplok` management GUI executable cleanly without
//! modifying `config.toml` or invoking shell interpolation.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::runtime::RuntimeError;

const GUI_BINARY_NAME: &str = if cfg!(windows) {
    "plokplok.exe"
} else {
    "plokplok"
};

/// Returns prioritized candidate paths for locating the PlokPlok management GUI executable.
pub fn resolve_gui_executable_candidates(
    current_exe: &Path,
    local_app_data: Option<&Path>,
    program_files: Option<&Path>,
) -> Vec<PathBuf> {
    let mut candidates = Vec::with_capacity(4);

    if let Some(dir) = current_exe.parent() {
        let sibling = dir.join(GUI_BINARY_NAME);
        if !candidates.contains(&sibling) {
            candidates.push(sibling);
        }
    }

    if let Some(local) = local_app_data {
        let per_user = local.join("Programs").join("PlokPlok").join("plokplok.exe");
        if !candidates.contains(&per_user) {
            candidates.push(per_user);
        }
    }

    if let Some(pf) = program_files {
        let machine_wide = pf.join("PlokPlok").join("plokplok.exe");
        if !candidates.contains(&machine_wide) {
            candidates.push(machine_wide);
        }
    }

    candidates.push(PathBuf::from(GUI_BINARY_NAME));
    candidates
}

/// Launches the PlokPlok management GUI in response to `/c` (or `.scr` double-click).
pub fn launch_configuration_ui(_parent_hwnd: Option<usize>) -> Result<(), RuntimeError> {
    let current_exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from(GUI_BINARY_NAME));
    let local_app_data = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let program_files = std::env::var_os("ProgramFiles").map(PathBuf::from);

    let candidates = resolve_gui_executable_candidates(
        &current_exe,
        local_app_data.as_deref(),
        program_files.as_deref(),
    );

    let selected = candidates
        .iter()
        .find(|path| path.is_file())
        .cloned()
        .unwrap_or_else(|| PathBuf::from(GUI_BINARY_NAME));

    Command::new(&selected).spawn().map_err(|err| {
        RuntimeError::ConfigUiUnavailable(format!(
            "PlokPlok settings app ('{}') could not be started: {err}",
            selected.display()
        ))
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prioritizes_sibling_then_install_dirs_then_path_fallback() {
        let current = PathBuf::from("C:/Windows/System32/PlokPlok.scr");
        let local = PathBuf::from("C:/Users/Alice/AppData/Local");
        let pf = PathBuf::from("C:/Program Files");

        let candidates = resolve_gui_executable_candidates(&current, Some(&local), Some(&pf));
        assert_eq!(candidates.len(), 4);
        assert_eq!(
            candidates[0],
            PathBuf::from("C:/Windows/System32").join(GUI_BINARY_NAME)
        );
        assert_eq!(
            candidates[1],
            PathBuf::from("C:/Users/Alice/AppData/Local/Programs/PlokPlok/plokplok.exe")
        );
        assert_eq!(
            candidates[2],
            PathBuf::from("C:/Program Files/PlokPlok/plokplok.exe")
        );
        assert_eq!(candidates[3], PathBuf::from(GUI_BINARY_NAME));
    }

    #[test]
    fn handles_missing_env_dirs_gracefully() {
        let current = PathBuf::from("/opt/plokplok/plokplok-screensaver");
        let candidates = resolve_gui_executable_candidates(&current, None, None);
        assert_eq!(candidates.len(), 2);
        assert_eq!(
            candidates[0],
            PathBuf::from("/opt/plokplok").join(GUI_BINARY_NAME)
        );
        assert_eq!(candidates[1], PathBuf::from(GUI_BINARY_NAME));
    }
}
