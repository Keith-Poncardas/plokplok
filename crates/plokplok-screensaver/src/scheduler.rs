//! Idle-first smart tick and transition animation scheduler for PlokPlok.
//!
//! Computes exact wake intervals so static screensaver frames consume zero active render CPU
//! between whole-minute or whole-second boundaries while animating smoothly at ~60 FPS strictly
//! inside active 280ms split-flap or 180ms crossfade windows.

use std::time::Duration;

use plokplok_core::{
    AppConfig, ChangedFields, ClockDateTime, ClockSkin, ClockSnapshot, TransitionMode,
};
use plokplok_render::RenderFrame;

/// Target frame interval during active transitions (`~60 FPS`).
pub const ANIMATION_FRAME_INTERVAL_MS: u32 = 16;

/// Returns the exact duration remaining from `dt` until the next whole second boundary (`1..=1000 ms`).
pub fn duration_until_next_second(dt: ClockDateTime) -> Duration {
    let ms = 1_000_u64.saturating_sub(u64::from(dt.millisecond.min(999)));
    Duration::from_millis(ms.max(1))
}

/// Returns the exact duration remaining from `dt` until the next whole minute boundary (`1..=60_000 ms`).
pub fn duration_until_next_minute(dt: ClockDateTime) -> Duration {
    let remaining_secs = 60_u64.saturating_sub(u64::from(dt.second.min(59)));
    let ms = (remaining_secs * 1_000).saturating_sub(u64::from(dt.millisecond.min(999)));
    Duration::from_millis(ms.max(1))
}

/// Returns the exact idle wake duration for `dt` given whether seconds are visible.
pub fn duration_until_next_tick(dt: ClockDateTime, show_seconds: bool) -> Duration {
    if show_seconds {
        duration_until_next_second(dt)
    } else {
        duration_until_next_minute(dt)
    }
}

/// Result of advancing [`TickScheduler`] for a wall-clock instant and monotonic timestamp.
#[derive(Debug, Clone)]
pub struct ScheduleStep {
    /// New frame to render when `needs_redraw` is `true`, or `None` when idle and unchanged.
    pub frame: Option<RenderFrame>,
    /// Exact duration until the event loop should wake next.
    pub next_wake: Duration,
    /// `true` iff clock windows must re-render and present this frame.
    pub needs_redraw: bool,
    /// `true` while a split-flap or crossfade transition is actively animating.
    pub is_animating: bool,
}

/// Deterministic, OS-clock-independent tick and animation scheduler.
#[derive(Debug, Clone)]
pub struct TickScheduler {
    config: AppConfig,
    effective_mode: TransitionMode,
    previous: Option<ClockSnapshot>,
    current: Option<ClockSnapshot>,
    transition_started_at_ms: Option<u64>,
    last_frame: Option<RenderFrame>,
}

impl TickScheduler {
    /// Creates a new scheduler for `config` (sanitized automatically).
    pub fn new(config: AppConfig) -> Self {
        let sanitized = config.sanitized();
        let effective_mode = sanitized
            .skin_id
            .effective_transition(sanitized.transition_mode);
        Self {
            config: sanitized,
            effective_mode,
            previous: None,
            current: None,
            transition_started_at_ms: None,
            last_frame: None,
        }
    }

    /// Returns the active sanitized configuration.
    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    /// Returns the effective transition mode after honoring the active skin's capabilities.
    pub const fn effective_transition_mode(&self) -> TransitionMode {
        self.effective_mode
    }

    /// Returns the most recently generated [`RenderFrame`], if polled at least once.
    pub fn current_frame(&self) -> Option<&RenderFrame> {
        self.last_frame.as_ref()
    }

    /// Evaluates wall-clock `dt` at monotonic timestamp `now_ms` and returns the next render/sleep step.
    pub fn poll(&mut self, dt: ClockDateTime, now_ms: u64) -> ScheduleStep {
        let next_snapshot = ClockSnapshot::from_datetime(dt, &self.config);

        // Initial poll: emit a settled static frame and sleep until the next tick boundary.
        let Some(curr) = self.current.clone() else {
            let frame = RenderFrame::static_frame(next_snapshot.clone(), self.config.clone());
            self.previous = Some(next_snapshot.clone());
            self.current = Some(next_snapshot);
            self.transition_started_at_ms = None;
            self.last_frame = Some(frame.clone());

            return ScheduleStep {
                frame: Some(frame),
                next_wake: duration_until_next_tick(dt, self.config.show_seconds),
                needs_redraw: true,
                is_animating: false,
            };
        };

        let changed = ChangedFields::between(&curr, &next_snapshot);
        let date_changed = curr.date_text != next_snapshot.date_text;
        let shift_changed = curr.pixel_shift != next_snapshot.pixel_shift;

        // Visible clock field changed: start a transition (or settle immediately in Instant mode).
        if changed.any() {
            let previous = curr;
            let current = next_snapshot;
            let frame =
                RenderFrame::animated(previous.clone(), current.clone(), self.config.clone(), 0);

            if frame.transition.is_active() {
                let wait_ms = frame
                    .transition
                    .remaining_ms()
                    .clamp(1, ANIMATION_FRAME_INTERVAL_MS);
                self.previous = Some(previous);
                self.current = Some(current);
                self.transition_started_at_ms = Some(now_ms);
                self.last_frame = Some(frame.clone());

                return ScheduleStep {
                    frame: Some(frame),
                    next_wake: Duration::from_millis(u64::from(wait_ms)),
                    needs_redraw: true,
                    is_animating: true,
                };
            }

            // Instant mode or zero-duration transition settles in one static frame.
            let settled = RenderFrame::static_frame(current.clone(), self.config.clone());
            self.previous = Some(current.clone());
            self.current = Some(current);
            self.transition_started_at_ms = None;
            self.last_frame = Some(settled.clone());

            return ScheduleStep {
                frame: Some(settled),
                next_wake: duration_until_next_tick(dt, self.config.show_seconds),
                needs_redraw: true,
                is_animating: false,
            };
        }

        // Date caption or OLED shift changed without a time-digit delta (e.g., 24h clock jump).
        if date_changed || shift_changed {
            let settled = RenderFrame::static_frame(next_snapshot.clone(), self.config.clone());
            self.previous = Some(next_snapshot.clone());
            self.current = Some(next_snapshot);
            self.transition_started_at_ms = None;
            self.last_frame = Some(settled.clone());

            return ScheduleStep {
                frame: Some(settled),
                next_wake: duration_until_next_tick(dt, self.config.show_seconds),
                needs_redraw: true,
                is_animating: false,
            };
        }

        // Advance active transition if one is running.
        if let Some(started_ms) = self.transition_started_at_ms {
            let elapsed_ms = now_ms.saturating_sub(started_ms).min(u64::from(u32::MAX)) as u32;
            let prev = self.previous.clone().unwrap_or_else(|| curr.clone());
            let frame = RenderFrame::animated(prev, curr.clone(), self.config.clone(), elapsed_ms);

            if frame.transition.is_active() {
                let wait_ms = frame
                    .transition
                    .remaining_ms()
                    .clamp(1, ANIMATION_FRAME_INTERVAL_MS);
                self.last_frame = Some(frame.clone());

                return ScheduleStep {
                    frame: Some(frame),
                    next_wake: Duration::from_millis(u64::from(wait_ms)),
                    needs_redraw: true,
                    is_animating: true,
                };
            }

            // Transition completed: emit the final settled static frame and return to idle sleep.
            let settled = RenderFrame::static_frame(curr.clone(), self.config.clone());
            self.previous = Some(curr);
            self.transition_started_at_ms = None;
            self.last_frame = Some(settled.clone());

            return ScheduleStep {
                frame: Some(settled),
                next_wake: duration_until_next_tick(dt, self.config.show_seconds),
                needs_redraw: true,
                is_animating: false,
            };
        }

        // Idle & unchanged (e.g., spurious OS wakeup or early timer return): zero render work.
        ScheduleStep {
            frame: None,
            next_wake: duration_until_next_tick(dt, self.config.show_seconds),
            needs_redraw: false,
            is_animating: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plokplok_core::{CROSSFADE_MS, FLIP_TOTAL_MS, SkinId, TransitionPhase, Weekday};

    fn dt(hour: u8, minute: u8, second: u8, ms: u16) -> ClockDateTime {
        ClockDateTime::new(2026, 12, 28, Weekday::Mon, hour, minute, second, ms)
    }

    #[test]
    fn exact_second_and_minute_boundary_durations() {
        assert_eq!(
            duration_until_next_second(dt(10, 0, 0, 0)),
            Duration::from_millis(1_000)
        );
        assert_eq!(
            duration_until_next_second(dt(10, 0, 5, 250)),
            Duration::from_millis(750)
        );
        assert_eq!(
            duration_until_next_second(dt(10, 0, 59, 999)),
            Duration::from_millis(1)
        );

        assert_eq!(
            duration_until_next_minute(dt(10, 0, 0, 0)),
            Duration::from_millis(60_000)
        );
        assert_eq!(
            duration_until_next_minute(dt(10, 0, 15, 400)),
            Duration::from_millis(44_600)
        );
        assert_eq!(
            duration_until_next_minute(dt(10, 0, 59, 999)),
            Duration::from_millis(1)
        );
    }

    #[test]
    fn minute_idle_mode_sleeps_without_redrawing_on_spurious_wakeups() {
        let cfg = AppConfig {
            skin_id: SkinId::ClassicDark,
            show_seconds: false,
            transition_mode: TransitionMode::Flip,
            ..AppConfig::default()
        };
        let mut sched = TickScheduler::new(cfg);

        // Initial render at 10:05:12.200 -> sleeps 47_800ms until 10:06:00.000
        let first = sched.poll(dt(10, 5, 12, 200), 0);
        assert!(first.needs_redraw);
        assert!(!first.is_animating);
        assert!(first.frame.is_some());
        assert_eq!(first.next_wake, Duration::from_millis(47_800));

        // Spurious wakeup 20s later: zero redraw, exact remaining sleep 27_800ms
        let spurious = sched.poll(dt(10, 5, 32, 200), 20_000);
        assert!(!spurious.needs_redraw);
        assert!(!spurious.is_animating);
        assert!(spurious.frame.is_none());
        assert_eq!(spurious.next_wake, Duration::from_millis(27_800));

        // Early OS timer wakeup 3ms before minute roll: still zero redraw
        let early = sched.poll(dt(10, 5, 59, 997), 47_797);
        assert!(!early.needs_redraw);
        assert_eq!(early.next_wake, Duration::from_millis(3));
    }

    #[test]
    fn flip_animation_wakes_at_60fps_then_settles_to_idle_sleep() {
        let cfg = AppConfig {
            skin_id: SkinId::ClassicDark,
            show_seconds: false,
            transition_mode: TransitionMode::Flip,
            ..AppConfig::default()
        };
        let mut sched = TickScheduler::new(cfg);

        let _ = sched.poll(dt(10, 5, 0, 0), 0);

        // Minute ticks at t = 60_000ms -> starts 280ms flip animation
        let start = sched.poll(dt(10, 6, 0, 0), 60_000);
        assert!(start.needs_redraw);
        assert!(start.is_animating);
        assert_eq!(
            start.next_wake,
            Duration::from_millis(u64::from(ANIMATION_FRAME_INTERVAL_MS))
        );

        // Near end of 280ms window (270ms elapsed -> 10ms remaining, clamped below 16ms)
        let near_end = sched.poll(dt(10, 6, 0, 270), 60_270);
        assert!(near_end.needs_redraw);
        assert!(near_end.is_animating);
        assert_eq!(near_end.next_wake, Duration::from_millis(10));

        // Exactly at 280ms -> settles cleanly to static frame and sleeps 59_720ms
        let settled = sched.poll(dt(10, 6, 0, 280), 60_000 + u64::from(FLIP_TOTAL_MS));
        assert!(settled.needs_redraw);
        assert!(!settled.is_animating);
        assert_eq!(
            settled
                .frame
                .as_ref()
                .expect("settled frame")
                .transition
                .phase,
            TransitionPhase::Idle
        );
        assert_eq!(settled.next_wake, Duration::from_millis(59_720));

        // Next spurious wakeup performs zero work
        let idle = sched.poll(dt(10, 6, 10, 0), 70_000);
        assert!(!idle.needs_redraw);
        assert_eq!(idle.next_wake, Duration::from_millis(50_000));
    }

    #[test]
    fn non_flip_skin_uses_180ms_crossfade_and_instant_mode_skips_animation() {
        // Midnight OLED degrades Flip -> 180ms Crossfade
        let cfg_oled = AppConfig {
            skin_id: SkinId::MidnightOled,
            show_seconds: true,
            transition_mode: TransitionMode::Flip,
            ..AppConfig::default()
        };
        let mut sched = TickScheduler::new(cfg_oled);
        assert_eq!(sched.effective_transition_mode(), TransitionMode::Fade);

        let _ = sched.poll(dt(10, 0, 0, 0), 0);
        let tick = sched.poll(dt(10, 0, 1, 0), 1_000);
        assert!(tick.is_animating);
        assert_eq!(tick.next_wake, Duration::from_millis(16));

        let almost = sched.poll(dt(10, 0, 1, 175), 1_175);
        assert!(almost.is_animating);
        assert_eq!(almost.next_wake, Duration::from_millis(5));

        let done = sched.poll(dt(10, 0, 1, 180), 1_000 + u64::from(CROSSFADE_MS));
        assert!(!done.is_animating);
        assert!(done.needs_redraw);
        assert_eq!(done.next_wake, Duration::from_millis(820));

        // Instant mode never enters animation loop
        let cfg_instant = AppConfig {
            skin_id: SkinId::ClassicDark,
            show_seconds: true,
            transition_mode: TransitionMode::Instant,
            ..AppConfig::default()
        };
        let mut instant_sched = TickScheduler::new(cfg_instant);
        let _ = instant_sched.poll(dt(10, 0, 0, 0), 0);
        let instant_tick = instant_sched.poll(dt(10, 0, 1, 50), 1_050);
        assert!(instant_tick.needs_redraw);
        assert!(!instant_tick.is_animating);
        assert_eq!(instant_tick.next_wake, Duration::from_millis(950));
    }

    #[test]
    fn detects_midnight_date_rollover_oled_shift_and_clock_jumps() {
        let cfg = AppConfig {
            skin_id: SkinId::ClassicDark,
            show_seconds: false,
            show_date: true,
            oled_pixel_shift: true,
            transition_mode: TransitionMode::Instant,
            ..AppConfig::default()
        };
        let mut sched = TickScheduler::new(cfg);

        let day1 = ClockDateTime::new(2026, 12, 28, Weekday::Mon, 23, 59, 0, 0);
        let first = sched.poll(day1, 0);
        assert!(first.needs_redraw);

        // Midnight rollover
        let day2 = ClockDateTime::new(2026, 12, 29, Weekday::Tue, 0, 0, 0, 0);
        let midnight = sched.poll(day2, 60_000);
        assert!(midnight.needs_redraw);
        assert_eq!(
            midnight
                .frame
                .as_ref()
                .unwrap()
                .current
                .date_text
                .as_deref(),
            Some("Tue, Dec 29")
        );

        // Exact 24-hour jump (same HH:MM, different date + OLED minute_index)
        let day3_same_hm = ClockDateTime::new(2026, 12, 30, Weekday::Wed, 0, 0, 0, 0);
        let jumped = sched.poll(day3_same_hm, 65_000);
        assert!(jumped.needs_redraw);
        assert_eq!(
            jumped.frame.as_ref().unwrap().current.date_text.as_deref(),
            Some("Wed, Dec 30")
        );

        // Backward NTP / DST wall-clock jump handles cleanly without panic
        let rolled_back = ClockDateTime::new(2026, 12, 29, Weekday::Tue, 23, 0, 10, 500);
        let back = sched.poll(rolled_back, 70_000);
        assert!(back.needs_redraw);
        assert_eq!(back.next_wake, Duration::from_millis(49_500));
    }
}
