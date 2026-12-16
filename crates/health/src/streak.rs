//! Streaks and the month grid (handover §8.6). A day reaches a goal when its total is at or above that day's goal.
//! A run counts consecutive reached days ending today (if reached) or yesterday. The month grid: reached ≥ 100%
//! (filled, ✓), over half ≥ 50%, under half < 50%, with words for screen readers.
//!
//! ```
//! use health::streak::{run, best};
//! // oldest first, today last: today isn't reached yet, so the run ends yesterday
//! let days = [(9000, 8000), (8000, 8000), (8100, 8000), (100, 8000)];
//! assert_eq!(run(&days), 3);
//! assert_eq!(best(&days), 3);
//! ```

/// How far a day got.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// No goal, or a day still to come.
    Nothing,
    /// Under half.
    UnderHalf,
    /// Half or more.
    OverHalf,
    /// Reached.
    Reached,
}

/// A day's level from its total and goal.
pub fn level(total: i64, goal: i64) -> Level {
    if goal <= 0 {
        return Level::Nothing;
    }
    if total >= goal {
        Level::Reached
    } else if total.saturating_mul(2) >= goal {
        Level::OverHalf
    } else {
        Level::UnderHalf
    }
}

/// Percent of the goal, whole (0 without a goal).
pub fn percent(total: i64, goal: i64) -> i64 {
    if goal <= 0 {
        0
    } else {
        total.max(0).saturating_mul(100) / goal
    }
}

fn reached((total, goal): (i64, i64)) -> bool {
    goal > 0 && total >= goal
}

/// The current run, from (total, goal) per day, oldest first with today last.
pub fn run(days: &[(i64, i64)]) -> i64 {
    let mut it = days.iter().rev().peekable();
    if let Some(today) = it.peek() {
        if !reached(**today) {
            it.next();
        }
    }
    it.take_while(|d| reached(**d)).count() as i64
}

/// The best run in the days given.
pub fn best(days: &[(i64, i64)]) -> i64 {
    let mut best = 0;
    let mut now = 0;
    for d in days {
        if reached(*d) {
            now += 1;
            best = best.max(now);
        } else {
            now = 0;
        }
    }
    best
}

/// Days reached out of the days given.
pub fn reached_count(days: &[(i64, i64)]) -> i64 {
    days.iter().filter(|d| reached(**d)).count() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels() {
        assert_eq!(level(8000, 8000), Level::Reached);
        assert_eq!(level(4000, 8000), Level::OverHalf);
        assert_eq!(level(3999, 8000), Level::UnderHalf);
        assert_eq!(level(10, 0), Level::Nothing);
        assert_eq!(percent(6240, 8000), 78);
    }

    #[test]
    fn runs() {
        assert_eq!(run(&[]), 0);
        assert_eq!(run(&[(1, 1), (1, 1), (1, 1)]), 3);
        assert_eq!(run(&[(1, 1), (0, 1), (0, 1)]), 0);
        assert_eq!(run(&[(1, 1), (0, 1), (1, 1)]), 1);
        assert_eq!(best(&[(1, 1), (1, 1), (0, 1), (1, 1)]), 2);
        assert_eq!(reached_count(&[(1, 1), (0, 1), (5, 0)]), 1);
    }
}
