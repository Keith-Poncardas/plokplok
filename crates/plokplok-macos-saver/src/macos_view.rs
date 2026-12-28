//! Pure-Rust macOS `ScreenSaverView` subclass implemented via `objc2` / `objc2-app-kit` FFI.
//!
//! Compiled strictly on `#[cfg(target_os = "macos")]` and linked directly against Apple's
//! `ScreenSaver.framework` with zero Objective-C or Swift source files.

#![allow(unsafe_code)]

use std::cell::RefCell;
use std::time::Instant;

use objc2::rc::{Allocated, Retained};
use objc2::runtime::Bool;
use objc2::{AnyThread, DefinedClass, MainThreadOnly, define_class, extern_class, msg_send};
use objc2_app_kit::{NSBitmapImageRep, NSCalibratedRGBColorSpace, NSResponder, NSView, NSWindow};
use objc2_foundation::{NSObject, NSRect};
use plokplok_core::ClockDateTime;

use crate::driver::SaverRenderDriver;

#[link(name = "ScreenSaver", kind = "framework")]
unsafe extern "C" {}

extern_class!(
    /// External AppKit/ScreenSaver superclass (`ScreenSaverView`).
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "ScreenSaverView"]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub struct ScreenSaverView;
);

/// Rust-owned instance variables attached to each `PlokPlokSaverView` instance.
pub struct SaverViewIvars {
    driver: RefCell<SaverRenderDriver>,
}

define_class!(
    /// Principal Objective-C `ScreenSaverView` subclass loaded by macOS `legacyScreenSaver`.
    #[unsafe(super(ScreenSaverView, NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PlokPlokSaverView"]
    #[ivars = SaverViewIvars]
    pub struct PlokPlokSaverView;

    impl PlokPlokSaverView {
        #[unsafe(method_id(initWithFrame:isPreview:))]
        fn init_with_frame_is_preview(
            this: Allocated<Self>,
            frame: NSRect,
            is_preview: Bool,
        ) -> Option<Retained<Self>> {
            let preview_flag = is_preview.as_bool();
            let this = this.set_ivars(SaverViewIvars {
                driver: RefCell::new(SaverRenderDriver::new(preview_flag)),
            });

            // SAFETY: Invoking designated superclass initializer `-[ScreenSaverView initWithFrame:isPreview:]`
            // on the main thread with an allocated `PlokPlokSaverView` whose ivars are initialized.
            let view: Option<Retained<Self>> = unsafe {
                msg_send![super(this), initWithFrame: frame, isPreview: is_preview]
            };

            if let Some(ref initialized) = view {
                let (interval, _) = initialized
                    .ivars()
                    .driver
                    .borrow_mut()
                    .advance_clock(ClockDateTime::now_local(), Instant::now());
                // SAFETY: `setAnimationTimeInterval:` is a standard `ScreenSaverView` setter taking `NSTimeInterval` (`f64`).
                unsafe {
                    let _: () = msg_send![initialized, setAnimationTimeInterval: interval];
                }
            }

            view
        }

        #[unsafe(method(startAnimation))]
        fn start_animation(&self) {
            {
                let mut driver = self.ivars().driver.borrow_mut();
                driver.reload_config();
                let (interval, _) = driver.advance_clock(ClockDateTime::now_local(), Instant::now());
                // SAFETY: `setAnimationTimeInterval:` is a standard `ScreenSaverView` setter taking `f64`.
                unsafe {
                    let _: () = msg_send![self, setAnimationTimeInterval: interval];
                }
            }
            // SAFETY: Forwarding lifecycle hook to `-[ScreenSaverView startAnimation]` on the main thread.
            unsafe {
                let _: () = msg_send![super(self), startAnimation];
            }
            self.setNeedsDisplay(true);
        }

        #[unsafe(method(stopAnimation))]
        fn stop_animation(&self) {
            // SAFETY: Forwarding lifecycle hook to `-[ScreenSaverView stopAnimation]` on the main thread.
            unsafe {
                let _: () = msg_send![super(self), stopAnimation];
            }
        }

        #[unsafe(method(animateOneFrame))]
        fn animate_one_frame(&self) {
            let interval = {
                let mut driver = self.ivars().driver.borrow_mut();
                if driver.is_preview() {
                    driver.reload_config();
                }
                let (next_secs, _) =
                    driver.advance_clock(ClockDateTime::now_local(), Instant::now());
                next_secs
            };
            // SAFETY: `setAnimationTimeInterval:` is a standard `ScreenSaverView` setter taking `f64`.
            unsafe {
                let _: () = msg_send![self, setAnimationTimeInterval: interval];
            }
            self.setNeedsDisplay(true);
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty_rect: NSRect) {
            let bounds = self.bounds();
            let backing = self.convertRectToBacking(bounds);
            let width = backing.size.width.round().max(0.0) as u32;
            let height = backing.size.height.round().max(0.0) as u32;
            if width == 0 || height == 0 {
                return;
            }

            let mut driver = self.ivars().driver.borrow_mut();
            let Ok(output) =
                driver.render_frame(width, height, ClockDateTime::now_local(), Instant::now())
            else {
                return;
            };

            let Ok(pixels_wide) = isize::try_from(output.width) else {
                return;
            };
            let Ok(pixels_high) = isize::try_from(output.height) else {
                return;
            };
            let Ok(bytes_per_row) = isize::try_from(output.width.saturating_mul(4)) else {
                return;
            };

            let mut planes = [output.rgba.as_ptr().cast_mut()];

            // SAFETY: `planes[0]` points to `output.rgba` (`width * height * 4` contiguous RGBA8
            // bytes) owned by `driver` for the entire lifetime of `bitmap_rep`. `bitmap_rep` is
            // drawn synchronously into the active AppKit `NSGraphicsContext` and dropped before
            // `driver` is mutated or unlocked.
            let bitmap_rep = unsafe {
                NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                    NSBitmapImageRep::alloc(),
                    planes.as_mut_ptr(),
                    pixels_wide,
                    pixels_high,
                    8,
                    4,
                    true,
                    false,
                    NSCalibratedRGBColorSpace,
                    bytes_per_row,
                    32,
                )
            };

            if let Some(rep) = bitmap_rep {
                let _ = rep.drawInRect(bounds);
            }
        }

        #[unsafe(method(hasConfigureSheet))]
        fn has_configure_sheet(&self) -> Bool {
            // Configuration is managed by the standalone PlokPlok management GUI.
            Bool::NO
        }

        #[unsafe(method_id(configureSheet))]
        fn configure_sheet(&self) -> Option<Retained<NSWindow>> {
            None
        }
    }
);
