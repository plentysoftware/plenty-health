//! Move minutes (handover §8.5). A minute counts **once** if any of these is true: it's inside a workout logged
//! Moderate or Hard; it's inside an exercise session from Health Connect; or it has 100 or more steps from the
//! chosen source. A weekly goal adds the days of the week (first day from Format).
//!
//! ```
//! use health::moving::{move_minutes, Span};
//! let m = 60_000;
//! let workout = Span { start: 0, end: 30 * m };
//! let brisk = (20 * m, 40 * m, 2_000); // 100 steps a minute
//! assert_eq!(move_minutes(&[workout], &[brisk], (0, 24 * 60 * m)), 40);
//! ```

use std::collections::BTreeSet;

use crate::MINUTE;

/// A stretch of time `[start, end)` in ms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// Start (ms).
    pub start: i64,
    /// End (ms).
    pub end: i64,
}

fn add_minutes(set: &mut BTreeSet<i64>, start: i64, end: i64, day: (i64, i64)) {
    let s = start.max(day.0);
    let e = end.min(day.1);
    if e <= s {
        return;
    }
    let first = s.div_euclid(MINUTE);
    let last = (e - 1).div_euclid(MINUTE);
    // never more than a day's worth, whatever came in
    for m in first..=last.min(first + 1500) {
        set.insert(m);
    }
}

/// Move minutes in the day `[day.0, day.1)`: `counted` are Moderate or Hard workouts and Health Connect exercise
/// sessions; `steps` are step counts over stretches (start, end, steps) from the chosen source.
pub fn move_minutes(counted: &[Span], steps: &[(i64, i64, i64)], day: (i64, i64)) -> i64 {
    let mut set = BTreeSet::new();
    for s in counted {
        add_minutes(&mut set, s.start, s.end, day);
    }
    for (start, end, n) in steps {
        let len = end - start;
        if len <= 0 {
            continue;
        }
        // 100 or more steps a minute across the stretch
        if i128::from(*n) * i128::from(MINUTE) >= 100 * i128::from(len) {
            add_minutes(&mut set, *start, *end, day);
        }
    }
    set.len() as i64
}

/// Whether a logged workout's effort counts.
pub fn counts(effort: crate::model::Effort) -> bool {
    !matches!(effort, crate::model::Effort::Easy)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: (i64, i64) = (0, 24 * 60 * MINUTE);

    #[test]
    fn overlaps_count_once() {
        let a = Span {
            start: 0,
            end: 30 * MINUTE,
        };
        let b = Span {
            start: 10 * MINUTE,
            end: 40 * MINUTE,
        };
        assert_eq!(move_minutes(&[a, b], &[], DAY), 40);
    }

    #[test]
    fn slow_steps_dont_count() {
        assert_eq!(move_minutes(&[], &[(0, 10 * MINUTE, 999)], DAY), 0);
        assert_eq!(move_minutes(&[], &[(0, 10 * MINUTE, 1000)], DAY), 10);
        assert_eq!(move_minutes(&[], &[(5, 5, 1000)], DAY), 0);
    }

    #[test]
    fn only_inside_the_day() {
        let a = Span {
            start: -30 * MINUTE,
            end: 30 * MINUTE,
        };
        assert_eq!(move_minutes(&[a], &[], DAY), 30);
        assert!(counts(crate::model::Effort::Hard));
        assert!(!counts(crate::model::Effort::Easy));
    }
}
