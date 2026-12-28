//! Deterministic clock representation, formatting, transition-state math, and OLED pixel shift.

use std::f64::consts::PI;

use chrono::{Datelike, Local, Timelike};

use crate::config::{AppConfig, TimeFormat, TransitionMode};

/// Total split-flap animation duration in milliseconds (`docs/design/tokens.json`).
pub const FLIP_TOTAL_MS: u32 = 280;
/// Halfway split-flap hinge crossing duration in milliseconds (`docs/design/tokens.json`).
pub const FLIP_HALF_MS: u32 = 140;
/// Crossfade transition duration in milliseconds (`docs/design/tokens.json`).
pub const CROSSFADE_MS: u32 = 180;
/// Instant transition duration in milliseconds.
pub const INSTANT_MS: u32 = 0;

/// Default maximum OLED burn-in pixel-shift excursion in pixels (`±16px`, within `±12..±24px`).
pub const OLED_SHIFT_DEFAULT_MAX_PX: i16 = 16;
/// Hard safety limit for OLED pixel-shift excursion in pixels (`±24px`).
pub const OLED_SHIFT_HARD_LIMIT_PX: i16 = 24;

/// Coprime horizontal/vertical orbit periods in minutes for even OLED wear distribution.
const OLED_ORBIT_PERIOD_X_MIN: i64 = 47;
const OLED_ORBIT_PERIOD_Y_MIN: i64 = 59;

/// Day of the week for deterministic date caption formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

impl Weekday {
    /// Returns the short 3-letter English weekday name (locale-stable).
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::Mon => "Mon",
            Self::Tue => "Tue",
            Self::Wed => "Wed",
            Self::Thu => "Thu",
            Self::Fri => "Fri",
            Self::Sat => "Sat",
            Self::Sun => "Sun",
        }
    }

    const fn from_chrono(day: chrono::Weekday) -> Self {
        match day {
            chrono::Weekday::Mon => Self::Mon,
            chrono::Weekday::Tue => Self::Tue,
            chrono::Weekday::Wed => Self::Wed,
            chrono::Weekday::Thu => Self::Thu,
            chrono::Weekday::Fri => Self::Fri,
            chrono::Weekday::Sat => Self::Sat,
            chrono::Weekday::Sun => Self::Sun,
        }
    }
}

/// 12-hour meridiem indicator (`AM` / `PM`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Meridiem {
    Am,
    Pm,
}

impl Meridiem {
    /// Uppercase meridiem label rendered in the top-left of the hour card.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Am => "AM",
            Self::Pm => "PM",
        }
    }
}

/// Pure, deterministic wall-clock timestamp decoupled from OS system clocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockDateTime {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub weekday: Weekday,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub millisecond: u16,
}

impl ClockDateTime {
    /// Creates a [`ClockDateTime`] with all calendar and time components safely clamped.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        year: i32,
        month: u8,
        day: u8,
        weekday: Weekday,
        hour: u8,
        minute: u8,
        second: u8,
        millisecond: u16,
    ) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            day: day.clamp(1, 31),
            weekday,
            hour: hour.min(23),
            minute: minute.min(59),
            second: second.min(59),
            millisecond: millisecond.min(999),
        }
    }

    /// Reads the current local operating system date and time.
    pub fn now_local() -> Self {
        let now = Local::now();
        let millis = (now.nanosecond() / 1_000_000).min(999) as u16;
        Self::new(
            now.year(),
            now.month() as u8,
            now.day() as u8,
            Weekday::from_chrono(now.weekday()),
            now.hour() as u8,
            now.minute() as u8,
            now.second().min(59) as u8,
            millis,
        )
    }

    /// Returns a deterministic monotonic minute counter derived from calendar date and hour/minute.
    ///
    /// Consecutive minutes across midnight, month ends, and leap years always increment by `+1`.
    pub fn minute_index(&self) -> i64 {
        let days = days_from_civil(
            i64::from(self.year),
            u32::from(self.month.clamp(1, 12)),
            u32::from(self.day.clamp(1, 31)),
        );
        days * 1_440 + i64::from(self.hour.min(23)) * 60 + i64::from(self.minute.min(59))
    }
}

/// Howard Hinnant's proleptic Gregorian civil-date-to-day-number conversion (days since 1970-01-01).
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400) as u64;
    let m = u64::from(month);
    let d = u64::from(day);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

/// Short 3-letter English month name (locale-stable).
const fn short_month_name(month: u8) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        _ => "Dec",
    }
}

/// Integer pixel offset applied to the clock cluster for OLED burn-in protection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PixelOffset {
    pub x: i16,
    pub y: i16,
}

impl PixelOffset {
    /// Zero offset (`(0, 0)`).
    pub const ZERO: Self = Self { x: 0, y: 0 };
}

/// Computes a deterministic, bounded OLED pixel-shift offset for `minute_index`.
///
/// `max_offset_px` is clamped to `0..=OLED_SHIFT_HARD_LIMIT_PX` (`0..=24`).
/// Uses a smooth periodic Lissajous trajectory with coprime periods (`47` and `59` minutes)
/// so consecutive minutes shift subtly while evenly distributing pixel wear over time.
pub fn oled_pixel_shift_for_minute(minute_index: i64, max_offset_px: i16) -> PixelOffset {
    let limit = max_offset_px.clamp(0, OLED_SHIFT_HARD_LIMIT_PX);
    if limit == 0 {
        return PixelOffset::ZERO;
    }

    let cycle = OLED_ORBIT_PERIOD_X_MIN * OLED_ORBIT_PERIOD_Y_MIN;
    let m = minute_index.rem_euclid(cycle) as f64;
    let theta_x = 2.0 * PI * m / (OLED_ORBIT_PERIOD_X_MIN as f64);
    let theta_y = 2.0 * PI * m / (OLED_ORBIT_PERIOD_Y_MIN as f64);
    let max_f = f64::from(limit);

    let x = (theta_x.sin() * max_f).round().clamp(-max_f, max_f) as i16;
    let y = (theta_y.cos() * max_f).round().clamp(-max_f, max_f) as i16;
    PixelOffset { x, y }
}

/// Returns the deterministic OLED burn-in pixel-shift offset for `dt` when `enabled` is `true`,
/// or [`PixelOffset::ZERO`] when `enabled` is `false`.
pub fn oled_pixel_shift_offset(dt: &ClockDateTime, enabled: bool) -> PixelOffset {
    if !enabled {
        return PixelOffset::ZERO;
    }
    oled_pixel_shift_for_minute(dt.minute_index(), OLED_SHIFT_DEFAULT_MAX_PX)
}

/// Pre-formatted, render-ready snapshot of a single clock instant.
#[derive(Debug, Clone, PartialEq)]
pub struct ClockSnapshot {
    /// Numeric hour for display (`1..=12` in 12h mode, `0..=23` in 24h mode).
    pub hour_display: u8,
    /// Canonical display hour text (`"1"`–`"12"` in 12h matching `fliqlo-reference.jpg`, `"00"`–`"23"` in 24h).
    pub hour_text: String,
    /// Two-digit zero-padded hour text (`"01"`–`"12"` in 12h, `"00"`–`"23"` in 24h) for fixed-cell skins.
    pub hour_padded: String,
    /// Numeric minute (`0..=59`).
    pub minute: u8,
    /// Two-digit zero-padded minute text (`"00"`–`"59"`).
    pub minute_text: String,
    /// Numeric second (`0..=59`).
    pub second: u8,
    /// Two-digit zero-padded second text (`"00"`–`"59"`).
    pub second_text: String,
    /// Whether seconds are enabled in the active configuration.
    pub seconds_visible: bool,
    /// `Some(AM/PM)` in 12h mode, `None` in 24h mode.
    pub meridiem: Option<Meridiem>,
    /// Optional human-readable date caption (e.g. `"Sun, Dec 27"`) when `show_date` is `true`.
    pub date_text: Option<String>,
    /// Clockwise analog hour hand angle in degrees (`0.0..360.0`), advancing smoothly with minutes.
    pub hour_angle_deg: f32,
    /// Clockwise analog minute hand angle in degrees (`0.0..360.0`), advancing smoothly with seconds.
    pub minute_angle_deg: f32,
    /// Clockwise analog second hand angle in degrees (`0.0..360.0`).
    pub second_angle_deg: f32,
    /// Deterministic OLED burn-in pixel offset (`(0, 0)` when disabled).
    pub pixel_shift: PixelOffset,
}

impl ClockSnapshot {
    /// Builds a deterministic [`ClockSnapshot`] from `dt` and `config`.
    pub fn from_datetime(dt: ClockDateTime, config: &AppConfig) -> Self {
        let hour = dt.hour.min(23);
        let minute = dt.minute.min(59);
        let second = dt.second.min(59);
        let month = dt.month.clamp(1, 12);
        let day = dt.day.clamp(1, 31);

        let (hour_display, hour_text, hour_padded, meridiem) = match config.time_format {
            TimeFormat::Hour12 => {
                let m = if hour < 12 {
                    Meridiem::Am
                } else {
                    Meridiem::Pm
                };
                let h12 = match hour % 12 {
                    0 => 12,
                    h => h,
                };
                (h12, h12.to_string(), format!("{h12:02}"), Some(m))
            }
            TimeFormat::Hour24 => {
                let padded = format!("{hour:02}");
                (hour, padded.clone(), padded, None)
            }
        };

        let date_text = if config.show_date {
            Some(format!(
                "{}, {} {}",
                dt.weekday.short_name(),
                short_month_name(month),
                day
            ))
        } else {
            None
        };

        let hour_angle_deg = (f32::from(hour % 12) + f32::from(minute) / 60.0) * 30.0;
        let minute_angle_deg = (f32::from(minute) + f32::from(second) / 60.0) * 6.0;
        let second_angle_deg = f32::from(second) * 6.0;

        Self {
            hour_display,
            hour_text,
            hour_padded,
            minute,
            minute_text: format!("{minute:02}"),
            second,
            second_text: format!("{second:02}"),
            seconds_visible: config.show_seconds,
            meridiem,
            date_text,
            hour_angle_deg,
            minute_angle_deg,
            second_angle_deg,
            pixel_shift: oled_pixel_shift_offset(&dt, config.oled_pixel_shift),
        }
    }
}

/// Bit-like summary of which visible clock fields changed between two snapshots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChangedFields {
    pub hours: bool,
    pub minutes: bool,
    pub seconds: bool,
    pub meridiem: bool,
}

impl ChangedFields {
    /// Computes which visible fields differ between `previous` and `current`.
    ///
    /// When `current.seconds_visible` is `false`, second-only differences are ignored so the
    /// screensaver remains idle between minute ticks.
    pub fn between(previous: &ClockSnapshot, current: &ClockSnapshot) -> Self {
        Self {
            hours: previous.hour_text != current.hour_text,
            minutes: previous.minute_text != current.minute_text,
            seconds: current.seconds_visible && previous.second_text != current.second_text,
            meridiem: previous.meridiem != current.meridiem,
        }
    }

    /// Returns `true` if at least one visible field changed.
    pub const fn any(self) -> bool {
        self.hours || self.minutes || self.seconds || self.meridiem
    }
}

/// Instantaneous interpolation phase for a clock tick transition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TransitionPhase {
    /// Animation has settled or no visible field changed; renderer should show `current` statically.
    Idle,
    /// First half of 2.5D split-flap (`0..140ms`): top half folds down toward the center hinge (`0.0 -> 1.0`).
    FlipTopFolding { eased: f32, raw: f32 },
    /// Second half of 2.5D split-flap (`140..280ms`): new bottom half unfolds from the hinge (`0.0 -> 1.0`).
    FlipBottomUnfolding { eased: f32, raw: f32 },
    /// Linear crossfade (`0..180ms`): blend factor of `current` over `previous` (`0.0 -> 1.0`).
    Crossfade { opacity: f32 },
}

/// Evaluated transition state between `previous` and `current` snapshots at `elapsed_ms`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClockTransition {
    pub mode: TransitionMode,
    pub changed: ChangedFields,
    pub phase: TransitionPhase,
    pub elapsed_ms: u32,
    pub duration_ms: u32,
}

impl ClockTransition {
    /// Evaluates the deterministic transition state at `elapsed_ms`.
    pub fn evaluate(
        previous: &ClockSnapshot,
        current: &ClockSnapshot,
        mode: TransitionMode,
        elapsed_ms: u32,
    ) -> Self {
        let changed = ChangedFields::between(previous, current);
        let duration_ms = mode.duration_ms();

        if !changed.any() || duration_ms == 0 || elapsed_ms >= duration_ms {
            return Self {
                mode,
                changed,
                phase: TransitionPhase::Idle,
                elapsed_ms: elapsed_ms.min(duration_ms),
                duration_ms,
            };
        }

        let phase = match mode {
            TransitionMode::Instant => TransitionPhase::Idle,
            TransitionMode::Fade => {
                let opacity = (elapsed_ms as f32 / duration_ms as f32).clamp(0.0, 1.0);
                TransitionPhase::Crossfade { opacity }
            }
            TransitionMode::Flip => {
                if elapsed_ms < FLIP_HALF_MS {
                    let raw = (elapsed_ms as f32 / FLIP_HALF_MS as f32).clamp(0.0, 1.0);
                    let eased = ease_flip_top_fold(raw);
                    TransitionPhase::FlipTopFolding { eased, raw }
                } else {
                    let second_half_len = FLIP_TOTAL_MS - FLIP_HALF_MS;
                    let raw = ((elapsed_ms - FLIP_HALF_MS) as f32 / second_half_len as f32)
                        .clamp(0.0, 1.0);
                    let eased = ease_flip_bottom_unfold(raw);
                    TransitionPhase::FlipBottomUnfolding { eased, raw }
                }
            }
        };

        Self {
            mode,
            changed,
            phase,
            elapsed_ms,
            duration_ms,
        }
    }

    /// Returns `true` while an animation frame is still in progress.
    pub const fn is_active(&self) -> bool {
        !matches!(self.phase, TransitionPhase::Idle)
    }

    /// Returns remaining milliseconds until the transition settles (`0` when idle).
    pub const fn remaining_ms(&self) -> u32 {
        if self.is_active() {
            self.duration_ms.saturating_sub(self.elapsed_ms)
        } else {
            0
        }
    }
}

/// Design System Section 8 top-half fold-down ease-in: `cubic-bezier(0.55, 0.055, 0.675, 0.19)`.
pub fn ease_flip_top_fold(x: f32) -> f32 {
    cubic_bezier(0.55, 0.055, 0.675, 0.19, x)
}

/// Design System Section 8 bottom-half unfold ease-out: `cubic-bezier(0.215, 0.61, 0.355, 1.0)`.
pub fn ease_flip_bottom_unfold(x: f32) -> f32 {
    cubic_bezier(0.215, 0.61, 0.355, 1.0, x)
}

/// Evaluates a standard CSS 1D `cubic-bezier(x1, y1, x2, y2)` easing function at normalized `x`.
fn cubic_bezier(x1: f64, y1: f64, x2: f64, y2: f64, x: f32) -> f32 {
    let target = f64::from(x);
    if target <= 0.0 {
        return 0.0;
    }
    if target >= 1.0 {
        return 1.0;
    }

    let sample_x = |t: f64| -> f64 {
        let inv = 1.0 - t;
        3.0 * inv * inv * t * x1 + 3.0 * inv * t * t * x2 + t * t * t
    };
    let sample_dx = |t: f64| -> f64 {
        let inv = 1.0 - t;
        3.0 * inv * inv * x1 + 6.0 * inv * t * (x2 - x1) + 3.0 * t * t * (1.0 - x2)
    };
    let sample_y = |t: f64| -> f64 {
        let inv = 1.0 - t;
        3.0 * inv * inv * t * y1 + 3.0 * inv * t * t * y2 + t * t * t
    };

    // Newton-Raphson iterations first for fast convergence.
    let mut t = target;
    for _ in 0..8 {
        let err = sample_x(t) - target;
        if err.abs() < 1e-7 {
            return sample_y(t).clamp(0.0, 1.0) as f32;
        }
        let dx = sample_dx(t);
        if dx.abs() < 1e-6 {
            break;
        }
        t = (t - err / dx).clamp(0.0, 1.0);
    }

    // Guaranteed-convergent bisection fallback.
    let mut lo = 0.0_f64;
    let mut hi = 1.0_f64;
    t = target;
    for _ in 0..24 {
        let val = sample_x(t);
        if (val - target).abs() < 1e-7 {
            break;
        }
        if val < target {
            lo = t;
        } else {
            hi = t;
        }
        t = 0.5 * (lo + hi);
    }

    sample_y(t).clamp(0.0, 1.0) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_dt(hour: u8, minute: u8, second: u8) -> ClockDateTime {
        ClockDateTime::new(2026, 12, 27, Weekday::Sun, hour, minute, second, 0)
    }

    #[test]
    fn formatting_12h_and_24h_across_key_boundaries() {
        let cfg_12 = AppConfig {
            time_format: TimeFormat::Hour12,
            show_seconds: true,
            show_date: true,
            ..AppConfig::default()
        };
        let cfg_24 = AppConfig {
            time_format: TimeFormat::Hour24,
            show_seconds: true,
            show_date: false,
            ..AppConfig::default()
        };

        // Midnight: 00:00:05
        let midnight = sample_dt(0, 0, 5);
        let s12 = ClockSnapshot::from_datetime(midnight, &cfg_12);
        assert_eq!(s12.hour_display, 12);
        assert_eq!(s12.hour_text, "12");
        assert_eq!(s12.hour_padded, "12");
        assert_eq!(s12.minute_text, "00");
        assert_eq!(s12.second_text, "05");
        assert_eq!(s12.meridiem, Some(Meridiem::Am));
        assert_eq!(s12.date_text.as_deref(), Some("Sun, Dec 27"));

        let s24 = ClockSnapshot::from_datetime(midnight, &cfg_24);
        assert_eq!(s24.hour_display, 0);
        assert_eq!(s24.hour_text, "00");
        assert_eq!(s24.hour_padded, "00");
        assert_eq!(s24.meridiem, None);
        assert_eq!(s24.date_text, None);

        // Morning single-digit: 09:05:00 (matches fliqlo-reference.jpg unpadded "9" in 12h)
        let morning = sample_dt(9, 5, 0);
        let m12 = ClockSnapshot::from_datetime(morning, &cfg_12);
        assert_eq!(m12.hour_display, 9);
        assert_eq!(m12.hour_text, "9");
        assert_eq!(m12.hour_padded, "09");
        assert_eq!(m12.minute_text, "05");
        assert_eq!(m12.meridiem, Some(Meridiem::Am));

        let m24 = ClockSnapshot::from_datetime(morning, &cfg_24);
        assert_eq!(m24.hour_text, "09");
        assert_eq!(m24.meridiem, None);

        // Noon: 12:00:00
        let noon = sample_dt(12, 0, 0);
        let n12 = ClockSnapshot::from_datetime(noon, &cfg_12);
        assert_eq!(n12.hour_display, 12);
        assert_eq!(n12.hour_text, "12");
        assert_eq!(n12.meridiem, Some(Meridiem::Pm));

        let n24 = ClockSnapshot::from_datetime(noon, &cfg_24);
        assert_eq!(n24.hour_text, "12");
        assert_eq!(n24.meridiem, None);

        // Afternoon: 13:45:30
        let afternoon = sample_dt(13, 45, 30);
        let a12 = ClockSnapshot::from_datetime(afternoon, &cfg_12);
        assert_eq!(a12.hour_display, 1);
        assert_eq!(a12.hour_text, "1");
        assert_eq!(a12.hour_padded, "01");
        assert_eq!(a12.minute_text, "45");
        assert_eq!(a12.second_text, "30");
        assert_eq!(a12.meridiem, Some(Meridiem::Pm));

        let a24 = ClockSnapshot::from_datetime(afternoon, &cfg_24);
        assert_eq!(a24.hour_text, "13");

        // End of day: 23:59:59
        let eod = sample_dt(23, 59, 59);
        let e12 = ClockSnapshot::from_datetime(eod, &cfg_12);
        assert_eq!(e12.hour_display, 11);
        assert_eq!(e12.hour_text, "11");
        assert_eq!(e12.minute_text, "59");
        assert_eq!(e12.meridiem, Some(Meridiem::Pm));

        let e24 = ClockSnapshot::from_datetime(eod, &cfg_24);
        assert_eq!(e24.hour_text, "23");
    }

    #[test]
    fn analog_hand_angles_are_accurate() {
        let cfg = AppConfig::default();

        let midnight = ClockSnapshot::from_datetime(sample_dt(0, 0, 0), &cfg);
        assert!((midnight.hour_angle_deg - 0.0).abs() < 1e-4);
        assert!((midnight.minute_angle_deg - 0.0).abs() < 1e-4);
        assert!((midnight.second_angle_deg - 0.0).abs() < 1e-4);

        // 03:30:30 -> hour = 3.5 * 30 = 105°, minute = 30.5 * 6 = 183°, second = 30 * 6 = 180°
        let half_past_three = ClockSnapshot::from_datetime(sample_dt(3, 30, 30), &cfg);
        assert!((half_past_three.hour_angle_deg - 105.0).abs() < 1e-4);
        assert!((half_past_three.minute_angle_deg - 183.0).abs() < 1e-4);
        assert!((half_past_three.second_angle_deg - 180.0).abs() < 1e-4);
    }

    #[test]
    fn flip_transition_phases_and_monotonic_easing() {
        let cfg = AppConfig::default();
        let prev = ClockSnapshot::from_datetime(sample_dt(9, 59, 0), &cfg);
        let curr = ClockSnapshot::from_datetime(sample_dt(10, 0, 0), &cfg);

        // First half: 0..140ms (ease-in)
        let mut last_eased = -1.0_f32;
        for ms in [0, 35, 70, 105, 139] {
            let tr = ClockTransition::evaluate(&prev, &curr, TransitionMode::Flip, ms);
            assert!(tr.is_active());
            assert_eq!(tr.remaining_ms(), FLIP_TOTAL_MS - ms);
            assert!(tr.changed.hours && tr.changed.minutes);
            match tr.phase {
                TransitionPhase::FlipTopFolding { eased, raw } => {
                    assert!((0.0..=1.0).contains(&raw));
                    assert!((0.0..=1.0).contains(&eased));
                    assert!(eased >= last_eased);
                    last_eased = eased;
                }
                other => panic!("expected FlipTopFolding at {ms}ms, got {other:?}"),
            }
        }
        // Midpoint of ease-in curve should trail linear 0.5 (slow start).
        assert!(ease_flip_top_fold(0.5) < 0.5);

        // Second half: 140..280ms (ease-out)
        let mut last_unfold = -1.0_f32;
        for ms in [140, 175, 210, 245, 279] {
            let tr = ClockTransition::evaluate(&prev, &curr, TransitionMode::Flip, ms);
            assert!(tr.is_active());
            match tr.phase {
                TransitionPhase::FlipBottomUnfolding { eased, raw } => {
                    assert!((0.0..=1.0).contains(&raw));
                    assert!((0.0..=1.0).contains(&eased));
                    assert!(eased >= last_unfold);
                    last_unfold = eased;
                }
                other => panic!("expected FlipBottomUnfolding at {ms}ms, got {other:?}"),
            }
        }
        // Midpoint of ease-out curve should lead linear 0.5 (fast start, gentle settle).
        assert!(ease_flip_bottom_unfold(0.5) > 0.5);

        // Settled at 280ms and beyond.
        let done = ClockTransition::evaluate(&prev, &curr, TransitionMode::Flip, FLIP_TOTAL_MS);
        assert!(!done.is_active());
        assert_eq!(done.phase, TransitionPhase::Idle);
        assert_eq!(done.remaining_ms(), 0);
    }

    #[test]
    fn fade_and_instant_transitions_and_hidden_seconds_noop() {
        let cfg_no_sec = AppConfig {
            show_seconds: false,
            ..AppConfig::default()
        };
        let t1 = ClockSnapshot::from_datetime(sample_dt(9, 10, 1), &cfg_no_sec);
        let t2 = ClockSnapshot::from_datetime(sample_dt(9, 10, 2), &cfg_no_sec);
        let hidden_sec_tr = ClockTransition::evaluate(&t1, &t2, TransitionMode::Flip, 50);
        assert!(!hidden_sec_tr.changed.any());
        assert!(!hidden_sec_tr.is_active());

        let t3 = ClockSnapshot::from_datetime(sample_dt(9, 11, 0), &cfg_no_sec);
        let fade_mid = ClockTransition::evaluate(&t2, &t3, TransitionMode::Fade, 90);
        assert!(fade_mid.is_active());
        assert_eq!(fade_mid.remaining_ms(), 90);
        match fade_mid.phase {
            TransitionPhase::Crossfade { opacity } => assert!((opacity - 0.5).abs() < 1e-4),
            other => panic!("expected Crossfade, got {other:?}"),
        }

        let fade_done = ClockTransition::evaluate(&t2, &t3, TransitionMode::Fade, CROSSFADE_MS);
        assert!(!fade_done.is_active());

        let instant = ClockTransition::evaluate(&t2, &t3, TransitionMode::Instant, 0);
        assert!(!instant.is_active());
        assert_eq!(instant.phase, TransitionPhase::Idle);
    }

    #[test]
    fn meridiem_change_detected_at_noon_and_midnight() {
        let cfg = AppConfig {
            time_format: TimeFormat::Hour12,
            ..AppConfig::default()
        };
        let before_noon = ClockSnapshot::from_datetime(sample_dt(11, 59, 59), &cfg);
        let noon = ClockSnapshot::from_datetime(sample_dt(12, 0, 0), &cfg);
        let changed_noon = ChangedFields::between(&before_noon, &noon);
        assert!(changed_noon.hours && changed_noon.minutes && changed_noon.meridiem);

        let before_midnight = ClockSnapshot::from_datetime(sample_dt(23, 59, 59), &cfg);
        let midnight = ClockSnapshot::from_datetime(sample_dt(0, 0, 0), &cfg);
        let changed_midnight = ChangedFields::between(&before_midnight, &midnight);
        assert!(changed_midnight.hours && changed_midnight.minutes && changed_midnight.meridiem);
    }

    #[test]
    fn oled_shift_disabled_is_zero_and_stable_within_same_minute() {
        let dt_start = sample_dt(14, 22, 0);
        assert_eq!(oled_pixel_shift_offset(&dt_start, false), PixelOffset::ZERO);

        let baseline = oled_pixel_shift_offset(&dt_start, true);
        for sec in 0..=59 {
            let dt = ClockDateTime::new(2026, 12, 27, Weekday::Sun, 14, 22, sec, 500);
            assert_eq!(oled_pixel_shift_offset(&dt, true), baseline);
        }
    }

    #[test]
    fn oled_shift_bounded_and_smooth_over_24_hours() {
        let mut prev = oled_pixel_shift_for_minute(0, OLED_SHIFT_DEFAULT_MAX_PX);
        let mut distinct = std::collections::HashSet::new();
        distinct.insert((prev.x, prev.y));

        for minute in 1..=1_440 {
            let cur = oled_pixel_shift_for_minute(minute, OLED_SHIFT_DEFAULT_MAX_PX);
            assert!(cur.x.abs() <= OLED_SHIFT_DEFAULT_MAX_PX);
            assert!(cur.y.abs() <= OLED_SHIFT_DEFAULT_MAX_PX);
            assert!((cur.x - prev.x).abs() <= 4);
            assert!((cur.y - prev.y).abs() <= 4);
            distinct.insert((cur.x, cur.y));
            prev = cur;
        }

        // Orbit explores many distinct coordinates over a day rather than oscillating on 2 points.
        assert!(distinct.len() > 100);

        // Hard limit caps excessive max_offset_px inputs safely to ±24px.
        for minute in 0..200 {
            let capped = oled_pixel_shift_for_minute(minute, 500);
            assert!(capped.x.abs() <= OLED_SHIFT_HARD_LIMIT_PX);
            assert!(capped.y.abs() <= OLED_SHIFT_HARD_LIMIT_PX);
        }
        assert_eq!(oled_pixel_shift_for_minute(10, -5), PixelOffset::ZERO);
    }

    #[test]
    fn minute_index_increments_smoothly_across_midnight_and_leap_day() {
        let feb28_2359 = ClockDateTime::new(2024, 2, 28, Weekday::Wed, 23, 59, 0, 0);
        let feb29_0000 = ClockDateTime::new(2024, 2, 29, Weekday::Thu, 0, 0, 0, 0);
        let mar01_0000 = ClockDateTime::new(2024, 3, 1, Weekday::Fri, 0, 0, 0, 0);
        assert_eq!(feb29_0000.minute_index() - feb28_2359.minute_index(), 1);
        assert_eq!(mar01_0000.minute_index() - feb29_0000.minute_index(), 1_440);
    }

    #[test]
    fn invalid_datetime_fields_clamp_without_panicking() {
        let clamped = ClockDateTime::new(2026, 0, 99, Weekday::Mon, 99, 99, 99, 5000);
        assert_eq!(clamped.month, 1);
        assert_eq!(clamped.day, 31);
        assert_eq!(clamped.hour, 23);
        assert_eq!(clamped.minute, 59);
        assert_eq!(clamped.second, 59);
        assert_eq!(clamped.millisecond, 999);
    }
}
