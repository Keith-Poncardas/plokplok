//! Per-window jitter-tolerant input dismissal controller for PlokPlok.
//!
//! Absorbs optical mouse micro-jitter below a configurable Euclidean distance threshold
//! (`10.0 px` default) and brief startup launch transients while dismissing immediately on
//! intentional mouse movement, clicks, wheel scrolling, touch input, or key presses.

use std::collections::HashMap;
use std::time::Duration;

/// Default physical-pixel cursor movement threshold before dismissal (ADR-003).
pub const DEFAULT_JITTER_THRESHOLD_PX: f64 = 10.0;

/// Default startup grace window absorbing initial launch clicks/cursor settle.
pub const DEFAULT_STARTUP_GRACE: Duration = Duration::from_millis(250);

/// Tunable configuration for [`DismissalController`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DismissalConfig {
    /// Maximum Euclidean cursor displacement (in physical pixels) ignored as micro-jitter.
    pub jitter_threshold_px: f64,
    /// Brief startup window during which cursor anchors settle and non-Escape transients are ignored.
    pub startup_grace: Duration,
}

impl Default for DismissalConfig {
    fn default() -> Self {
        Self {
            jitter_threshold_px: DEFAULT_JITTER_THRESHOLD_PX,
            startup_grace: DEFAULT_STARTUP_GRACE,
        }
    }
}

/// Reason the screensaver dismissed cleanly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DismissalReason {
    KeyPress,
    MouseClick,
    MouseMoved,
    MouseWheel,
    Touch,
}

/// Output of evaluating an input event against [`DismissalController`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DismissalDecision {
    StayActive,
    Dismiss(DismissalReason),
}

/// Pure, per-window-anchored input dismissal state machine.
#[derive(Debug, Clone)]
pub struct DismissalController {
    config: DismissalConfig,
    anchors: HashMap<u64, (f64, f64)>,
}

impl DismissalController {
    /// Creates a new controller using `config`.
    pub fn new(config: DismissalConfig) -> Self {
        let jitter_threshold_px = if config.jitter_threshold_px.is_finite() {
            config.jitter_threshold_px.max(0.0)
        } else {
            DEFAULT_JITTER_THRESHOLD_PX
        };
        Self {
            config: DismissalConfig {
                jitter_threshold_px,
                startup_grace: config.startup_grace,
            },
            anchors: HashMap::new(),
        }
    }

    /// Returns the sanitized configuration active on this controller.
    pub const fn config(&self) -> DismissalConfig {
        self.config
    }

    /// Evaluates a cursor movement within `window_key` at local physical coordinates `(x, y)`.
    pub fn on_cursor_moved(
        &mut self,
        window_key: u64,
        x: f64,
        y: f64,
        elapsed_since_start: Duration,
    ) -> DismissalDecision {
        if !x.is_finite() || !y.is_finite() {
            return DismissalDecision::StayActive;
        }

        if elapsed_since_start < self.config.startup_grace {
            self.anchors.insert(window_key, (x, y));
            return DismissalDecision::StayActive;
        }

        match self.anchors.get(&window_key).copied() {
            None => {
                self.anchors.insert(window_key, (x, y));
                DismissalDecision::StayActive
            }
            Some((anchor_x, anchor_y)) => {
                let distance = (x - anchor_x).hypot(y - anchor_y);
                if distance > self.config.jitter_threshold_px {
                    DismissalDecision::Dismiss(DismissalReason::MouseMoved)
                } else {
                    DismissalDecision::StayActive
                }
            }
        }
    }

    /// Evaluates a mouse button press event (button releases should not call this method).
    pub fn on_mouse_button_press(&self, elapsed_since_start: Duration) -> DismissalDecision {
        if elapsed_since_start < self.config.startup_grace {
            DismissalDecision::StayActive
        } else {
            DismissalDecision::Dismiss(DismissalReason::MouseClick)
        }
    }

    /// Evaluates a mouse wheel scroll delta.
    pub fn on_mouse_wheel(
        &self,
        delta_x: f64,
        delta_y: f64,
        elapsed_since_start: Duration,
    ) -> DismissalDecision {
        if elapsed_since_start < self.config.startup_grace {
            return DismissalDecision::StayActive;
        }
        let moved_x = delta_x.is_finite() && delta_x.abs() > 0.0;
        let moved_y = delta_y.is_finite() && delta_y.abs() > 0.0;
        if moved_x || moved_y {
            DismissalDecision::Dismiss(DismissalReason::MouseWheel)
        } else {
            DismissalDecision::StayActive
        }
    }

    /// Evaluates a touch start gesture.
    pub fn on_touch_start(&self, elapsed_since_start: Duration) -> DismissalDecision {
        if elapsed_since_start < self.config.startup_grace {
            DismissalDecision::StayActive
        } else {
            DismissalDecision::Dismiss(DismissalReason::Touch)
        }
    }

    /// Evaluates a key press event. `Escape` always dismisses immediately even during startup grace.
    pub fn on_key_press(
        &self,
        is_escape: bool,
        elapsed_since_start: Duration,
    ) -> DismissalDecision {
        if is_escape || elapsed_since_start >= self.config.startup_grace {
            DismissalDecision::Dismiss(DismissalReason::KeyPress)
        } else {
            DismissalDecision::StayActive
        }
    }

    /// Clears the stored cursor anchor for `window_key` when a window is destroyed.
    pub fn remove_window(&mut self, window_key: u64) {
        self.anchors.remove(&window_key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zero_grace_controller() -> DismissalController {
        DismissalController::new(DismissalConfig {
            jitter_threshold_px: DEFAULT_JITTER_THRESHOLD_PX,
            startup_grace: Duration::ZERO,
        })
    }

    #[test]
    fn ignores_micro_jitter_up_to_threshold_and_dismisses_beyond() {
        let mut ctrl = zero_grace_controller();
        let after = Duration::from_secs(1);

        // First move anchors cursor at (500, 300)
        assert_eq!(
            ctrl.on_cursor_moved(0, 500.0, 300.0, after),
            DismissalDecision::StayActive
        );

        // Sub-threshold diagonal jitter: hypot(6, 8) == 10.0 (exact boundary stays active)
        assert_eq!(
            ctrl.on_cursor_moved(0, 506.0, 308.0, after),
            DismissalDecision::StayActive
        );

        // Small wobble around anchor stays active
        assert_eq!(
            ctrl.on_cursor_moved(0, 495.0, 297.0, after),
            DismissalDecision::StayActive
        );

        // Movement exceeding 10.0px triggers clean dismissal
        assert_eq!(
            ctrl.on_cursor_moved(0, 510.1, 300.0, after),
            DismissalDecision::Dismiss(DismissalReason::MouseMoved)
        );
    }

    #[test]
    fn tracks_anchors_independently_per_monitor_window() {
        let mut ctrl = zero_grace_controller();
        let after = Duration::from_secs(2);

        // Monitor 0 anchor near (100, 100)
        assert_eq!(
            ctrl.on_cursor_moved(0, 100.0, 100.0, after),
            DismissalDecision::StayActive
        );
        // Monitor 1 initial cursor report at (1800, 900) must NOT compare against monitor 0's anchor
        assert_eq!(
            ctrl.on_cursor_moved(1, 1800.0, 900.0, after),
            DismissalDecision::StayActive
        );
        // Sub-threshold jitter on monitor 1 stays active
        assert_eq!(
            ctrl.on_cursor_moved(1, 1805.0, 904.0, after),
            DismissalDecision::StayActive
        );
        // >10px move on monitor 1 dismisses
        assert_eq!(
            ctrl.on_cursor_moved(1, 1815.0, 900.0, after),
            DismissalDecision::Dismiss(DismissalReason::MouseMoved)
        );
    }

    #[test]
    fn startup_grace_absorbs_launch_transients_while_honoring_escape_immediately() {
        let mut ctrl = DismissalController::new(DismissalConfig::default());
        let early = Duration::from_millis(100);
        let post_grace = Duration::from_millis(300);

        // Cursor updates anchor during startup grace without dismissing
        assert_eq!(
            ctrl.on_cursor_moved(0, 10.0, 10.0, early),
            DismissalDecision::StayActive
        );
        assert_eq!(
            ctrl.on_cursor_moved(0, 200.0, 200.0, early),
            DismissalDecision::StayActive
        );

        // Non-Escape input during grace stays active
        assert_eq!(
            ctrl.on_mouse_button_press(early),
            DismissalDecision::StayActive
        );
        assert_eq!(
            ctrl.on_mouse_wheel(0.0, 1.0, early),
            DismissalDecision::StayActive
        );
        assert_eq!(ctrl.on_touch_start(early), DismissalDecision::StayActive);
        assert_eq!(
            ctrl.on_key_press(false, early),
            DismissalDecision::StayActive
        );

        // Escape ALWAYS dismisses immediately even during startup grace
        assert_eq!(
            ctrl.on_key_press(true, early),
            DismissalDecision::Dismiss(DismissalReason::KeyPress)
        );

        // After grace, anchor is the last grace position (200, 200)
        assert_eq!(
            ctrl.on_cursor_moved(0, 205.0, 200.0, post_grace),
            DismissalDecision::StayActive
        );
        assert_eq!(
            ctrl.on_cursor_moved(0, 215.0, 200.0, post_grace),
            DismissalDecision::Dismiss(DismissalReason::MouseMoved)
        );
    }

    #[test]
    fn click_scroll_touch_and_keypress_dismiss_after_grace() {
        let ctrl = zero_grace_controller();
        let after = Duration::from_millis(10);

        assert_eq!(
            ctrl.on_mouse_button_press(after),
            DismissalDecision::Dismiss(DismissalReason::MouseClick)
        );
        assert_eq!(
            ctrl.on_mouse_wheel(0.0, 0.0, after),
            DismissalDecision::StayActive
        );
        assert_eq!(
            ctrl.on_mouse_wheel(0.0, -1.0, after),
            DismissalDecision::Dismiss(DismissalReason::MouseWheel)
        );
        assert_eq!(
            ctrl.on_touch_start(after),
            DismissalDecision::Dismiss(DismissalReason::Touch)
        );
        assert_eq!(
            ctrl.on_key_press(false, after),
            DismissalDecision::Dismiss(DismissalReason::KeyPress)
        );
    }

    #[test]
    fn handles_non_finite_coordinates_and_sanitizes_negative_threshold() {
        let mut ctrl = DismissalController::new(DismissalConfig {
            jitter_threshold_px: -5.0,
            startup_grace: Duration::ZERO,
        });
        assert_eq!(ctrl.config().jitter_threshold_px, 0.0);
        assert_eq!(
            ctrl.on_cursor_moved(0, f64::NAN, 10.0, Duration::from_secs(1)),
            DismissalDecision::StayActive
        );
        assert_eq!(
            ctrl.on_mouse_wheel(f64::NAN, 0.0, Duration::from_secs(1)),
            DismissalDecision::StayActive
        );
    }
}
