//! Fasting (handover §8.10): a fast has a start and an end (or is running); it's reached when its length is at least
//! the plan's fasting hours. Only one fast runs at a time. A fast belongs to the day it starts.
//!
//! ```
//! use health::fast::{plan_hours, reached, left_ms};
//! assert_eq!(plan_hours("16:8"), Some(16));
//! let h = 3_600_000;
//! assert!(reached(0, Some(16 * h), 16));
//! assert_eq!(left_ms(0, 12 * h + 40 * 60_000, 16), 3 * h + 20 * 60_000);
//! ```

use crate::HOUR;

/// The plans (§7.5): 12:12, 14:10, 16:8 (the default), 18:6, and the person's own.
pub const PLANS: [&str; 4] = ["12:12", "14:10", "16:8", "18:6"];

/// A plan's fasting hours: `16:8` is 16; the person's own is its first number (1 to 72).
pub fn plan_hours(plan: &str) -> Option<i64> {
    let first = plan.split(':').next()?.trim().parse::<i64>().ok()?;
    (1..=72).contains(&first).then_some(first)
}

/// Whether a fast from `start` to `end` reached `plan_h` hours (a running fast never has).
pub fn reached(start: i64, end: Option<i64>, plan_h: i64) -> bool {
    end.is_some_and(|e| e - start >= plan_h * HOUR)
}

/// Time left of a running fast at `now` (0 once it's done).
pub fn left_ms(start: i64, now: i64, plan_h: i64) -> i64 {
    (start + plan_h * HOUR - now).max(0)
}

/// How long a fast has run, at `now` or its end.
pub fn length_ms(start: i64, end: Option<i64>, now: i64) -> i64 {
    (end.unwrap_or(now) - start).max(0)
}

/// "12:40": hours and minutes of a length.
pub fn clock_text(ms: i64) -> String {
    let m = ms.max(0) / 60_000;
    format!("{}:{:02}", m / 60, m % 60)
}

/// Whether a new fast may start (only one runs at a time).
pub fn may_start(running: &[(i64, Option<i64>)]) -> bool {
    running.iter().all(|(_, end)| end.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans() {
        for p in PLANS {
            assert!(plan_hours(p).is_some());
        }
        assert_eq!(plan_hours("20:4"), Some(20));
        assert_eq!(plan_hours("0:24"), None);
        assert_eq!(plan_hours("x"), None);
    }

    #[test]
    fn fasts() {
        assert!(!reached(0, None, 16));
        assert!(!reached(0, Some(15 * HOUR), 16));
        assert_eq!(left_ms(0, 20 * HOUR, 16), 0);
        assert_eq!(clock_text(12 * HOUR + 40 * 60_000), "12:40");
        assert_eq!(length_ms(0, None, 5 * HOUR), 5 * HOUR);
        assert!(may_start(&[(0, Some(1))]));
        assert!(!may_start(&[(0, None)]));
    }
}
