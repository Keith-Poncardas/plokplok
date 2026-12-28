//! End-to-end tests for the Windows `.scr` CLI contract, PE icon/version resources,
//! read-only Windows status query, and `/p <HWND>` child-window live preview rendering.

use std::path::PathBuf;

use plokplok_core::SkinId;
use plokplok_screensaver::{
    CliAction, CliError, ScreensaverMode, is_plokplok_scr_path, parse_cli_args,
    parse_cli_args_with_program, resolve_gui_executable_candidates,
    resolve_installed_scr_candidates, resolve_run_config,
};

#[test]
fn windows_scr_cli_matrix_covers_all_standard_formats() {
    assert_eq!(
        parse_cli_args_with_program(
            Some("C:\\Windows\\PlokPlok.scr"),
            std::iter::empty::<&str>()
        )
        .unwrap(),
        CliAction::Configure { parent_hwnd: None }
    );
    assert_eq!(
        parse_cli_args_with_program(Some("plokplok-screensaver.exe"), std::iter::empty::<&str>())
            .unwrap(),
        CliAction::Run(Default::default())
    );

    let CliAction::Run(run_opts) = parse_cli_args(["/s", "--skin", "swiss_analog"]).unwrap() else {
        panic!("expected Run action");
    };
    assert_eq!(run_opts.mode, ScreensaverMode::Normal);
    assert_eq!(resolve_run_config(&run_opts).skin_id, SkinId::SwissAnalog);

    assert_eq!(
        parse_cli_args(["/S"]).unwrap(),
        CliAction::Run(Default::default())
    );
    assert_eq!(
        parse_cli_args(["-s"]).unwrap(),
        CliAction::Run(Default::default())
    );
    assert_eq!(
        parse_cli_args(["/c"]).unwrap(),
        CliAction::Configure { parent_hwnd: None }
    );
    assert_eq!(
        parse_cli_args(["/C:994411"]).unwrap(),
        CliAction::Configure {
            parent_hwnd: Some(994_411)
        }
    );
    assert_eq!(
        parse_cli_args(["/c", "771122"]).unwrap(),
        CliAction::Configure {
            parent_hwnd: Some(771_122)
        }
    );
    assert_eq!(
        parse_cli_args(["/p", "65536"]).unwrap(),
        CliAction::EmbedPreview {
            parent_hwnd: 65_536
        }
    );
    assert_eq!(
        parse_cli_args(["/P:65536"]).unwrap(),
        CliAction::EmbedPreview {
            parent_hwnd: 65_536
        }
    );
    assert_eq!(
        parse_cli_args(["/l", "131072"]).unwrap(),
        CliAction::EmbedPreview {
            parent_hwnd: 131_072
        }
    );

    assert!(matches!(
        parse_cli_args(["/p"]),
        Err(CliError::MissingValue("/p"))
    ));
    assert!(matches!(
        parse_cli_args(["/p", "0"]),
        Err(CliError::InvalidValue { flag: "/p", .. })
    ));
}

#[test]
fn discovery_helpers_cover_gui_and_scr_paths() {
    let exe = PathBuf::from("C:/Program Files/PlokPlok/PlokPlok.scr");
    let local = PathBuf::from("C:/Users/Dev/AppData/Local");
    let pf = PathBuf::from("C:/Program Files");
    let sys = PathBuf::from("C:/Windows");

    let gui_candidates = resolve_gui_executable_candidates(&exe, Some(&local), Some(&pf));
    assert!(gui_candidates.len() >= 3);

    let scr_candidates =
        resolve_installed_scr_candidates(&exe, Some(&local), Some(&pf), Some(&sys));
    assert!(scr_candidates.iter().all(|p| is_plokplok_scr_path(p)));
}

#[cfg(windows)]
mod windows_only {
    use std::path::Path;
    use std::ptr::{null, null_mut};
    use std::time::Duration;

    use plokplok_core::AppConfig;
    use plokplok_screensaver::{
        query_windows_screensaver_status, run_embedded_preview_with_timeout,
    };

    const RT_ICON: u32 = 3;
    const RT_GROUP_ICON: u32 = 14;
    const RT_VERSION: u32 = 16;

    fn read_u16_le(bytes: &[u8], offset: usize) -> u16 {
        u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
    }

    fn read_u32_le(bytes: &[u8], offset: usize) -> u32 {
        u32::from_le_bytes([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
        ])
    }

    /// Parses a Windows PE binary's `.rsrc` root directory in 100% safe Rust and returns its
    /// integer resource type IDs (e.g., `RT_ICON`, `RT_GROUP_ICON`, `RT_VERSION`).
    fn parse_pe_root_resource_type_ids(path: &Path) -> Vec<u32> {
        let data = std::fs::read(path)
            .unwrap_or_else(|err| panic!("failed to read PE binary '{}': {err}", path.display()));
        assert!(
            data.len() > 0x40 && &data[0..2] == b"MZ",
            "missing MZ header"
        );

        let pe_offset = read_u32_le(&data, 0x3C) as usize;
        assert_eq!(
            &data[pe_offset..pe_offset + 4],
            b"PE\0\0",
            "missing PE signature"
        );

        let num_sections = usize::from(read_u16_le(&data, pe_offset + 6));
        let opt_header_size = usize::from(read_u16_le(&data, pe_offset + 20));
        let opt_offset = pe_offset + 24;
        let opt_magic = read_u16_le(&data, opt_offset);

        let data_dir_offset = match opt_magic {
            0x10B => opt_offset + 96,  // PE32
            0x20B => opt_offset + 112, // PE32+
            other => panic!("unexpected PE optional header magic 0x{other:X}"),
        };

        // DataDirectory[2] is the Resource Table (RVA, Size).
        let rsrc_rva = read_u32_le(&data, data_dir_offset + 16);
        let rsrc_size = read_u32_le(&data, data_dir_offset + 20);
        assert!(
            rsrc_rva != 0 && rsrc_size > 0,
            "PE binary '{}' has no .rsrc resource directory",
            path.display()
        );

        let sections_offset = opt_offset + opt_header_size;
        let mut rsrc_file_offset = None;
        for idx in 0..num_sections {
            let sec = sections_offset + idx * 40;
            let virtual_size = read_u32_le(&data, sec + 8);
            let virtual_addr = read_u32_le(&data, sec + 12);
            let raw_size = read_u32_le(&data, sec + 16);
            let raw_ptr = read_u32_le(&data, sec + 20);
            let span = virtual_size.max(raw_size);
            if rsrc_rva >= virtual_addr && rsrc_rva < virtual_addr.saturating_add(span) {
                rsrc_file_offset = Some((raw_ptr + (rsrc_rva - virtual_addr)) as usize);
                break;
            }
        }

        let dir_offset = rsrc_file_offset.expect("failed to map .rsrc RVA to section file offset");
        let named_entries = usize::from(read_u16_le(&data, dir_offset + 12));
        let id_entries = usize::from(read_u16_le(&data, dir_offset + 14));

        let mut ids = Vec::with_capacity(id_entries);
        let entries_start = dir_offset + 16;
        for i in named_entries..(named_entries + id_entries) {
            let entry_off = entries_start + i * 8;
            ids.push(read_u32_le(&data, entry_off));
        }
        ids
    }

    #[test]
    fn compiled_windows_binaries_embed_plokplok_icon_and_version_resources() {
        let screensaver_exe = Path::new(env!("CARGO_BIN_EXE_plokplok-screensaver"));
        let ids = parse_pe_root_resource_type_ids(screensaver_exe);
        assert!(
            ids.contains(&RT_ICON),
            "plokplok-screensaver.exe missing RT_ICON (found: {ids:?})"
        );
        assert!(
            ids.contains(&RT_GROUP_ICON),
            "plokplok-screensaver.exe missing RT_GROUP_ICON (found: {ids:?})"
        );
        assert!(
            ids.contains(&RT_VERSION),
            "plokplok-screensaver.exe missing RT_VERSION (found: {ids:?})"
        );

        // Also verify sibling plokplok.exe when present in the target directory.
        if let Some(gui_exe) = screensaver_exe.parent().map(|d| d.join("plokplok.exe"))
            && gui_exe.is_file()
        {
            let gui_ids = parse_pe_root_resource_type_ids(&gui_exe);
            assert!(gui_ids.contains(&RT_ICON));
            assert!(gui_ids.contains(&RT_GROUP_ICON));
            assert!(gui_ids.contains(&RT_VERSION));
        }
    }

    #[test]
    fn read_only_windows_screensaver_status_query_succeeds() {
        let status = query_windows_screensaver_status()
            .expect("read-only Windows screensaver status query should succeed");
        // Verify invariant: plokplok cannot be active if Windows screensavers are disabled.
        if !status.is_active {
            assert!(!status.is_plokplok_active);
        }
    }

    #[test]
    #[allow(unsafe_code)]
    fn embedded_preview_renders_live_frames_into_real_parent_hwnd_and_exits_cleanly() {
        use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, UnregisterClassW,
            WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP, WS_VISIBLE,
        };

        let class_name: Vec<u16> = "PlokPlokTestPreviewHost\0".encode_utf16().collect();
        // SAFETY: `GetModuleHandleW(null())` returns the test binary's HMODULE.
        let hinstance = unsafe { GetModuleHandleW(null()) };

        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(DefWindowProcW),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
        };

        // SAFETY: Registers a temporary test host window class with default WndProc.
        let atom = unsafe { RegisterClassW(&wc) };
        assert_ne!(atom, 0, "RegisterClassW for test host failed");

        // Place host off-screen as a no-activate tool window so WM_PAINT fires without visible flash.
        // SAFETY: Creates a temporary off-screen parent HWND (152x112 matching desk.cpl preview box).
        let host_hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class_name.as_ptr(),
                null(),
                WS_POPUP | WS_VISIBLE,
                -32_000,
                -32_000,
                152,
                112,
                null_mut(),
                null_mut(),
                hinstance,
                null(),
            )
        };
        assert!(!host_hwnd.is_null(), "CreateWindowExW for test host failed");

        let rendered = run_embedded_preview_with_timeout(
            host_hwnd as usize,
            AppConfig::default(),
            Some(Duration::from_millis(120)),
        );

        // SAFETY: Destroy the temporary parent host window and unregister its class.
        unsafe {
            DestroyWindow(host_hwnd);
            UnregisterClassW(class_name.as_ptr(), hinstance);
        }

        let frame_count = rendered.expect("embedded /p preview should render cleanly and exit");
        assert!(
            frame_count >= 1,
            "expected at least 1 painted frame in /p preview, got {frame_count}"
        );
    }
}
