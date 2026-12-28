//! Cross-platform, 100% safe frame driver powering `PlokPlokSaverView`.
//!
//! Encapsulates configuration loading, clock transition progression, `tiny-skia` RGBA8 rendering,
//! and idle-first macOS `animationTimeInterval` calculation without pulling `winit` or `softbuffer`
//! into the `.saver` dynamic library.

use std::time::{Duration, Instant};

use plokplok_core::{
    AppConfig, ChangedFields, ClockDateTime, ClockSkin, ClockSnapshot, TransitionMode, load_config,
};
use plokplok_render::{ClockRenderer, RenderError, RenderFrame, RenderSurface};

/// Animation frame cadence in milliseconds (~60 FPS) strictly during active transitions.
pub const ANIMATION_INTERVAL_MS: u32 = 16;

/// Animation frame cadence in seconds (`0.016s`) for macOS `ScreenSaverView.animationTimeInterval`.
pub const ANIMATION_INTERVAL_SECS: f64 = 0.016;

/// Maximum idle sleep cap (in seconds) strictly when `is_preview == true` inside macOS System
/// Settings so edits saved from the PlokPlok GUI reflect promptly without busy-looping.
pub const PREVIEW_IDLE_CAP_SECS: f64 = 1.0;

/// Maximum single backing dimension accepted by [`SaverRenderDriver::render_frame`] to guard
/// against degenerate OS bounds or OOM allocations.
pub const MAX_BACKING_DIMENSION: u32 = 8192;

/// Rendered RGBA8 frame and next recommended macOS `animationTimeInterval`.
#[derive(Debug)]
pub struct SaverFrameOutput<'a> {
    pub width: u32,
    pub height: u32,
    pub rgba: &'a [u8],
    pub next_interval_secs: f64,
    pub is_animating: bool,
}

/// Computes the exact idle wait duration until the next whole second or minute boundary.
pub fn duration_until_next_tick(dt: ClockDateTime, show_seconds: bool) -> Duration {
    if show_seconds {
        let ms = 1_000_u64.saturating_sub(u64::from(dt.millisecond.min(999)));
        Duration::from_millis(ms.max(1))
    } else {
        let remaining_secs = 60_u64.saturating_sub(u64::from(dt.second.min(59)));
        let ms = (remaining_secs * 1_000).saturating_sub(u64::from(dt.millisecond.min(999)));
        Duration::from_millis(ms.max(1))
    }
}

/// Computes the macOS `ScreenSaverView.animationTimeInterval` (seconds) for an idle wait duration.
pub fn compute_idle_interval_secs(next_wake: Duration, is_preview: bool) -> f64 {
    let secs = next_wake.as_secs_f64().max(ANIMATION_INTERVAL_SECS);
    if is_preview {
        secs.min(PREVIEW_IDLE_CAP_SECS)
    } else {
        secs
    }
}

/// Pure-Rust, OS-independent frame renderer and transition scheduler for macOS `ScreenSaverView`.
#[derive(Debug)]
pub struct SaverRenderDriver {
    config: AppConfig,
    is_preview: bool,
    surface: Option<RenderSurface>,
    rgba_scratch: Vec<u8>,
    previous: Option<ClockSnapshot>,
    current: Option<ClockSnapshot>,
    transition_started_at: Option<Instant>,
    last_frame: Option<RenderFrame>,
}

impl SaverRenderDriver {
    /// Creates a new driver loading persisted settings from `config.toml` (falling back safely).
    pub fn new(is_preview: bool) -> Self {
        let config = load_config().config;
        Self::with_config(config, is_preview)
    }

    /// Creates a new driver with an explicit [`AppConfig`] (ideal for deterministic tests).
    pub fn with_config(config: AppConfig, is_preview: bool) -> Self {
        Self {
            config: config.sanitized(),
            is_preview,
            surface: None,
            rgba_scratch: Vec::new(),
            previous: None,
            current: None,
            transition_started_at: None,
            last_frame: None,
        }
    }

    /// Returns whether this driver is running inside a macOS System Settings mini-preview.
    pub const fn is_preview(&self) -> bool {
        self.is_preview
    }

    /// Returns the active sanitized configuration.
    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    /// Replaces the active configuration and resets transition state when values changed.
    pub fn set_config(&mut self, config: AppConfig) {
        let sanitized = config.sanitized();
        if sanitized != self.config {
            self.config = sanitized;
            self.reset_animation_state();
        }
    }

    /// Reloads `config.toml` from disk safely without panicking on missing or malformed files.
    pub fn reload_config(&mut self) {
        let loaded = load_config().config;
        self.set_config(loaded);
    }

    /// Clears cached transition state (called on `startAnimation` or config changes).
    pub fn reset_animation_state(&mut self) {
        self.previous = None;
        self.current = None;
        self.transition_started_at = None;
        self.last_frame = None;
    }

    /// Advances the clock state for `(now, now_instant)` without rasterizing pixels, returning
    /// `(next_interval_secs, is_animating)` for lightweight `animateOneFrame` interval updates.
    pub fn advance_clock(&mut self, now: ClockDateTime, now_instant: Instant) -> (f64, bool) {
        let next_snapshot = ClockSnapshot::from_datetime(now, &self.config);
        let idle_wake = duration_until_next_tick(now, self.config.show_seconds);
        let idle_secs = compute_idle_interval_secs(idle_wake, self.is_preview);

        // Initial tick: settle immediately and sleep until the next boundary.
        let Some(curr) = self.current.clone() else {
            let frame = RenderFrame::static_frame(next_snapshot.clone(), self.config.clone());
            self.previous = Some(next_snapshot.clone());
            self.current = Some(next_snapshot);
            self.transition_started_at = None;
            self.last_frame = Some(frame);
            return (idle_secs, false);
        };

        let changed = ChangedFields::between(&curr, &next_snapshot);
        let date_changed = curr.date_text != next_snapshot.date_text;
        let shift_changed = curr.pixel_shift != next_snapshot.pixel_shift;

        if changed.any() {
            let effective_mode = self
                .config
                .skin_id
                .effective_transition(self.config.transition_mode);
            if effective_mode == TransitionMode::Instant {
                let settled = RenderFrame::static_frame(next_snapshot.clone(), self.config.clone());
                self.previous = Some(next_snapshot.clone());
                self.current = Some(next_snapshot);
                self.transition_started_at = None;
                self.last_frame = Some(settled);
                return (idle_secs, false);
            }

            let frame =
                RenderFrame::animated(curr.clone(), next_snapshot.clone(), self.config.clone(), 0);
            if frame.transition.is_active() {
                let wait_ms = frame
                    .transition
                    .remaining_ms()
                    .clamp(1, ANIMATION_INTERVAL_MS);
                self.previous = Some(curr);
                self.current = Some(next_snapshot);
                self.transition_started_at = Some(now_instant);
                self.last_frame = Some(frame);
                return (f64::from(wait_ms) / 1_000.0, true);
            }

            let settled = RenderFrame::static_frame(next_snapshot.clone(), self.config.clone());
            self.previous = Some(next_snapshot.clone());
            self.current = Some(next_snapshot);
            self.transition_started_at = None;
            self.last_frame = Some(settled);
            return (idle_secs, false);
        }

        if date_changed || shift_changed {
            let settled = RenderFrame::static_frame(next_snapshot.clone(), self.config.clone());
            self.previous = Some(next_snapshot.clone());
            self.current = Some(next_snapshot);
            self.transition_started_at = None;
            self.last_frame = Some(settled);
            return (idle_secs, false);
        }

        if let Some(started_at) = self.transition_started_at {
            let elapsed_ms = now_instant
                .saturating_duration_since(started_at)
                .as_millis()
                .min(u128::from(u32::MAX)) as u32;
            let prev = self.previous.clone().unwrap_or_else(|| curr.clone());
            let frame = RenderFrame::animated(prev, curr.clone(), self.config.clone(), elapsed_ms);
            if frame.transition.is_active() {
                let wait_ms = frame
                    .transition
                    .remaining_ms()
                    .clamp(1, ANIMATION_INTERVAL_MS);
                self.last_frame = Some(frame);
                return (f64::from(wait_ms) / 1_000.0, true);
            }

            let settled = RenderFrame::static_frame(curr.clone(), self.config.clone());
            self.previous = Some(curr);
            self.transition_started_at = None;
            self.last_frame = Some(settled);
            return (idle_secs, false);
        }

        (idle_secs, false)
    }

    /// Advances the clock state and renders straight RGBA8 pixels into the internal staging buffer.
    pub fn render_frame(
        &mut self,
        width: u32,
        height: u32,
        now: ClockDateTime,
        now_instant: Instant,
    ) -> Result<SaverFrameOutput<'_>, RenderError> {
        if width == 0 || height == 0 {
            return Err(RenderError::InvalidDimensions { width, height });
        }

        let clamped_w = width.min(MAX_BACKING_DIMENSION);
        let clamped_h = height.min(MAX_BACKING_DIMENSION);

        let (next_interval_secs, is_animating) = self.advance_clock(now, now_instant);
        let frame = self.last_frame.clone().unwrap_or_else(|| {
            let snap = ClockSnapshot::from_datetime(now, &self.config);
            RenderFrame::static_frame(snap, self.config.clone())
        });

        let needs_alloc = self
            .surface
            .as_ref()
            .is_none_or(|surf| surf.width() != clamped_w || surf.height() != clamped_h);
        if needs_alloc {
            self.surface = Some(RenderSurface::new(clamped_w, clamped_h)?);
        }

        let surface = self
            .surface
            .as_mut()
            .ok_or(RenderError::InvalidDimensions {
                width: clamped_w,
                height: clamped_h,
            })?;

        ClockRenderer::render(surface, &frame)?;

        let byte_len = (clamped_w as usize)
            .checked_mul(clamped_h as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or(RenderError::InvalidDimensions {
                width: clamped_w,
                height: clamped_h,
            })?;
        self.rgba_scratch.resize(byte_len, 0);
        surface.copy_rgba8(&mut self.rgba_scratch)?;

        Ok(SaverFrameOutput {
            width: clamped_w,
            height: clamped_h,
            rgba: &self.rgba_scratch,
            next_interval_secs,
            is_animating,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plokplok_core::{FLIP_TOTAL_MS, SkinId, Weekday};

    fn dt(hour: u8, minute: u8, second: u8, ms: u16) -> ClockDateTime {
        ClockDateTime::new(2026, 12, 28, Weekday::Mon, hour, minute, second, ms)
    }

    #[test]
    fn rejects_zero_dimensions_cleanly() {
        let mut driver = SaverRenderDriver::with_config(AppConfig::default(), false);
        let now = Instant::now();
        assert!(matches!(
            driver.render_frame(0, 100, dt(10, 0, 0, 0), now),
            Err(RenderError::InvalidDimensions {
                width: 0,
                height: 100
            })
        ));
        assert!(matches!(
            driver.render_frame(100, 0, dt(10, 0, 0, 0), now),
            Err(RenderError::InvalidDimensions {
                width: 100,
                height: 0
            })
        ));
    }

    #[test]
    fn renders_rgba8_and_computes_idle_first_intervals() {
        let cfg = AppConfig {
            skin_id: SkinId::ClassicDark,
            show_seconds: false,
            transition_mode: TransitionMode::Flip,
            ..AppConfig::default()
        };
        let mut driver = SaverRenderDriver::with_config(cfg, false);
        let t0 = Instant::now();

        // Initial render at 10:05:15.000 -> sleeps 45.0s until 10:06:00.000
        let first = driver.render_frame(320, 180, dt(10, 5, 15, 0), t0).unwrap();
        assert_eq!(first.width, 320);
        assert_eq!(first.height, 180);
        assert_eq!(first.rgba.len(), 320 * 180 * 4);
        assert!(!first.is_animating);
        assert!((first.next_interval_secs - 45.0).abs() < 0.001);
        assert!(first.rgba.iter().any(|&b| b > 0));

        // Minute ticks -> enters 280ms 60fps flip window (0.016s)
        let t1 = t0 + Duration::from_secs(45);
        let start_flip = driver.render_frame(320, 180, dt(10, 6, 0, 0), t1).unwrap();
        assert!(start_flip.is_animating);
        assert!((start_flip.next_interval_secs - ANIMATION_INTERVAL_SECS).abs() < 0.0001);

        // Mid-flip at 140ms -> still animating at 60fps
        let t_mid = t1 + Duration::from_millis(140);
        let mid_flip = driver
            .render_frame(320, 180, dt(10, 6, 0, 140), t_mid)
            .unwrap();
        assert!(mid_flip.is_animating);

        // After 280ms -> settles cleanly to idle sleep (~59.72s)
        let t_done = t1 + Duration::from_millis(u64::from(FLIP_TOTAL_MS));
        let settled = driver
            .render_frame(320, 180, dt(10, 6, 0, 280), t_done)
            .unwrap();
        assert!(!settled.is_animating);
        assert!((settled.next_interval_secs - 59.72).abs() < 0.01);
    }

    #[test]
    fn preview_mode_caps_idle_sleep_to_one_second() {
        let cfg = AppConfig {
            skin_id: SkinId::SwissAnalog,
            show_seconds: false,
            ..AppConfig::default()
        };
        let mut driver = SaverRenderDriver::with_config(cfg, true);
        let out = driver
            .render_frame(200, 112, dt(9, 41, 10, 0), Instant::now())
            .unwrap();
        assert!(!out.is_animating);
        assert!((out.next_interval_secs - PREVIEW_IDLE_CAP_SECS).abs() < 0.0001);
    }
}
