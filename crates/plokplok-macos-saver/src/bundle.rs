//! Cross-platform macOS `.saver` bundle metadata, `Info.plist` generator, and layout validator.
//!
//! Runs identically on Windows, Linux, and macOS so CI and local tests can verify macOS bundle
//! structure and plist correctness on any host OS.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/// Official macOS `.saver` bundle directory name.
pub const MACOS_SAVER_BUNDLE_NAME: &str = "PlokPlok.saver";

/// Reverse-DNS bundle identifier for `PlokPlok.saver`.
pub const MACOS_SAVER_BUNDLE_ID: &str = "io.github.keithponcardas.plokplok.saver";

/// Executable binary name inside `PlokPlok.saver/Contents/MacOS/`.
pub const MACOS_SAVER_EXECUTABLE: &str = "PlokPlok";

/// Objective-C `ScreenSaverView` subclass registered by `plokplok-macos-saver`.
pub const MACOS_SAVER_PRINCIPAL_CLASS: &str = "PlokPlokSaverView";

/// Minimum supported macOS version (Big Sur) per `project-context.md`.
pub const MACOS_MIN_SYSTEM_VERSION: &str = "11.0";

/// Standard 8-byte PNG magic header used to validate thumbnail assets.
const PNG_MAGIC: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// Canonical metadata used to render `Contents/Info.plist` for `PlokPlok.saver`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaverBundleMetadata {
    pub bundle_name: String,
    pub bundle_identifier: String,
    pub executable_name: String,
    pub principal_class: String,
    pub short_version: String,
    pub bundle_version: String,
    pub min_system_version: String,
    pub copyright: String,
}

impl Default for SaverBundleMetadata {
    fn default() -> Self {
        let version = env!("CARGO_PKG_VERSION").to_owned();
        Self {
            bundle_name: "PlokPlok".to_owned(),
            bundle_identifier: MACOS_SAVER_BUNDLE_ID.to_owned(),
            executable_name: MACOS_SAVER_EXECUTABLE.to_owned(),
            principal_class: MACOS_SAVER_PRINCIPAL_CLASS.to_owned(),
            short_version: version.clone(),
            bundle_version: version,
            min_system_version: MACOS_MIN_SYSTEM_VERSION.to_owned(),
            copyright: "Copyright © Keith Poncardas. Dual-licensed under MIT OR Apache-2.0."
                .to_owned(),
        }
    }
}

/// Summary of a validated `PlokPlok.saver` bundle layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleValidationReport {
    pub bundle_root: PathBuf,
    pub info_plist_path: PathBuf,
    pub executable_path: PathBuf,
    pub executable_bytes: u64,
    pub thumbnail_1x_path: PathBuf,
    pub thumbnail_2x_path: PathBuf,
    pub bundle_identifier: String,
    pub principal_class: String,
}

/// Structured error returned by [`validate_saver_bundle`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BundleValidationError {
    /// Bundle path is not an existing `.saver` directory.
    InvalidBundleRoot(String),
    /// `Contents/Info.plist` is missing or unreadable.
    MissingInfoPlist(PathBuf),
    /// `Contents/Info.plist` is missing a required key or has an unexpected value.
    InvalidInfoPlist(String),
    /// `Contents/MacOS/<executable>` is missing or empty.
    MissingOrEmptyExecutable(PathBuf),
    /// Required thumbnail file is missing, unreadable, or lacks a valid PNG signature.
    InvalidThumbnail { path: PathBuf, reason: String },
}

impl fmt::Display for BundleValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBundleRoot(msg) => write!(f, "invalid macOS .saver bundle root: {msg}"),
            Self::MissingInfoPlist(path) => {
                write!(f, "missing Info.plist at '{}'", path.display())
            }
            Self::InvalidInfoPlist(msg) => write!(f, "invalid Info.plist: {msg}"),
            Self::MissingOrEmptyExecutable(path) => {
                write!(
                    f,
                    "missing or empty bundle executable at '{}'",
                    path.display()
                )
            }
            Self::InvalidThumbnail { path, reason } => {
                write!(
                    f,
                    "invalid macOS thumbnail at '{}': {reason}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for BundleValidationError {}

/// Escapes XML character data for safe embedding inside Apple `Info.plist` `<string>` elements.
pub fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Generates a deterministic, Apple Property List 1.0 compliant `Info.plist` for `PlokPlok.saver`.
pub fn generate_info_plist(meta: &SaverBundleMetadata) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleExecutable</key>
    <string>{executable}</string>
    <key>CFBundleIdentifier</key>
    <string>{identifier}</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>{name}</string>
    <key>CFBundlePackageType</key>
    <string>BNDL</string>
    <key>CFBundleShortVersionString</key>
    <string>{short_version}</string>
    <key>CFBundleVersion</key>
    <string>{bundle_version}</string>
    <key>LSMinimumSystemVersion</key>
    <string>{min_system_version}</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSHumanReadableCopyright</key>
    <string>{copyright}</string>
    <key>NSPrincipalClass</key>
    <string>{principal_class}</string>
</dict>
</plist>
"#,
        executable = escape_xml(&meta.executable_name),
        identifier = escape_xml(&meta.bundle_identifier),
        name = escape_xml(&meta.bundle_name),
        short_version = escape_xml(&meta.short_version),
        bundle_version = escape_xml(&meta.bundle_version),
        min_system_version = escape_xml(&meta.min_system_version),
        copyright = escape_xml(&meta.copyright),
        principal_class = escape_xml(&meta.principal_class),
    )
}

/// Extracts the string value associated with `<key>key_name</key>` from an Apple XML plist.
fn extract_plist_string_value(plist_xml: &str, key_name: &str) -> Option<String> {
    let key_tag = format!("<key>{key_name}</key>");
    let start_idx = plist_xml.find(&key_tag)? + key_tag.len();
    let rest = plist_xml[start_idx..].trim_start();
    let after_open = rest.strip_prefix("<string>")?;
    let end_idx = after_open.find("</string>")?;
    Some(after_open[..end_idx].to_owned())
}

fn verify_png_file(path: &Path) -> Result<(), BundleValidationError> {
    let bytes = fs::read(path).map_err(|err| BundleValidationError::InvalidThumbnail {
        path: path.to_path_buf(),
        reason: err.to_string(),
    })?;
    if bytes.len() < PNG_MAGIC.len() || bytes[..PNG_MAGIC.len()] != PNG_MAGIC {
        return Err(BundleValidationError::InvalidThumbnail {
            path: path.to_path_buf(),
            reason: "file does not start with a valid PNG header".to_owned(),
        });
    }
    Ok(())
}

/// Validates a staged macOS `PlokPlok.saver` directory structure, `Info.plist`, binary, and thumbnails.
pub fn validate_saver_bundle(
    bundle_root: &Path,
) -> Result<BundleValidationReport, BundleValidationError> {
    if !bundle_root.is_dir() {
        return Err(BundleValidationError::InvalidBundleRoot(format!(
            "'{}' is not an existing directory",
            bundle_root.display()
        )));
    }

    let has_saver_ext = bundle_root
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("saver"));
    if !has_saver_ext {
        return Err(BundleValidationError::InvalidBundleRoot(format!(
            "'{}' must end with '.saver'",
            bundle_root.display()
        )));
    }

    let contents_dir = bundle_root.join("Contents");
    let info_plist_path = contents_dir.join("Info.plist");
    let plist_xml = fs::read_to_string(&info_plist_path)
        .map_err(|_| BundleValidationError::MissingInfoPlist(info_plist_path.clone()))?;

    let package_type = extract_plist_string_value(&plist_xml, "CFBundlePackageType");
    if package_type.as_deref() != Some("BNDL") {
        return Err(BundleValidationError::InvalidInfoPlist(
            "CFBundlePackageType must be 'BNDL'".to_owned(),
        ));
    }

    let bundle_identifier = extract_plist_string_value(&plist_xml, "CFBundleIdentifier")
        .filter(|id| id == MACOS_SAVER_BUNDLE_ID)
        .ok_or_else(|| {
            BundleValidationError::InvalidInfoPlist(format!(
                "CFBundleIdentifier must be '{MACOS_SAVER_BUNDLE_ID}'"
            ))
        })?;

    let principal_class = extract_plist_string_value(&plist_xml, "NSPrincipalClass")
        .filter(|cls| cls == MACOS_SAVER_PRINCIPAL_CLASS)
        .ok_or_else(|| {
            BundleValidationError::InvalidInfoPlist(format!(
                "NSPrincipalClass must be '{MACOS_SAVER_PRINCIPAL_CLASS}'"
            ))
        })?;

    let executable_name = extract_plist_string_value(&plist_xml, "CFBundleExecutable")
        .filter(|name| {
            !name.is_empty() && !name.contains('/') && !name.contains('\\') && !name.contains("..")
        })
        .ok_or_else(|| {
            BundleValidationError::InvalidInfoPlist(
                "CFBundleExecutable must be a valid non-empty filename".to_owned(),
            )
        })?;

    let executable_path = contents_dir.join("MacOS").join(&executable_name);
    let executable_meta = fs::metadata(&executable_path)
        .ok()
        .filter(|m| m.is_file() && m.len() > 0)
        .ok_or_else(|| BundleValidationError::MissingOrEmptyExecutable(executable_path.clone()))?;

    let resources_dir = contents_dir.join("Resources");
    let thumbnail_1x_path = resources_dir.join("thumbnail.png");
    let thumbnail_2x_path = resources_dir.join("thumbnail@2x.png");
    verify_png_file(&thumbnail_1x_path)?;
    verify_png_file(&thumbnail_2x_path)?;

    Ok(BundleValidationReport {
        bundle_root: bundle_root.to_path_buf(),
        info_plist_path,
        executable_path,
        executable_bytes: executable_meta.len(),
        thumbnail_1x_path,
        thumbnail_2x_path,
        bundle_identifier,
        principal_class,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_info_plist_with_canonical_keys() {
        let meta = SaverBundleMetadata::default();
        let xml = generate_info_plist(&meta);

        assert!(xml.starts_with(r#"<?xml version="1.0" encoding="UTF-8"?>"#));
        assert!(xml.contains("<plist version=\"1.0\">"));
        assert_eq!(
            extract_plist_string_value(&xml, "CFBundleIdentifier").as_deref(),
            Some(MACOS_SAVER_BUNDLE_ID)
        );
        assert_eq!(
            extract_plist_string_value(&xml, "NSPrincipalClass").as_deref(),
            Some(MACOS_SAVER_PRINCIPAL_CLASS)
        );
        assert_eq!(
            extract_plist_string_value(&xml, "CFBundleExecutable").as_deref(),
            Some(MACOS_SAVER_EXECUTABLE)
        );
        assert_eq!(
            extract_plist_string_value(&xml, "CFBundlePackageType").as_deref(),
            Some("BNDL")
        );
        assert_eq!(
            extract_plist_string_value(&xml, "LSMinimumSystemVersion").as_deref(),
            Some(MACOS_MIN_SYSTEM_VERSION)
        );
        assert!(xml.contains("<key>NSHighResolutionCapable</key>\n    <true/>"));
    }

    #[test]
    fn escapes_xml_metacharacters_in_plist_values() {
        let meta = SaverBundleMetadata {
            copyright: "Copyright <2026> & \"Friends\" 'All'".to_owned(),
            ..SaverBundleMetadata::default()
        };
        let xml = generate_info_plist(&meta);
        assert!(xml.contains("Copyright &lt;2026&gt; &amp; &quot;Friends&quot; &apos;All&apos;"));
    }

    #[test]
    fn rejects_invalid_bundle_roots() {
        let missing = std::env::temp_dir().join("plokplok-nonexistent-bundle.saver");
        assert!(matches!(
            validate_saver_bundle(&missing),
            Err(BundleValidationError::InvalidBundleRoot(_))
        ));

        let wrong_ext = std::env::temp_dir();
        assert!(matches!(
            validate_saver_bundle(&wrong_ext),
            Err(BundleValidationError::InvalidBundleRoot(_))
        ));
    }
}
