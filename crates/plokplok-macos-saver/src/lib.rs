//! Pure-Rust macOS `ScreenSaverView` (`.saver`) integration crate for PlokPlok.
//!
//! Cross-platform bundle metadata (`bundle`) and rendering/scheduling (`driver`) compile and test
//! on Windows, Linux, and macOS. Objective-C / AppKit FFI (`macos_view`) is gated strictly behind
//! `#[cfg(target_os = "macos")]` so workspace builds, lints, and tests succeed cleanly everywhere.

pub mod bundle;
pub mod driver;

#[cfg(target_os = "macos")]
pub mod macos_view;

pub use bundle::{
    BundleValidationError, BundleValidationReport, MACOS_MIN_SYSTEM_VERSION, MACOS_SAVER_BUNDLE_ID,
    MACOS_SAVER_BUNDLE_NAME, MACOS_SAVER_EXECUTABLE, MACOS_SAVER_PRINCIPAL_CLASS,
    SaverBundleMetadata, escape_xml, generate_info_plist, validate_saver_bundle,
};
pub use driver::{
    ANIMATION_INTERVAL_MS, ANIMATION_INTERVAL_SECS, MAX_BACKING_DIMENSION, PREVIEW_IDLE_CAP_SECS,
    SaverFrameOutput, SaverRenderDriver, compute_idle_interval_secs, duration_until_next_tick,
};

use plokplok_core::APP_NAME;
use plokplok_render::renderer_info;

#[cfg(target_os = "macos")]
mod platform {
    pub(crate) const TARGET_KIND: &str = "macos-screensaver";
}

#[cfg(not(target_os = "macos"))]
mod platform {
    pub(crate) const TARGET_KIND: &str = "cross-platform-stub";
}

/// Returns the active compile-time platform target kind for the macOS saver crate.
pub fn platform_target() -> &'static str {
    platform::TARGET_KIND
}

/// Returns a descriptive identifier for the macOS saver crate wired to core and render crates.
pub fn saver_info() -> String {
    format!(
        "{APP_NAME} macOS Saver [{}] ({})",
        platform_target(),
        renderer_info()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saver_info_links_core_and_render() {
        let info = saver_info();
        assert!(info.contains(APP_NAME));
        assert!(info.contains(platform_target()));
        assert!(info.contains(&renderer_info()));
    }
}
