//! Cross-platform structural and contract verification tests for GitHub Actions CI/CD,
//! branch protection governance, and Windows/macOS/Linux branded installer packaging.

use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .expect("plokplok-core lives under <repo>/crates/plokplok-core")
        .to_path_buf()
}

fn read_repo_file(rel: &str) -> String {
    let path = repo_root().join(rel);
    fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read '{}': {err}", path.display()))
}

fn assert_non_empty_file(rel: &str) {
    let path = repo_root().join(rel);
    let meta = fs::metadata(&path)
        .unwrap_or_else(|err| panic!("expected file '{}' to exist: {err}", path.display()));
    assert!(
        meta.is_file(),
        "'{}' must be a regular file",
        path.display()
    );
    assert!(meta.len() > 0, "'{}' must not be empty", path.display());
}

fn assert_lf_only(rel: &str, content: &str) {
    assert!(
        !content.contains('\r'),
        "'{rel}' must use LF line endings only (found CR byte)"
    );
}

fn assert_yaml_hygiene(rel: &str, content: &str) {
    assert_lf_only(rel, content);
    for (idx, line) in content.lines().enumerate() {
        assert!(
            !line.contains('\t'),
            "'{rel}' line {} contains a tab character (invalid in YAML indentation)",
            idx + 1
        );
    }
}

#[test]
fn ci_workflow_enforces_checks_matrix_permissions_and_no_auto_merge() {
    let ci = read_repo_file(".github/workflows/ci.yml");
    assert_yaml_hygiene(".github/workflows/ci.yml", &ci);

    for required in [
        "pull_request:",
        "push:",
        "- development",
        "- main",
        "workflow_dispatch:",
        "permissions:\n  contents: read",
        "name: Lint & Format",
        "name: Test & Build (${{ matrix.os }})",
        "name: Packaging Smoke Check (${{ matrix.os }})",
        "- windows-latest",
        "- ubuntu-latest",
        "- macos-15-intel",
        "cargo fmt --all -- --check",
        "cargo clippy --workspace --all-targets -- -D warnings",
        "cargo check --workspace --all-targets",
        "cargo test --workspace",
        "cargo build --workspace --release",
        "sh -n \"${script}\"",
        "scripts/windows/build_installer.ps1",
        "scripts/linux/build_deb.sh",
        "scripts/linux/build_appimage.sh --stage-only",
        "scripts/macos/build_saver_bundle.sh",
        "scripts/macos/build_app_bundle.sh",
    ] {
        assert!(
            ci.contains(required),
            ".github/workflows/ci.yml is missing required entry: {required}"
        );
    }

    let lower = ci.to_ascii_lowercase();
    for forbidden in [
        "gh pr merge",
        "enable-auto-merge",
        "auto-merge",
        "contents: write",
    ] {
        assert!(
            !lower.contains(forbidden),
            ".github/workflows/ci.yml must not contain '{forbidden}'"
        );
    }
}

#[test]
fn release_workflow_validates_tags_artifacts_channels_and_optional_signing() {
    let release = read_repo_file(".github/workflows/release.yml");
    assert_yaml_hygiene(".github/workflows/release.yml", &release);

    for required in [
        "tags:\n      - 'v*'",
        "workflow_dispatch:",
        "permissions:\n  contents: read",
        "permissions:\n      contents: write",
        "Tag version '${TAG_VERSION}' does not match Cargo.toml version '${CARGO_VERSION}'",
        "publish_release=true",
        "publish_release=false",
        "is_prerelease=",
        "is_stable=",
        "--prerelease --latest=false",
        "--latest",
        "PlokPlok-${RELEASE_VERSION}-windows-x64-setup.exe",
        "PlokPlok-${RELEASE_VERSION}-macos-universal.dmg",
        "PlokPlok-${RELEASE_VERSION}-macos-universal.pkg",
        "PlokPlok-${RELEASE_VERSION}-linux-x86_64.AppImage",
        "plokplok_${RELEASE_VERSION}_amd64.deb",
        "SHA256SUMS.txt",
        "aarch64-apple-darwin",
        "x86_64-apple-darwin",
        "lipo -create",
        "MACOSX_DEPLOYMENT_TARGET: '11.0'",
        "runs-on: ubuntu-22.04",
        "appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage",
        "sha256sum --check -",
        "WINDOWS_CERT_PFX_BASE64",
        "WINDOWS_CERT_PASSWORD",
        "APPLE_CERTIFICATE_P12_BASE64",
        "APPLE_SIGNING_IDENTITY",
        "APPLE_INSTALLER_IDENTITY",
        "APPLE_ID",
        "GPG_PRIVATE_KEY",
        "if: always()",
    ] {
        assert!(
            release.contains(required),
            ".github/workflows/release.yml is missing required entry: {required}"
        );
    }

    // Ensure contents: write is scoped strictly to a single job (publish) and not top-level.
    assert_eq!(
        release.matches("contents: write").count(),
        1,
        "contents: write must appear exactly once (scoped strictly to the publish job)"
    );
}

#[test]
fn branch_protection_doc_matches_all_required_ci_status_checks() {
    let doc = read_repo_file("docs/architecture/branch-protection.md");
    assert_lf_only("docs/architecture/branch-protection.md", &doc);

    for check_name in [
        "Lint & Format",
        "Test & Build (windows-latest)",
        "Test & Build (ubuntu-latest)",
        "Test & Build (macos-15-intel)",
        "Packaging Smoke Check (windows-latest)",
        "Packaging Smoke Check (ubuntu-latest)",
        "Packaging Smoke Check (macos-15-intel)",
    ] {
        assert!(
            doc.contains(check_name),
            "docs/architecture/branch-protection.md must document required CI check '{check_name}'"
        );
    }

    for section in [
        "Human-Gated Merge Policy",
        "### 3.1 `main`",
        "### 3.2 `development`",
        "PlokPlok-<version>-windows-x64-setup.exe",
        "PlokPlok-<version>-macos-universal.dmg",
        "PlokPlok-<version>-macos-universal.pkg",
        "PlokPlok-<version>-linux-x86_64.AppImage",
        "plokplok_<version>_amd64.deb",
        "SHA256SUMS.txt",
        "WINDOWS_CERT_PFX_BASE64",
        "APPLE_CERTIFICATE_P12_BASE64",
        "GPG_PRIVATE_KEY",
    ] {
        assert!(
            doc.contains(section),
            "docs/architecture/branch-protection.md is missing '{section}'"
        );
    }
}

#[test]
fn windows_nsis_installer_and_builder_reference_valid_brand_assets_and_safe_cleanup() {
    let nsi = read_repo_file("packaging/windows/plokplok.nsi");
    let ps1 = read_repo_file("scripts/windows/build_installer.ps1");

    for asset in [
        "assets/icons/windows/plokplok.ico",
        "assets/icons/windows/nsis-header.bmp",
        "assets/icons/windows/nsis-sidebar.bmp",
        "LICENSE-MIT",
        "LICENSE-APACHE",
    ] {
        assert_non_empty_file(asset);
    }

    for required in [
        "Unicode True",
        "RequestExecutionLevel user",
        "InstallDir \"$LOCALAPPDATA\\Programs\\PlokPlok\"",
        "VIProductVersion",
        "!define MUI_ICON \"..\\..\\assets\\icons\\windows\\plokplok.ico\"",
        "!define MUI_UNICON \"..\\..\\assets\\icons\\windows\\plokplok.ico\"",
        "!define MUI_HEADERIMAGE_BITMAP \"..\\..\\assets\\icons\\windows\\nsis-header.bmp\"",
        "!define MUI_WELCOMEFINISHPAGE_BITMAP \"..\\..\\assets\\icons\\windows\\nsis-sidebar.bmp\"",
        "File \"${BIN_DIR}\\plokplok.exe\"",
        "File /oname=PlokPlok.scr \"${SCR_STAGING}\"",
        "File \"..\\..\\LICENSE-MIT\"",
        "File \"..\\..\\LICENSE-APACHE\"",
        "CreateShortCut \"$DESKTOP\\${PRODUCT_NAME}.lnk\"",
        "CreateShortCut \"$SMPROGRAMS\\${PRODUCT_NAME}\\${PRODUCT_NAME}.lnk\"",
        "DisplayIcon",
        "SCRNSAVE.EXE",
        "SystemParametersInfoW",
        "${If} $0 == \"$INSTDIR\\PlokPlok.scr\"",
        "Section \"Uninstall\"",
    ] {
        assert!(
            nsi.contains(required),
            "packaging/windows/plokplok.nsi is missing required directive: {required}"
        );
    }

    for required in [
        "PlokPlok.scr",
        "PlokPlok-$Version-windows-x64-setup.exe",
        "makensis.exe",
        "packaging\\windows\\plokplok.nsi",
        "WINDOWS_SIGN_PFX_PATH",
        "signtool.exe",
    ] {
        assert!(
            ps1.contains(required),
            "scripts/windows/build_installer.ps1 is missing required entry: {required}"
        );
    }
}

#[test]
fn macos_packaging_scripts_and_templates_satisfy_bundle_and_lf_contracts() {
    for asset in [
        "assets/icons/macos/PlokPlok.icns",
        "assets/icons/macos/thumbnail.png",
        "assets/icons/macos/thumbnail@2x.png",
    ] {
        assert_non_empty_file(asset);
    }

    let saver_sh = read_repo_file("scripts/macos/build_saver_bundle.sh");
    let app_sh = read_repo_file("scripts/macos/build_app_bundle.sh");
    let dmg_sh = read_repo_file("scripts/macos/build_dmg.sh");
    let pkg_sh = read_repo_file("scripts/macos/build_pkg.sh");
    let dist_xml = read_repo_file("packaging/macos/distribution.xml");
    let welcome_html = read_repo_file("packaging/macos/welcome.html");
    let conclusion_html = read_repo_file("packaging/macos/conclusion.html");

    for (rel, body) in [
        ("scripts/macos/build_saver_bundle.sh", &saver_sh),
        ("scripts/macos/build_app_bundle.sh", &app_sh),
        ("scripts/macos/build_dmg.sh", &dmg_sh),
        ("scripts/macos/build_pkg.sh", &pkg_sh),
    ] {
        assert_lf_only(rel, body);
        assert!(
            body.starts_with("#!/usr/bin/env sh\n"),
            "'{rel}' must start with POSIX sh shebang"
        );
        assert!(body.contains("set -eu"), "'{rel}' must enable 'set -eu'");
    }

    for required in [
        "--dylib",
        "--version",
        "io.github.keithponcardas.plokplok.saver",
        "PlokPlokSaverView",
        "assets/icons/macos/thumbnail.png",
        "assets/icons/macos/thumbnail@2x.png",
        "plutil -lint",
    ] {
        assert!(
            saver_sh.contains(required),
            "build_saver_bundle.sh missing '{required}'"
        );
    }

    for required in [
        "io.github.keithponcardas.plokplok",
        "PlokPlok.icns",
        "plokplok-screensaver",
        "${CONTENTS_DIR}/Resources",
        "${RESOURCES_DIR}/PlokPlok.saver",
        "LSMinimumSystemVersion",
        "<string>11.0</string>",
        "plutil -lint",
    ] {
        assert!(
            app_sh.contains(required),
            "build_app_bundle.sh missing '{required}'"
        );
    }

    for required in [
        ".VolumeIcon.icns",
        "assets/icons/macos/PlokPlok.icns",
        "ln -s /Applications",
        "PlokPlok.saver",
        "SetFile -a C",
        "PlokPlok-${VERSION}-macos-${ARCH}.dmg",
        "notarytool",
    ] {
        assert!(
            dmg_sh.contains(required),
            "build_dmg.sh missing '{required}'"
        );
    }

    for required in [
        "BundleIsRelocatable",
        "--install-location \"/Applications\"",
        "--install-location \"/Library/Screen Savers\"",
        "packaging/macos/distribution.xml",
        "productbuild",
        "productsign",
        "PlokPlok-${VERSION}-macos-${ARCH}.pkg",
    ] {
        assert!(
            pkg_sh.contains(required),
            "build_pkg.sh missing '{required}'"
        );
    }

    assert!(dist_xml.contains("plokplok-app.pkg"));
    assert!(dist_xml.contains("plokplok-saver.pkg"));
    assert!(dist_xml.contains("welcome.html"));
    assert!(dist_xml.contains("conclusion.html"));
    assert!(welcome_html.contains("PlokPlok"));
    assert!(conclusion_html.contains("System Settings"));
}

#[test]
fn linux_packaging_scripts_and_desktop_entry_satisfy_hicolor_and_lf_contracts() {
    let desktop = read_repo_file("packaging/linux/plokplok.desktop");
    let deb_sh = read_repo_file("scripts/linux/build_deb.sh");
    let appimage_sh = read_repo_file("scripts/linux/build_appimage.sh");

    assert_lf_only("packaging/linux/plokplok.desktop", &desktop);
    for required in [
        "[Desktop Entry]",
        "Version=1.5",
        "Type=Application",
        "Name=PlokPlok",
        "Exec=plokplok",
        "Icon=plokplok",
        "Terminal=false",
        "Categories=Utility;Clock;",
        "StartupWMClass=plokplok",
    ] {
        assert!(
            desktop.contains(required),
            "packaging/linux/plokplok.desktop missing '{required}'"
        );
    }

    for size in ["16x16", "32x32", "48x48", "128x128", "256x256", "512x512"] {
        assert_non_empty_file(&format!(
            "assets/icons/linux/hicolor/{size}/apps/plokplok.png"
        ));
        assert!(
            deb_sh.contains(size),
            "build_deb.sh missing hicolor size {size}"
        );
        assert!(
            appimage_sh.contains(size),
            "build_appimage.sh missing hicolor size {size}"
        );
    }
    assert_non_empty_file("assets/icons/linux/hicolor/scalable/apps/plokplok.svg");

    for (rel, body) in [
        ("scripts/linux/build_deb.sh", &deb_sh),
        ("scripts/linux/build_appimage.sh", &appimage_sh),
    ] {
        assert_lf_only(rel, body);
        assert!(
            body.starts_with("#!/usr/bin/env sh\n"),
            "'{rel}' must start with POSIX sh shebang"
        );
        assert!(body.contains("set -eu"), "'{rel}' must enable 'set -eu'");
        assert!(
            body.contains("--stage-only"),
            "'{rel}' must support --stage-only"
        );
        assert!(
            body.contains("assets/icons/linux/hicolor/scalable/apps/plokplok.svg"),
            "'{rel}' must bundle scalable SVG icon"
        );
    }

    for required in [
        "plokplok_${VERSION}_${ARCH}.deb",
        "dpkg-deb --root-owner-group --build",
        "DEBIAN/control",
        "DEBIAN/postinst",
        "DEBIAN/postrm",
        "usr/share/doc/plokplok/copyright",
        "gtk-update-icon-cache",
    ] {
        assert!(
            deb_sh.contains(required),
            "build_deb.sh missing '{required}'"
        );
    }

    for required in [
        "PlokPlok-${VERSION}-linux-${ARCH}.AppImage",
        "PlokPlok.AppDir",
        ".DirIcon",
        "AppRun",
        "plokplok-screensaver",
        "appimagetool",
    ] {
        assert!(
            appimage_sh.contains(required),
            "build_appimage.sh missing '{required}'"
        );
    }
}

#[test]
fn gitattributes_enforces_cross_platform_line_endings() {
    let attrs = read_repo_file(".gitattributes");
    for rule in [
        "*.sh text eol=lf",
        "*.yml text eol=lf",
        "*.yaml text eol=lf",
        "*.desktop text eol=lf",
        "*.plist text eol=lf",
        "*.nsi text eol=crlf",
    ] {
        assert!(
            attrs.contains(rule),
            ".gitattributes is missing required line-ending rule: {rule}"
        );
    }
}
