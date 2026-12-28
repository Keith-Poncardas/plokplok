//! Embedded Windows `/p <HWND>` child-window live preview renderer.
//!
//! Renders live ticking `plokplok-render` frames directly into the mini-monitor window handle
//! hosted by Windows Screen Saver Settings (`desk.cpl`) using pure CPU GDI `StretchDIBits`
//! (zero GPU/DirectX/WebView dependency; compatible with Windows 7, 8.1, 10, and 11).

use std::time::Duration;

use plokplok_core::AppConfig;

use crate::runtime::RuntimeError;

/// Maximum timer interval (ms) while idle so parent window destruction is always noticed promptly.
pub const PREVIEW_LIVENESS_CAP_MS: u32 = 500;

/// Clamps a [`TickScheduler`](crate::TickScheduler) wake duration into a safe Win32 `SetTimer`
/// millisecond interval (`1..=liveness_cap_ms.max(1)`).
pub fn compute_preview_timer_ms(next_wake: Duration, liveness_cap_ms: u32) -> u32 {
    let cap = u128::from(liveness_cap_ms.max(1));
    next_wake.as_millis().clamp(1, cap) as u32
}

/// Runs the live embedded `/p <HWND>` preview inside a Windows Screen Saver Settings parent handle.
pub fn run_embedded_preview(parent_hwnd: usize, config: AppConfig) -> Result<(), RuntimeError> {
    run_embedded_preview_with_timeout(parent_hwnd, config, None).map(|_| ())
}

/// Runs the embedded `/p <HWND>` preview with an optional exit timeout, returning rendered frame count.
///
/// Primarily exposed so automated Windows integration tests can verify real child-HWND creation,
/// `tiny-skia` rendering, and GDI `StretchDIBits` painting headlessly with deterministic exit.
pub fn run_embedded_preview_with_timeout(
    parent_hwnd: usize,
    config: AppConfig,
    max_duration: Option<Duration>,
) -> Result<u64, RuntimeError> {
    #[cfg(windows)]
    {
        win32_impl::run(parent_hwnd, config.sanitized(), max_duration)
    }
    #[cfg(not(windows))]
    {
        let _ = (parent_hwnd, config, max_duration);
        Err(RuntimeError::UnsupportedPlatform(
            "Windows /p preview requires Windows",
        ))
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod win32_impl {
    use std::cell::Cell;
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::ptr::{null, null_mut};
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use plokplok_core::{AppConfig, ClockDateTime};
    use plokplok_render::{ClockRenderer, RenderFrame, RenderSurface};
    use windows_sys::Win32::Foundation::{
        ERROR_CLASS_ALREADY_EXISTS, FALSE, GetLastError, HWND, LPARAM, LRESULT, RECT, WPARAM,
    };
    use windows_sys::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BeginPaint, DIB_RGB_COLORS, EndPaint, InvalidateRect,
        PAINTSTRUCT, SRCCOPY, StretchDIBits,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
        GWLP_USERDATA, GetClientRect, GetMessageW, IsWindow, KillTimer, MSG, PostQuitMessage,
        RegisterClassW, SetTimer, TranslateMessage, UnregisterClassW, WM_CLOSE, WM_DESTROY,
        WM_ERASEBKGND, WM_NCDESTROY, WM_PAINT, WM_SIZE, WM_TIMER, WNDCLASSW, WS_CHILD,
        WS_CLIPSIBLINGS, WS_VISIBLE,
    };

    use super::{PREVIEW_LIVENESS_CAP_MS, compute_preview_timer_ms};
    use crate::runtime::RuntimeError;
    use crate::scheduler::TickScheduler;

    const PREVIEW_TIMER_ID: usize = 1;
    const PREVIEW_CLASS_NAME: &[u16] = &[
        b'P' as u16,
        b'l' as u16,
        b'o' as u16,
        b'k' as u16,
        b'P' as u16,
        b'l' as u16,
        b'o' as u16,
        b'k' as u16,
        b'P' as u16,
        b'r' as u16,
        b'e' as u16,
        b'v' as u16,
        b'i' as u16,
        b'e' as u16,
        b'w' as u16,
        b'C' as u16,
        b'h' as u16,
        b'i' as u16,
        b'l' as u16,
        b'd' as u16,
        0,
    ];

    struct PreviewState {
        parent_hwnd: HWND,
        scheduler: TickScheduler,
        surface: Option<RenderSurface>,
        bgra_scratch: Vec<u8>,
        started_at: Instant,
        max_duration: Option<Duration>,
        last_frame: Option<RenderFrame>,
        frame_counter: Rc<Cell<u64>>,
    }

    impl PreviewState {
        fn elapsed_ms(&self) -> u64 {
            self.started_at.elapsed().as_millis() as u64
        }

        fn next_timer_ms(&self, step_wake: Duration) -> u32 {
            let capped = match self.max_duration {
                Some(limit) => {
                    let remaining = limit.saturating_sub(self.started_at.elapsed());
                    step_wake.min(remaining)
                }
                None => step_wake,
            };
            compute_preview_timer_ms(capped, PREVIEW_LIVENESS_CAP_MS)
        }

        fn ensure_frame(&mut self) -> Option<&RenderFrame> {
            if self.last_frame.is_none() {
                let step = self
                    .scheduler
                    .poll(ClockDateTime::now_local(), self.elapsed_ms());
                self.last_frame = step.frame;
            }
            self.last_frame.as_ref()
        }
    }

    #[cfg(target_pointer_width = "64")]
    unsafe fn get_user_data(hwnd: HWND) -> isize {
        use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW;
        // SAFETY: Caller supplies a live Win32 HWND.
        unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) }
    }

    #[cfg(target_pointer_width = "32")]
    unsafe fn get_user_data(hwnd: HWND) -> isize {
        use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowLongW;
        // SAFETY: Caller supplies a live Win32 HWND.
        unsafe { GetWindowLongW(hwnd, GWLP_USERDATA) as isize }
    }

    #[cfg(target_pointer_width = "64")]
    unsafe fn set_user_data(hwnd: HWND, value: isize) -> isize {
        use windows_sys::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW;
        // SAFETY: Caller supplies a live Win32 HWND and valid pointer/zero value.
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, value) }
    }

    #[cfg(target_pointer_width = "32")]
    unsafe fn set_user_data(hwnd: HWND, value: isize) -> isize {
        use windows_sys::Win32::UI::WindowsAndMessaging::SetWindowLongW;
        // SAFETY: Caller supplies a live Win32 HWND and valid pointer/zero value.
        unsafe { SetWindowLongW(hwnd, GWLP_USERDATA, value as i32) as isize }
    }

    pub(super) fn run(
        parent_hwnd_raw: usize,
        config: AppConfig,
        max_duration: Option<Duration>,
    ) -> Result<u64, RuntimeError> {
        if parent_hwnd_raw == 0 {
            return Err(RuntimeError::InvalidPreviewWindow(parent_hwnd_raw));
        }

        let parent_hwnd = parent_hwnd_raw as HWND;
        // SAFETY: `IsWindow` safely validates any arbitrary non-null HWND value.
        if unsafe { IsWindow(parent_hwnd) } == 0 {
            return Err(RuntimeError::InvalidPreviewWindow(parent_hwnd_raw));
        }

        let mut parent_rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        // SAFETY: `parent_hwnd` was just verified live via `IsWindow` and `parent_rect` is valid.
        if unsafe { GetClientRect(parent_hwnd, &mut parent_rect) } == 0 {
            return Err(RuntimeError::PreviewWindowError(
                "failed to query parent preview client rectangle".to_owned(),
            ));
        }

        let width = (parent_rect.right - parent_rect.left).max(1);
        let height = (parent_rect.bottom - parent_rect.top).max(1);

        // SAFETY: `GetModuleHandleW(null())` returns the current executable's module handle.
        let hinstance = unsafe { GetModuleHandleW(null()) };

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(preview_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: PREVIEW_CLASS_NAME.as_ptr(),
        };

        // SAFETY: `wc` points to static NUL-terminated class name and valid `preview_wnd_proc`.
        let atom = unsafe { RegisterClassW(&wc) };
        let registered_here = atom != 0;
        if atom == 0 {
            // SAFETY: `GetLastError` reads the calling thread's last Win32 error code.
            let err_code = unsafe { GetLastError() };
            if err_code != ERROR_CLASS_ALREADY_EXISTS {
                return Err(RuntimeError::PreviewWindowError(format!(
                    "RegisterClassW failed with Win32 error {err_code}"
                )));
            }
        }

        // SAFETY: Class is registered, `parent_hwnd` is live, and all pointers are valid/null.
        let child_hwnd = unsafe {
            CreateWindowExW(
                0,
                PREVIEW_CLASS_NAME.as_ptr(),
                null(),
                WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS,
                0,
                0,
                width,
                height,
                parent_hwnd,
                null_mut(),
                hinstance,
                null(),
            )
        };

        if child_hwnd.is_null() {
            if registered_here {
                // SAFETY: Unregistering a class we registered with no surviving windows.
                unsafe {
                    UnregisterClassW(PREVIEW_CLASS_NAME.as_ptr(), hinstance);
                }
            }
            return Err(RuntimeError::PreviewWindowError(
                "CreateWindowExW failed to create child preview window".to_owned(),
            ));
        }

        let frame_counter = Rc::new(Cell::new(0_u64));
        let mut scheduler = TickScheduler::new(config);
        let started_at = Instant::now();
        let initial_step = scheduler.poll(ClockDateTime::now_local(), 0);

        let state = Box::new(PreviewState {
            parent_hwnd,
            scheduler,
            surface: None,
            bgra_scratch: Vec::new(),
            started_at,
            max_duration,
            last_frame: initial_step.frame,
            frame_counter: Rc::clone(&frame_counter),
        });

        let initial_delay_ms = state.next_timer_ms(initial_step.next_wake);
        let state_ptr = Box::into_raw(state);

        // SAFETY: `child_hwnd` is live; ownership of `state_ptr` transfers to `WM_NCDESTROY`.
        unsafe {
            set_user_data(child_hwnd, state_ptr as isize);
            SetTimer(child_hwnd, PREVIEW_TIMER_ID, initial_delay_ms, None);
            InvalidateRect(child_hwnd, null(), FALSE);
        }

        let mut msg = MSG {
            hwnd: null_mut(),
            message: 0,
            wParam: 0,
            lParam: 0,
            time: 0,
            pt: windows_sys::Win32::Foundation::POINT { x: 0, y: 0 },
        };

        loop {
            // SAFETY: Standard Win32 message pump for the calling thread.
            let res = unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) };
            if res <= 0 {
                break;
            }
            // SAFETY: `msg` was populated by `GetMessageW`.
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        if registered_here {
            // SAFETY: Child window has been destroyed before message loop exited.
            unsafe {
                UnregisterClassW(PREVIEW_CLASS_NAME.as_ptr(), hinstance);
            }
        }

        Ok(frame_counter.get())
    }

    unsafe extern "system" fn preview_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_ERASEBKGND => 1,
            WM_SIZE => {
                // SAFETY: `hwnd` is the active window receiving `WM_SIZE`.
                unsafe {
                    InvalidateRect(hwnd, null(), FALSE);
                }
                0
            }
            WM_PAINT => {
                // SAFETY: `hwnd` is live and `GWLP_USERDATA` is either null or `Box<PreviewState>`.
                let ptr = unsafe { get_user_data(hwnd) } as *mut PreviewState;
                if ptr.is_null() {
                    // SAFETY: Fallback to default Win32 paint handling before state attachment.
                    return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
                }

                // SAFETY: `PAINTSTRUCT` is a plain Win32 C struct initialized by `BeginPaint`.
                let mut ps: PAINTSTRUCT = unsafe { std::mem::zeroed() };
                // SAFETY: `BeginPaint` is unconditionally paired with `EndPaint` below.
                let hdc = unsafe { BeginPaint(hwnd, &mut ps) };

                if !hdc.is_null() {
                    let mut rect = RECT {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    };
                    // SAFETY: `hwnd` is live and `rect` is a valid stack buffer.
                    let has_rect = unsafe { GetClientRect(hwnd, &mut rect) } != 0;
                    let width = (rect.right - rect.left).max(0) as u32;
                    let height = (rect.bottom - rect.top).max(0) as u32;

                    if has_rect && width > 0 && height > 0 {
                        // SAFETY: Single-threaded Win32 UI thread exclusively owns `PreviewState`.
                        let state = unsafe { &mut *ptr };
                        let needs_alloc = state
                            .surface
                            .as_ref()
                            .is_none_or(|s| s.width() != width || s.height() != height);
                        if needs_alloc {
                            state.surface = RenderSurface::new(width, height).ok();
                        }

                        let _ = state.ensure_frame();
                        let expected_bytes = (width as usize)
                            .saturating_mul(height as usize)
                            .saturating_mul(4);
                        if state.bgra_scratch.len() != expected_bytes {
                            state.bgra_scratch.resize(expected_bytes, 0);
                        }
                        if let (Some(surface), Some(frame)) =
                            (state.surface.as_mut(), state.last_frame.as_ref())
                            && ClockRenderer::render(surface, frame).is_ok()
                            && surface.copy_bgra8(&mut state.bgra_scratch).is_ok()
                        {
                            let bmi = BITMAPINFO {
                                bmiHeader: BITMAPINFOHEADER {
                                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                                    biWidth: width as i32,
                                    biHeight: -(height as i32),
                                    biPlanes: 1,
                                    biBitCount: 32,
                                    biCompression: BI_RGB,
                                    biSizeImage: 0,
                                    biXPelsPerMeter: 0,
                                    biYPelsPerMeter: 0,
                                    biClrUsed: 0,
                                    biClrImportant: 0,
                                },
                                bmiColors: [windows_sys::Win32::Graphics::Gdi::RGBQUAD {
                                    rgbBlue: 0,
                                    rgbGreen: 0,
                                    rgbRed: 0,
                                    rgbReserved: 0,
                                }],
                            };

                            // SAFETY: `bgra_scratch` contains `width * height * 4` BGRA bytes
                            // matching the top-down 32-bit `BITMAPINFOHEADER`.
                            unsafe {
                                StretchDIBits(
                                    hdc,
                                    0,
                                    0,
                                    width as i32,
                                    height as i32,
                                    0,
                                    0,
                                    width as i32,
                                    height as i32,
                                    state.bgra_scratch.as_ptr().cast::<c_void>(),
                                    &bmi,
                                    DIB_RGB_COLORS,
                                    SRCCOPY,
                                );
                            }
                            state.frame_counter.set(state.frame_counter.get() + 1);
                        }
                    }
                }

                // SAFETY: Matches the `BeginPaint` call above.
                unsafe {
                    EndPaint(hwnd, &ps);
                }
                0
            }
            WM_TIMER => {
                // SAFETY: `hwnd` is live and `GWLP_USERDATA` is either null or `Box<PreviewState>`.
                let ptr = unsafe { get_user_data(hwnd) } as *mut PreviewState;
                if ptr.is_null() {
                    return 0;
                }
                // SAFETY: Single-threaded Win32 UI thread exclusively owns `PreviewState`.
                let state = unsafe { &mut *ptr };

                // SAFETY: `IsWindow` checks whether the parent Screen Saver dialog is still alive.
                let parent_gone = unsafe { IsWindow(state.parent_hwnd) } == 0;
                let timed_out = state
                    .max_duration
                    .is_some_and(|limit| state.started_at.elapsed() >= limit);

                if parent_gone || timed_out {
                    // SAFETY: Stopping timer and destroying our own child window cleanly.
                    unsafe {
                        KillTimer(hwnd, PREVIEW_TIMER_ID);
                        DestroyWindow(hwnd);
                    }
                    return 0;
                }

                let step = state
                    .scheduler
                    .poll(ClockDateTime::now_local(), state.elapsed_ms());
                if step.needs_redraw {
                    if let Some(frame) = step.frame {
                        state.last_frame = Some(frame);
                    }
                    // SAFETY: Request repaint only when visible clock state actually changed.
                    unsafe {
                        InvalidateRect(hwnd, null(), FALSE);
                    }
                }

                let next_ms = state.next_timer_ms(step.next_wake);
                // SAFETY: Re-arming the single preview timer with exact next wake interval.
                unsafe {
                    SetTimer(hwnd, PREVIEW_TIMER_ID, next_ms, None);
                }
                0
            }
            WM_CLOSE => {
                // SAFETY: Destroy our child window on explicit close request.
                unsafe {
                    DestroyWindow(hwnd);
                }
                0
            }
            WM_DESTROY => {
                // SAFETY: Stop timer and signal the message loop to exit cleanly.
                unsafe {
                    KillTimer(hwnd, PREVIEW_TIMER_ID);
                    PostQuitMessage(0);
                }
                0
            }
            WM_NCDESTROY => {
                // SAFETY: Reclaim `Box<PreviewState>` exactly once on final teardown message.
                let prev = unsafe { set_user_data(hwnd, 0) } as *mut PreviewState;
                if !prev.is_null() {
                    // SAFETY: `prev` was created with `Box::into_raw` and cleared above.
                    unsafe {
                        drop(Box::from_raw(prev));
                    }
                }
                // SAFETY: Forward final non-client teardown to default Win32 handler.
                unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
            }
            _ => {
                // SAFETY: Default Win32 handling for all unhandled messages.
                unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_preview_timer_ms_clamps_within_bounds() {
        assert_eq!(
            compute_preview_timer_ms(Duration::ZERO, PREVIEW_LIVENESS_CAP_MS),
            1
        );
        assert_eq!(
            compute_preview_timer_ms(Duration::from_millis(16), PREVIEW_LIVENESS_CAP_MS),
            16
        );
        assert_eq!(
            compute_preview_timer_ms(Duration::from_secs(60), PREVIEW_LIVENESS_CAP_MS),
            PREVIEW_LIVENESS_CAP_MS
        );
        assert_eq!(compute_preview_timer_ms(Duration::from_millis(250), 0), 1);
    }

    #[cfg(windows)]
    #[test]
    fn rejects_zero_and_invalid_hwnd_without_panicking() {
        let err = run_embedded_preview(0, AppConfig::default()).unwrap_err();
        assert!(matches!(err, RuntimeError::InvalidPreviewWindow(0)));

        let err = run_embedded_preview(0xDEAD_BEEF, AppConfig::default()).unwrap_err();
        assert!(matches!(
            err,
            RuntimeError::InvalidPreviewWindow(0xDEAD_BEEF)
        ));
    }
}
