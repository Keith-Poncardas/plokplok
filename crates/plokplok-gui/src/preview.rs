//! Reusable CPU-first embedded live preview controller and startup skin swatch generator.

use chrono::{Datelike, Local, Timelike};
use plokplok_core::{ALL_SKIN_IDS, AppConfig, ClockDateTime, SkinId, Weekday};
use plokplok_render::{ClockRenderer, RenderError, RenderSurface, render_skin_swatch};
use plokplok_screensaver::TickScheduler;

/// Internal 16:9 width (px) of the live embedded preview framebuffer for crisp HiDPI rendering.
pub const EMBEDDED_PREVIEW_WIDTH: u32 = 480;

/// Internal 16:9 height (px) of the live embedded preview framebuffer.
pub const EMBEDDED_PREVIEW_HEIGHT: u32 = 270;

/// Cached miniature 16:9 skin swatch width (px) used in the `3 × 2` skin picker grid.
pub const SKIN_SWATCH_WIDTH: u32 = 160;

/// Cached miniature 16:9 skin swatch height (px) used in the `3 × 2` skin picker grid.
pub const SKIN_SWATCH_HEIGHT: u32 = 90;

/// Straight unpremultiplied RGBA8 image buffer ready for `iced::widget::image::Handle::from_rgba`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewBuffer {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Result of polling [`EmbeddedPreview`] against the current wall-clock and monotonic timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreviewTick {
    /// `true` iff pixels were re-rendered and callers should rebuild the image handle.
    pub redrew: bool,
    /// `true` while a split-flap or crossfade transition is actively animating.
    pub is_animating: bool,
}

/// Converts the system's current local wall-clock time into a deterministic [`ClockDateTime`].
pub fn local_clock_datetime() -> ClockDateTime {
    let now = Local::now();
    let weekday = match now.weekday() {
        chrono::Weekday::Mon => Weekday::Mon,
        chrono::Weekday::Tue => Weekday::Tue,
        chrono::Weekday::Wed => Weekday::Wed,
        chrono::Weekday::Thu => Weekday::Thu,
        chrono::Weekday::Fri => Weekday::Fri,
        chrono::Weekday::Sat => Weekday::Sat,
        chrono::Weekday::Sun => Weekday::Sun,
    };
    let millisecond = (now.nanosecond() / 1_000_000).min(999) as u16;

    ClockDateTime::new(
        now.year(),
        now.month() as u8,
        now.day() as u8,
        weekday,
        now.hour() as u8,
        now.minute() as u8,
        now.second() as u8,
        millisecond,
    )
}

/// Manages a single reusable `tiny-skia` [`RenderSurface`] and straight RGBA8 buffer for the
/// embedded live clock preview inside the management window.
#[derive(Debug)]
pub struct EmbeddedPreview {
    surface: RenderSurface,
    rgba: Vec<u8>,
    scheduler: TickScheduler,
    is_animating: bool,
    frame_generation: u64,
}

impl EmbeddedPreview {
    /// Allocates the reusable `480 × 270` surface + RGBA8 buffer and renders the initial frame.
    pub fn new(config: AppConfig, now: ClockDateTime, now_ms: u64) -> Result<Self, RenderError> {
        Self::with_dimensions(
            EMBEDDED_PREVIEW_WIDTH,
            EMBEDDED_PREVIEW_HEIGHT,
            config,
            now,
            now_ms,
        )
    }

    /// Allocates a custom-sized reusable surface + RGBA8 buffer and renders the initial frame.
    pub fn with_dimensions(
        width: u32,
        height: u32,
        config: AppConfig,
        now: ClockDateTime,
        now_ms: u64,
    ) -> Result<Self, RenderError> {
        let surface = RenderSurface::new(width, height)?;
        let rgba = vec![0u8; (width as usize) * (height as usize) * 4];
        let scheduler = TickScheduler::new(config);
        let mut preview = Self {
            surface,
            rgba,
            scheduler,
            is_animating: false,
            frame_generation: 0,
        };
        preview.poll(now, now_ms)?;
        Ok(preview)
    }

    /// Replaces the active configuration and synchronously re-renders the embedded preview into
    /// the existing buffers (zero surface reallocation).
    pub fn update_config(
        &mut self,
        config: AppConfig,
        now: ClockDateTime,
        now_ms: u64,
    ) -> Result<(), RenderError> {
        self.scheduler = TickScheduler::new(config);
        self.is_animating = false;
        let _ = self.poll(now, now_ms)?;
        Ok(())
    }

    /// Advances the preview scheduler for `(now, now_ms)`.
    ///
    /// Re-renders pixels **only** when the clock snapshot or active transition actually changes,
    /// avoiding redundant CPU rendering while static.
    pub fn poll(&mut self, now: ClockDateTime, now_ms: u64) -> Result<PreviewTick, RenderError> {
        let step = self.scheduler.poll(now, now_ms);
        self.is_animating = step.is_animating;

        if step.needs_redraw
            && let Some(frame) = step.frame.as_ref()
        {
            ClockRenderer::render(&mut self.surface, frame)?;
            self.surface.copy_rgba8(&mut self.rgba)?;
            self.frame_generation = self.frame_generation.saturating_add(1);
            return Ok(PreviewTick {
                redrew: true,
                is_animating: self.is_animating,
            });
        }

        Ok(PreviewTick {
            redrew: false,
            is_animating: self.is_animating,
        })
    }

    /// Returns the straight unpremultiplied RGBA8 pixels for the latest rendered frame.
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// Returns the preview framebuffer width in pixels.
    pub fn width(&self) -> u32 {
        self.surface.width()
    }

    /// Returns the preview framebuffer height in pixels.
    pub fn height(&self) -> u32 {
        self.surface.height()
    }

    /// Returns `true` strictly while a 280ms split-flap or 180ms crossfade transition is active.
    pub const fn is_animating(&self) -> bool {
        self.is_animating
    }

    /// Monotonically increasing counter incremented each time pixels are re-rendered.
    pub const fn frame_generation(&self) -> u64 {
        self.frame_generation
    }
}

/// Pre-renders all six built-in clock skin swatches in canonical `ALL_SKIN_IDS` order as
/// `160 × 90` straight RGBA8 buffers.
pub fn build_skin_swatches() -> Result<Vec<(SkinId, PreviewBuffer)>, RenderError> {
    let mut swatches = Vec::with_capacity(ALL_SKIN_IDS.len());
    let expected_len = (SKIN_SWATCH_WIDTH as usize) * (SKIN_SWATCH_HEIGHT as usize) * 4;

    for skin_id in ALL_SKIN_IDS {
        let surface = render_skin_swatch(skin_id, SKIN_SWATCH_WIDTH, SKIN_SWATCH_HEIGHT)?;
        let mut rgba = vec![0u8; expected_len];
        surface.copy_rgba8(&mut rgba)?;
        swatches.push((
            skin_id,
            PreviewBuffer {
                width: SKIN_SWATCH_WIDTH,
                height: SKIN_SWATCH_HEIGHT,
                rgba,
            },
        ));
    }

    Ok(swatches)
}

#[cfg(test)]
mod tests {
    use super::*;
    use plokplok_core::TransitionMode;

    #[test]
    fn embedded_preview_skips_idle_redraws_and_animates_rollover() {
        let config = AppConfig {
            skin_id: SkinId::ClassicDark,
            show_seconds: true,
            transition_mode: TransitionMode::Flip,
            ..AppConfig::default()
        };
        let t0 = ClockDateTime::new(2026, 12, 28, Weekday::Mon, 10, 10, 0, 0);
        let mut preview = EmbeddedPreview::new(config, t0, 0).expect("initial render");
        assert_eq!(preview.width(), EMBEDDED_PREVIEW_WIDTH);
        assert_eq!(preview.height(), EMBEDDED_PREVIEW_HEIGHT);
        assert_eq!(preview.frame_generation(), 1);
        assert!(!preview.is_animating());

        // Same second -> zero redraw work.
        let t0_idle = ClockDateTime::new(2026, 12, 28, Weekday::Mon, 10, 10, 0, 400);
        let idle = preview.poll(t0_idle, 400).expect("idle poll");
        assert!(!idle.redrew);
        assert!(!idle.is_animating);
        assert_eq!(preview.frame_generation(), 1);

        // Next second -> starts 280ms split-flap animation.
        let t1 = ClockDateTime::new(2026, 12, 28, Weekday::Mon, 10, 10, 1, 0);
        let start = preview.poll(t1, 1_000).expect("rollover start");
        assert!(start.redrew);
        assert!(start.is_animating);
        let frame_start = preview.rgba().to_vec();

        // Mid-flip at +140ms produces a distinct animated frame.
        let t1_mid = ClockDateTime::new(2026, 12, 28, Weekday::Mon, 10, 10, 1, 140);
        let mid = preview.poll(t1_mid, 1_140).expect("mid-flip");
        assert!(mid.redrew);
        assert!(mid.is_animating);
        assert_ne!(preview.rgba(), frame_start.as_slice());

        // Settled at +300ms returns to idle.
        let t1_done = ClockDateTime::new(2026, 12, 28, Weekday::Mon, 10, 10, 1, 300);
        let done = preview.poll(t1_done, 1_300).expect("settled");
        assert!(done.redrew);
        assert!(!done.is_animating);
    }

    #[test]
    fn build_skin_swatches_renders_all_six_skins() {
        let swatches = build_skin_swatches().expect("swatches");
        assert_eq!(swatches.len(), 6);
        for (idx, (id, buf)) in swatches.iter().enumerate() {
            assert_eq!(*id, ALL_SKIN_IDS[idx]);
            assert_eq!(buf.width, SKIN_SWATCH_WIDTH);
            assert_eq!(buf.height, SKIN_SWATCH_HEIGHT);
            assert_eq!(
                buf.rgba.len(),
                (SKIN_SWATCH_WIDTH as usize) * (SKIN_SWATCH_HEIGHT as usize) * 4
            );
        }
    }
}
