//! Cross-platform integration tests for macOS & Linux OS integration helpers and CLI snippets.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use plokplok_screensaver::{
    CliAction, DEFAULT_LINUX_IDLE_TIMEOUT_SECS, LinuxDisplayServer, LinuxIdleBackend, LinuxOsError,
    LinuxSnippetTarget, MACOS_SAVER_BUNDLE_NAME, MACOS_SAVER_EXECUTABLE_NAME, MacOsError,
    generate_autostart_desktop_entry, generate_desktop_entry, generate_hypridle_snippet,
    generate_swayidle_command, generate_xscreensaver_entry, install_autostart_idle_in,
    install_desktop_entry_in, parse_cli_args, query_linux_integration_status_in,
    remove_autostart_idle_in, resolve_linux_xdg_paths, validate_saver_bundle_dir,
};

static NEXT_TEST_ID: AtomicU64 = AtomicU64::new(0);

fn fresh_temp_dir(prefix: &str) -> PathBuf {
    let id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("plokplok-{prefix}-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn macos_bundle_dir_validation_checks_info_plist_and_executable() {
    let temp = fresh_temp_dir("macos-os");
    let bundle = temp.join(MACOS_SAVER_BUNDLE_NAME);
    fs::create_dir_all(bundle.join("Contents").join("MacOS")).unwrap();

    // Missing Info.plist fails
    assert!(matches!(
        validate_saver_bundle_dir(&bundle),
        Err(MacOsError::InvalidBundlePath(_))
    ));

    // Info.plist present, executable missing fails
    fs::write(bundle.join("Contents").join("Info.plist"), "<plist/>").unwrap();
    assert!(matches!(
        validate_saver_bundle_dir(&bundle),
        Err(MacOsError::InvalidBundlePath(_))
    ));

    // Non-empty executable succeeds
    fs::write(
        bundle
            .join("Contents")
            .join("MacOS")
            .join(MACOS_SAVER_EXECUTABLE_NAME),
        b"macho",
    )
    .unwrap();
    let validated = validate_saver_bundle_dir(&bundle).expect("bundle dir should validate");
    assert_eq!(validated, bundle);

    #[cfg(not(target_os = "macos"))]
    {
        assert_eq!(
            plokplok_screensaver::query_macos_screensaver_status(),
            Err(MacOsError::UnsupportedPlatform)
        );
        assert_eq!(
            plokplok_screensaver::install_macos_saver_bundle(&bundle),
            Err(MacOsError::UnsupportedPlatform)
        );
        assert_eq!(
            plokplok_screensaver::open_macos_screensaver_settings(),
            Err(MacOsError::UnsupportedPlatform)
        );
    }

    let _ = fs::remove_dir_all(&temp);
}

#[test]
fn linux_xdg_atomic_install_status_and_remove_lifecycle() {
    let home = fresh_temp_dir("linux-xdg");
    let paths = resolve_linux_xdg_paths(&home, None, None);

    let initial =
        query_linux_integration_status_in(&paths, LinuxDisplayServer::Wayland, &["swayidle"]);
    assert!(!initial.desktop_entry_installed);
    assert!(!initial.autostart_entry_installed);
    assert_eq!(initial.recommended_backend, LinuxIdleBackend::Swayidle);
    assert_eq!(
        initial.detected_idle_daemons,
        vec![LinuxIdleBackend::Swayidle]
    );

    // Injection attempt rejected cleanly without writing files
    assert!(matches!(
        install_desktop_entry_in(&paths, "/usr/bin/plokplok\nExec=malicious"),
        Err(LinuxOsError::InvalidExecutable(_))
    ));
    assert!(!paths.desktop_entry_path().exists());

    // Atomic install of .desktop and autostart entries
    let desktop_path = install_desktop_entry_in(&paths, "/opt/PlokPlok/bin/plokplok").unwrap();
    assert_eq!(desktop_path, paths.desktop_entry_path());
    let desktop_text = fs::read_to_string(&desktop_path).unwrap();
    assert_eq!(
        desktop_text,
        generate_desktop_entry("/opt/PlokPlok/bin/plokplok")
    );

    let autostart_path = install_autostart_idle_in(
        &paths,
        "/opt/PlokPlok/bin/plokplok-screensaver",
        420,
        LinuxIdleBackend::Swayidle,
    )
    .unwrap();
    assert_eq!(autostart_path, paths.autostart_entry_path());
    let autostart_text = fs::read_to_string(&autostart_path).unwrap();
    assert_eq!(
        autostart_text,
        generate_autostart_desktop_entry(
            "/opt/PlokPlok/bin/plokplok-screensaver",
            420,
            LinuxIdleBackend::Swayidle
        )
    );

    let after_install =
        query_linux_integration_status_in(&paths, LinuxDisplayServer::Wayland, &["swayidle"]);
    assert!(after_install.desktop_entry_installed);
    assert!(after_install.autostart_entry_installed);

    // Clean removal + idempotent second removal
    assert!(remove_autostart_idle_in(&paths).unwrap());
    assert!(!remove_autostart_idle_in(&paths).unwrap());

    let after_remove =
        query_linux_integration_status_in(&paths, LinuxDisplayServer::Wayland, &["swayidle"]);
    assert!(after_remove.desktop_entry_installed);
    assert!(!after_remove.autostart_entry_installed);

    #[cfg(not(target_os = "linux"))]
    assert_eq!(
        plokplok_screensaver::query_linux_integration_status(),
        Err(LinuxOsError::UnsupportedPlatform)
    );

    let _ = fs::remove_dir_all(&home);
}

#[test]
fn cli_linux_snippet_parsing_and_binary_output() {
    assert_eq!(
        parse_cli_args(["--linux-snippet", "desktop"]).unwrap(),
        CliAction::PrintLinuxSnippet {
            target: LinuxSnippetTarget::Desktop,
            timeout_secs: DEFAULT_LINUX_IDLE_TIMEOUT_SECS,
        }
    );
    assert_eq!(
        parse_cli_args(["--linux-snippet=hypridle", "--idle-timeout=900"]).unwrap(),
        CliAction::PrintLinuxSnippet {
            target: LinuxSnippetTarget::Hypridle,
            timeout_secs: 900,
        }
    );
    assert_eq!(
        parse_cli_args(["--linux-snippet", "swayidle", "--idle-timeout", "10"]).unwrap(),
        CliAction::PrintLinuxSnippet {
            target: LinuxSnippetTarget::Swayidle,
            timeout_secs: 60, // safely clamped
        }
    );
    assert!(parse_cli_args(["--linux-snippet", "unknown"]).is_err());

    let bin = env!("CARGO_BIN_EXE_plokplok-screensaver");

    let hypr_out = Command::new(bin)
        .args(["--linux-snippet", "hypridle", "--idle-timeout", "420"])
        .output()
        .expect("run plokplok-screensaver --linux-snippet hypridle");
    assert!(hypr_out.status.success());
    assert_eq!(
        String::from_utf8(hypr_out.stdout).unwrap(),
        generate_hypridle_snippet("plokplok-screensaver", 420)
    );

    let sway_out = Command::new(bin)
        .args(["--linux-snippet", "swayidle", "--idle-timeout", "300"])
        .output()
        .expect("run plokplok-screensaver --linux-snippet swayidle");
    assert!(sway_out.status.success());
    assert_eq!(
        String::from_utf8(sway_out.stdout).unwrap(),
        format!(
            "{}\n",
            generate_swayidle_command("plokplok-screensaver", 300)
        )
    );

    let xss_out = Command::new(bin)
        .args(["--linux-snippet", "xscreensaver"])
        .output()
        .expect("run plokplok-screensaver --linux-snippet xscreensaver");
    assert!(xss_out.status.success());
    assert_eq!(
        String::from_utf8(xss_out.stdout).unwrap(),
        generate_xscreensaver_entry("plokplok-screensaver")
    );
}
