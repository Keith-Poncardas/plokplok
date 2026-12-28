//! High-level deterministic clock rendering entrypoint and compact GUI swatch helpers.

use plokplok_core::{
    AppConfig, ClockDateTime, ClockSkin, ClockSnapshot, ClockTransition, SkinId, TimeFormat,
    TransitionMode, Weekday,
};

use crate::skins::{RenderableClockSkin, SkinRegistry};
use crate::surface::{RenderError, RenderSurface};

/// Complete deterministic input describing a single rendered clock frame.
#[derive(Debug, Clone)]
pub struct RenderFrame {
    /// Snapshot prior to the current tick (identical to `current` when idle/static).
    pub previous: ClockSnapshot,
    /// Current active clock snapshot.
    pub current: ClockSnapshot,
    /// Evaluated transition state between `previous` and `current`.
    pub transition: ClockTransition,
    /// Active sanitized user configuration (skin, scale, brightness, seconds, date, OLED shift).
    pub config: AppConfig,
}

impl RenderFrame {
    /// Constructs an idle static frame with zero active animation.
    pub fn static_frame(snapshot: ClockSnapshot, config: AppConfig) -> Self {
        let sanitized = config.sanitized();
        let effective = sanitized
            .skin_id
            .effective_transition(sanitized.transition_mode);
        let transition = ClockTransition::evaluate(&snapshot, &snapshot, effective, 0);
        Self {
            previous: snapshot.clone(),
            current: snapshot,
            transition,
            config: sanitized,
        }
    }

    /// Constructs an animated frame evaluated at `elapsed_ms` between `previous` and `current`.
    ///
    /// Automatically honors [`ClockSkin::effective_transition`] for the active skin.
    pub fn animated(
        previous: ClockSnapshot,
        current: ClockSnapshot,
        config: AppConfig,
        elapsed_ms: u32,
    ) -> Self {
        let sanitized = config.sanitized();
        let effective = sanitized
            .skin_id
            .effective_transition(sanitized.transition_mode);
        let transition = ClockTransition::evaluate(&previous, &current, effective, elapsed_ms);
        Self {
            previous,
            current,
            transition,
            config: sanitized,
        }
    }
}

/// Stateless pure-Rust CPU clock renderer dispatching [`RenderFrame`]s onto a [`RenderSurface`].
#[derive(Debug, Clone, Copy, Default)]
pub struct ClockRenderer;

impl ClockRenderer {
    /// Looks up a built-in renderable clock skin by [`SkinId`].
    pub fn skin(id: SkinId) -> Option<&'static dyn RenderableClockSkin> {
        Some(SkinRegistry::get(id))
    }

    /// Renders `frame` into `surface` using the skin configured by `frame.config.skin_id`.
    pub fn render(surface: &mut RenderSurface, frame: &RenderFrame) -> Result<(), RenderError> {
        let skin = SkinRegistry::get(frame.config.skin_id);
        skin.render(surface, frame);
        Ok(())
    }
}

/// Builds the canonical horological showcase frame (`10:10`, or `10:10:35` for `SwissAnalog`)
/// used to render crisp miniature skin swatch cards in the management GUI.
fn swatch_showcase_frame(skin_id: SkinId) -> RenderFrame {
    let dt = ClockDateTime::new(2026, 12, 27, Weekday::Sun, 10, 10, 35, 0);
    let config = AppConfig {
        skin_id,
        time_format: TimeFormat::Hour12,
        show_seconds: matches!(skin_id, SkinId::SwissAnalog),
        show_date: false,
        scale: 115,
        brightness: 100,
        transition_mode: TransitionMode::Instant,
        oled_pixel_shift: false,
        ..AppConfig::default()
    };
    let snapshot = ClockSnapshot::from_datetime(dt, &config);
    RenderFrame::static_frame(snapshot, config)
}

/// Renders a crisp, deterministic miniature swatch for `skin_id` into an existing [`RenderSurface`].
pub fn render_skin_swatch_into(
    surface: &mut RenderSurface,
    skin_id: SkinId,
) -> Result<(), RenderError> {
    let frame = swatch_showcase_frame(skin_id);
    ClockRenderer::render(surface, &frame)
}

/// Allocates a `width x height` [`RenderSurface`] and renders a miniature swatch for `skin_id`.
pub fn render_skin_swatch(
    skin_id: SkinId,
    width: u32,
    height: u32,
) -> Result<RenderSurface, RenderError> {
    let mut surface = RenderSurface::new(width, height)?;
    render_skin_swatch_into(&mut surface, skin_id)?;
    Ok(surface)
}
