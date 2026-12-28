//! Cross-platform `winit` + `softbuffer` borderless fullscreen host and multi-monitor manager.
//!
//! 100% safe pure Rust with zero GPU requirement: presents CPU-rendered `plokplok-render`
//! surfaces through `softbuffer` using `ControlFlow::WaitUntil` driven by [`TickScheduler`].

use std::collections::HashMap;
use std::fmt;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::{Duration, Instant};

use plokplok_core::{APP_NAME, AppConfig, ClockDateTime, MonitorMode};
use plokplok_render::brand::render_app_icon_rgba8;
use plokplok_render::{ClockRenderer, RenderError, RenderFrame, RenderSurface};
use softbuffer::{Context as SoftbufferContext, Surface as SoftbufferSurface};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::monitor::MonitorHandle;
use winit::window::{Fullscreen, Icon, Window, WindowAttributes, WindowId, WindowLevel};

use crate::dismissal::{DismissalConfig, DismissalController, DismissalDecision, DismissalReason};
use crate::scheduler::TickScheduler;

/// Official PlokPlok window icon dimension in pixels (standard optical tier).
const WINDOW_ICON_SIZE_PX: u32 = 64;

/// Role assigned to each physical display during screensaver execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonitorRole {
    /// Renders the live PlokPlok clock adapted to this display's resolution and orientation.
    Clock,
    /// Fills the display once with pure `#000000` black and performs zero periodic tick redraws.
    Blank,
}

/// Launch mode distinguishing normal screensaver runs from non-destructive GUI/CLI previews.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScreensaverMode {
    #[default]
    Normal,
    Preview,
}

/// Configuration passed into [`run_screensaver`].
#[derive(Debug, Clone)]
pub struct ScreensaverOptions {
    /// Clock skin and appearance configuration (sanitized automatically; never persisted to disk).
    pub config: AppConfig,
    /// Normal vs. preview launch mode.
    pub mode: ScreensaverMode,
    /// Dismissal threshold and startup grace settings.
    pub dismissal: DismissalConfig,
    /// Optional auto-exit ceiling (useful for timed demos or automated smoke checks).
    pub max_duration: Option<Duration>,
}

impl Default for ScreensaverOptions {
    fn default() -> Self {
        Self {
            config: AppConfig::default(),
            mode: ScreensaverMode::Normal,
            dismissal: DismissalConfig::default(),
            max_duration: None,
        }
    }
}

/// Clean exit reason returned by [`run_screensaver`] and [`run_fullscreen_preview`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreensaverExitReason {
    /// User dismissed the screensaver via keyboard, mouse, wheel, or touch.
    Dismissed(DismissalReason),
    /// Operating system or window manager requested closure.
    WindowClosed,
    /// Configured `max_duration` elapsed cleanly.
    TimeoutReached,
}

/// Typed runtime errors returned by the `winit` + `softbuffer` screensaver host.
#[derive(Debug)]
pub enum RuntimeError {
    /// Failed to initialize the OS event loop.
    EventLoopCreation(String),
    /// Event loop terminated with a platform error.
    EventLoopRun(String),
    /// Failed to create a borderless fullscreen window.
    WindowCreation(String),
    /// Failed to initialize or present a `softbuffer` software surface.
    Surface(String),
    /// Clock rendering failed.
    Render(RenderError),
    /// Provided Windows `/p` parent window handle is zero or not a live window.
    InvalidPreviewWindow(usize),
    /// Requested platform-specific feature is unavailable on the current OS.
    UnsupportedPlatform(&'static str),
    /// Management GUI executable could not be located or launched for `/c`.
    ConfigUiUnavailable(String),
    /// Win32 child preview window initialization or message loop failed.
    PreviewWindowError(String),
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EventLoopCreation(msg) => write!(f, "failed to create event loop: {msg}"),
            Self::EventLoopRun(msg) => write!(f, "screensaver event loop error: {msg}"),
            Self::WindowCreation(msg) => write!(f, "failed to create screensaver window: {msg}"),
            Self::Surface(msg) => write!(f, "software surface error: {msg}"),
            Self::Render(err) => write!(f, "clock render error: {err}"),
            Self::InvalidPreviewWindow(hwnd) => {
                write!(f, "preview parent window handle ({hwnd}) is not valid")
            }
            Self::UnsupportedPlatform(msg) => write!(f, "{msg}"),
            Self::ConfigUiUnavailable(msg) => {
                write!(f, "could not open PlokPlok settings: {msg}")
            }
            Self::PreviewWindowError(msg) => {
                write!(f, "failed to run embedded preview window: {msg}")
            }
        }
    }
}

impl std::error::Error for RuntimeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Render(err) => Some(err),
            Self::EventLoopCreation(_)
            | Self::EventLoopRun(_)
            | Self::WindowCreation(_)
            | Self::Surface(_)
            | Self::InvalidPreviewWindow(_)
            | Self::UnsupportedPlatform(_)
            | Self::ConfigUiUnavailable(_)
            | Self::PreviewWindowError(_) => None,
        }
    }
}

impl From<RenderError> for RuntimeError {
    fn from(value: RenderError) -> Self {
        Self::Render(value)
    }
}

/// Deterministically assigns [`MonitorRole`]s across detected displays for `mode`.
///
/// - [`MonitorMode::AllDisplays`]: every monitor renders the clock.
/// - [`MonitorMode::PrimaryOnly`]: the primary monitor renders the clock (falling back to index `0`
///   if the OS does not report a primary monitor); all secondary monitors are blanked to `#000000`.
pub fn plan_monitors(
    monitor_count: usize,
    primary_index: Option<usize>,
    mode: MonitorMode,
) -> Vec<MonitorRole> {
    if monitor_count == 0 {
        return Vec::new();
    }
    match mode {
        MonitorMode::AllDisplays => vec![MonitorRole::Clock; monitor_count],
        MonitorMode::PrimaryOnly => {
            let primary = primary_index.filter(|&i| i < monitor_count).unwrap_or(0);
            (0..monitor_count)
                .map(|idx| {
                    if idx == primary {
                        MonitorRole::Clock
                    } else {
                        MonitorRole::Blank
                    }
                })
                .collect()
        }
    }
}

/// Launches the fullscreen PlokPlok screensaver with `options` and blocks until dismissed.
///
/// Never mutates `config.toml` or OS screensaver registration.
pub fn run_screensaver(options: ScreensaverOptions) -> Result<ScreensaverExitReason, RuntimeError> {
    let event_loop =
        EventLoop::new().map_err(|err| RuntimeError::EventLoopCreation(err.to_string()))?;

    let mut host = ScreensaverHost::new(options);
    event_loop
        .run_app(&mut host)
        .map_err(|err| RuntimeError::EventLoopRun(err.to_string()))?;

    if let Some(err) = host.fatal_error.take() {
        return Err(err);
    }
    Ok(host
        .exit_reason
        .unwrap_or(ScreensaverExitReason::WindowClosed))
}

/// Launches an immediate fullscreen live preview of `config` without modifying `config.toml`
/// or OS screensaver registration.
pub fn run_fullscreen_preview(config: AppConfig) -> Result<ScreensaverExitReason, RuntimeError> {
    run_screensaver(ScreensaverOptions {
        config: config.sanitized(),
        mode: ScreensaverMode::Preview,
        dismissal: DismissalConfig::default(),
        max_duration: None,
    })
}

/// Owned per-monitor window and software presentation surface.
struct MonitorWindow {
    window_key: u64,
    role: MonitorRole,
    window: Arc<Window>,
    /// Retained so the underlying display context outlives `surface`.
    _context: SoftbufferContext<Arc<Window>>,
    surface: SoftbufferSurface<Arc<Window>, Arc<Window>>,
    /// Allocated only for [`MonitorRole::Clock`] windows; blank monitors need zero `RenderSurface`.
    render_surface: Option<RenderSurface>,
    last_surface_size: Option<(u32, u32)>,
    needs_paint: bool,
}

impl MonitorWindow {
    fn create(
        event_loop: &ActiveEventLoop,
        window_key: u64,
        role: MonitorRole,
        monitor: Option<MonitorHandle>,
        icon: Option<Icon>,
    ) -> Result<Self, RuntimeError> {
        let mut attrs = WindowAttributes::default()
            .with_title(APP_NAME)
            .with_decorations(false)
            .with_fullscreen(Some(Fullscreen::Borderless(monitor)))
            .with_window_level(WindowLevel::AlwaysOnTop);

        if let Some(window_icon) = icon {
            attrs = attrs.with_window_icon(Some(window_icon));
        }

        #[cfg(target_os = "linux")]
        {
            use winit::platform::wayland::WindowAttributesExtWayland;
            use winit::platform::x11::WindowAttributesExtX11;
            attrs = WindowAttributesExtWayland::with_name(attrs, "plokplok", "plokplok");
            attrs = WindowAttributesExtX11::with_name(attrs, "plokplok", "plokplok");
        }

        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .map_err(|err| RuntimeError::WindowCreation(err.to_string()))?,
        );
        window.set_cursor_visible(false);

        let context = SoftbufferContext::new(Arc::clone(&window))
            .map_err(|err| RuntimeError::Surface(err.to_string()))?;
        let surface = SoftbufferSurface::new(&context, Arc::clone(&window))
            .map_err(|err| RuntimeError::Surface(err.to_string()))?;

        Ok(Self {
            window_key,
            role,
            window,
            _context: context,
            surface,
            render_surface: None,
            last_surface_size: None,
            needs_paint: true,
        })
    }

    fn paint(&mut self, frame: Option<&RenderFrame>) -> Result<(), RuntimeError> {
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(());
        }

        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return Ok(());
        };

        if self.last_surface_size != Some((size.width, size.height)) {
            self.surface
                .resize(w, h)
                .map_err(|err| RuntimeError::Surface(err.to_string()))?;
            self.last_surface_size = Some((size.width, size.height));
        }

        let mut buffer = self
            .surface
            .buffer_mut()
            .map_err(|err| RuntimeError::Surface(err.to_string()))?;

        match self.role {
            MonitorRole::Blank => {
                buffer.fill(0x0000_0000);
            }
            MonitorRole::Clock => {
                if let Some(active_frame) = frame {
                    let render_surface = match &mut self.render_surface {
                        Some(existing) => {
                            existing.resize(size.width, size.height)?;
                            existing
                        }
                        None => self
                            .render_surface
                            .insert(RenderSurface::new(size.width, size.height)?),
                    };
                    ClockRenderer::render(render_surface, active_frame)?;
                    render_surface.copy_xrgb_u32(&mut buffer)?;
                } else {
                    buffer.fill(0x0000_0000);
                }
            }
        }

        buffer
            .present()
            .map_err(|err| RuntimeError::Surface(err.to_string()))?;
        self.needs_paint = false;
        Ok(())
    }
}

struct ScreensaverHost {
    options: ScreensaverOptions,
    scheduler: TickScheduler,
    dismissal: DismissalController,
    started_at: Instant,
    windows: HashMap<WindowId, MonitorWindow>,
    exit_reason: Option<ScreensaverExitReason>,
    fatal_error: Option<RuntimeError>,
}

impl ScreensaverHost {
    fn new(options: ScreensaverOptions) -> Self {
        let sanitized_config = options.config.sanitized();
        let scheduler = TickScheduler::new(sanitized_config.clone());
        let dismissal = DismissalController::new(options.dismissal);
        Self {
            options: ScreensaverOptions {
                config: sanitized_config,
                ..options
            },
            scheduler,
            dismissal,
            started_at: Instant::now(),
            windows: HashMap::new(),
            exit_reason: None,
            fatal_error: None,
        }
    }

    fn elapsed_since_start(&self) -> Duration {
        self.started_at.elapsed()
    }

    fn elapsed_ms(&self) -> u64 {
        self.elapsed_since_start()
            .as_millis()
            .min(u128::from(u64::MAX)) as u64
    }

    fn trigger_exit(&mut self, event_loop: &ActiveEventLoop, reason: ScreensaverExitReason) {
        if self.exit_reason.is_none() {
            self.exit_reason = Some(reason);
        }
        self.cleanup_windows();
        event_loop.exit();
    }

    fn trigger_error(&mut self, event_loop: &ActiveEventLoop, error: RuntimeError) {
        if self.fatal_error.is_none() {
            self.fatal_error = Some(error);
        }
        self.cleanup_windows();
        event_loop.exit();
    }

    fn cleanup_windows(&mut self) {
        for mw in self.windows.values() {
            mw.window.set_cursor_visible(true);
        }
        self.windows.clear();
    }

    fn schedule_next_wake(&self, event_loop: &ActiveEventLoop, next_wake: Duration) {
        let now = Instant::now();
        let mut target = now + next_wake;
        if let Some(max_dur) = self.options.max_duration {
            let deadline = self.started_at + max_dur;
            if deadline < target {
                target = deadline;
            }
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(target));
    }

    fn build_window_icon() -> Option<Icon> {
        let rgba = render_app_icon_rgba8(WINDOW_ICON_SIZE_PX);
        Icon::from_rgba(rgba, WINDOW_ICON_SIZE_PX, WINDOW_ICON_SIZE_PX).ok()
    }

    fn handle_dismissal(&mut self, event_loop: &ActiveEventLoop, decision: DismissalDecision) {
        if let DismissalDecision::Dismiss(reason) = decision {
            self.trigger_exit(event_loop, ScreensaverExitReason::Dismissed(reason));
        }
    }
}

impl ApplicationHandler for ScreensaverHost {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if !self.windows.is_empty() || self.exit_reason.is_some() || self.fatal_error.is_some() {
            return;
        }

        self.started_at = Instant::now();

        let monitors: Vec<MonitorHandle> = event_loop.available_monitors().collect();
        let primary_monitor = event_loop.primary_monitor();
        let primary_index = primary_monitor
            .as_ref()
            .and_then(|pm| monitors.iter().position(|m| m == pm));
        let roles = plan_monitors(
            monitors.len(),
            primary_index,
            self.options.config.monitor_mode,
        );

        let icon = Self::build_window_icon();

        if monitors.is_empty() {
            match MonitorWindow::create(event_loop, 0, MonitorRole::Clock, None, icon) {
                Ok(mw) => {
                    let id = mw.window.id();
                    mw.window.request_redraw();
                    self.windows.insert(id, mw);
                }
                Err(err) => {
                    self.trigger_error(event_loop, err);
                    return;
                }
            }
        } else {
            for (idx, (monitor, role)) in monitors.into_iter().zip(roles).enumerate() {
                match MonitorWindow::create(
                    event_loop,
                    idx as u64,
                    role,
                    Some(monitor),
                    icon.clone(),
                ) {
                    Ok(mw) => {
                        let id = mw.window.id();
                        mw.window.request_redraw();
                        self.windows.insert(id, mw);
                    }
                    Err(err) => {
                        self.trigger_error(event_loop, err);
                        return;
                    }
                }
            }
        }

        let step = self.scheduler.poll(ClockDateTime::now_local(), 0);
        self.schedule_next_wake(event_loop, step.next_wake);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if self.exit_reason.is_some() || self.fatal_error.is_some() {
            return;
        }

        let elapsed = self.elapsed_since_start();

        match event {
            WindowEvent::CloseRequested => {
                self.trigger_exit(event_loop, ScreensaverExitReason::WindowClosed);
            }
            WindowEvent::Resized(PhysicalSize { width, height }) => {
                if width > 0
                    && height > 0
                    && let Some(mw) = self.windows.get_mut(&window_id)
                {
                    mw.needs_paint = true;
                    mw.window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                let frame = self.scheduler.current_frame().cloned();
                if let Some(mw) = self.windows.get_mut(&window_id)
                    && let Err(err) = mw.paint(frame.as_ref())
                {
                    self.trigger_error(event_loop, err);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(window_key) = self.windows.get(&window_id).map(|w| w.window_key) {
                    let decision = self
                        .dismissal
                        .on_cursor_moved(window_key, position.x, position.y, elapsed);
                    self.handle_dismissal(event_loop, decision);
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                ..
            } => {
                let decision = self.dismissal.on_mouse_button_press(elapsed);
                self.handle_dismissal(event_loop, decision);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (f64::from(x), f64::from(y)),
                    MouseScrollDelta::PixelDelta(pos) => (pos.x, pos.y),
                };
                let decision = self.dismissal.on_mouse_wheel(dx, dy, elapsed);
                self.handle_dismissal(event_loop, decision);
            }
            WindowEvent::Touch(touch) if touch.phase == TouchPhase::Started => {
                let decision = self.dismissal.on_touch_start(elapsed);
                self.handle_dismissal(event_loop, decision);
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let is_escape = matches!(event.logical_key, Key::Named(NamedKey::Escape));
                let decision = self.dismissal.on_key_press(is_escape, elapsed);
                self.handle_dismissal(event_loop, decision);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.exit_reason.is_some() || self.fatal_error.is_some() {
            return;
        }

        if let Some(max_dur) = self.options.max_duration
            && self.elapsed_since_start() >= max_dur
        {
            self.trigger_exit(event_loop, ScreensaverExitReason::TimeoutReached);
            return;
        }

        let step = self
            .scheduler
            .poll(ClockDateTime::now_local(), self.elapsed_ms());

        if step.needs_redraw {
            for mw in self.windows.values_mut() {
                if mw.role == MonitorRole::Clock {
                    mw.needs_paint = true;
                    mw.window.request_redraw();
                }
            }
        }

        self.schedule_next_wake(event_loop, step.next_wake);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_monitors_handles_all_displays_and_primary_only() {
        assert_eq!(
            plan_monitors(3, Some(1), MonitorMode::AllDisplays),
            vec![MonitorRole::Clock, MonitorRole::Clock, MonitorRole::Clock]
        );

        assert_eq!(
            plan_monitors(3, Some(1), MonitorMode::PrimaryOnly),
            vec![MonitorRole::Blank, MonitorRole::Clock, MonitorRole::Blank]
        );
    }

    #[test]
    fn plan_monitors_handles_missing_or_out_of_bounds_primary_and_zero_monitors() {
        assert_eq!(
            plan_monitors(2, None, MonitorMode::PrimaryOnly),
            vec![MonitorRole::Clock, MonitorRole::Blank]
        );
        assert_eq!(
            plan_monitors(2, Some(99), MonitorMode::PrimaryOnly),
            vec![MonitorRole::Clock, MonitorRole::Blank]
        );
        assert!(plan_monitors(0, None, MonitorMode::AllDisplays).is_empty());
        assert!(plan_monitors(0, Some(0), MonitorMode::PrimaryOnly).is_empty());
    }

    #[test]
    fn window_icon_builds_cleanly_from_brand_renderer() {
        let icon = ScreensaverHost::build_window_icon();
        assert!(icon.is_some());
    }
}
