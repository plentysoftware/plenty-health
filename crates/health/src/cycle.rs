//! Cycle estimates (handover §8.11). Dates only; never "safe days", never a chance of pregnancy, never contraception
//! advice. While Pause estimates is set, nothing is estimated anywhere.
//!
//! - A period starts on the first day logged Light, Medium or Heavy after at least 3 days without such a day
//!   (spotting alone never starts a period).
//! - Cycle length is the mean of the last up to 6 complete cycles 15 to 60 days long; before two exist, the usual
//!   cycle length. Period length the same way (2 to 10 days) or the usual period length.
//! - Next period = last start + cycle length. Fertile days (when shown): ovulation = next start − 14, fertile =
//!   ovulation − 5 to ovulation + 1; a Peak ovulation test this cycle moves ovulation to the day after it.
//! - Irregular (a spread of more than 9 days across the cycles used): the next period is a range.
//!
//! ```
//! use health::cycle::{estimate, Logged, Usual};
//! use jiff::civil::date;
//! let logged = vec![
//!     Logged::flow(date(2026, 11, 3), "medium"),
//!     Logged::flow(date(2026, 12, 1), "heavy"),
//! ];
//! let e = estimate(&logged, Usual::default(), date(2026, 12, 12)).unwrap();
//! assert_eq!(e.cycle_day, 12);
//! assert_eq!(e.next.0, date(2026, 12, 29)); // one cycle so far: the usual 28 days
//! ```

use jiff::civil::Date;

use crate::day::{add_days, days_between};

/// A logged cycle day, as the estimates need it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Logged {
    /// The day.
    pub date: Date,
    /// `none`, `spotting`, `light`, `medium`, `heavy`.
    pub flow: String,
    /// `negative`, `high`, `peak`, or empty.
    pub test: String,
}

impl Logged {
    /// A day with flow only.
    pub fn flow(date: Date, flow: &str) -> Logged {
        Logged {
            date,
            flow: flow.into(),
            test: String::new(),
        }
    }

    /// A day with an ovulation test only.
    pub fn test(date: Date, test: &str) -> Logged {
        Logged {
            date,
            flow: "none".into(),
            test: test.into(),
        }
    }

    fn bleeding(&self) -> bool {
        matches!(self.flow.as_str(), "light" | "medium" | "heavy")
    }

    fn any_flow(&self) -> bool {
        self.bleeding() || self.flow == "spotting"
    }
}

/// The person's usual lengths and choices (Settings › Cycle).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Usual {
    /// Usual period length (2 to 10 days).
    pub period: i64,
    /// Usual cycle length (15 to 60 days).
    pub cycle: i64,
    /// Estimates are paused (pregnant, breastfeeding, after menopause, other).
    pub paused: bool,
}

impl Default for Usual {
    fn default() -> Self {
        Usual {
            period: 5,
            cycle: 28,
            paused: false,
        }
    }
}

/// What the Cycle screen, Today and the reminders show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Estimate {
    /// The last period's first day.
    pub last_start: Date,
    /// Today's cycle day (1 on the first day).
    pub cycle_day: i64,
    /// The cycle length used.
    pub cycle_len: i64,
    /// The period length used.
    pub period_len: i64,
    /// The next period: the expected day, or the earliest and latest when irregular (equal when regular).
    pub next: (Date, Date),
    /// Irregular cycles.
    pub irregular: bool,
    /// Estimated ovulation.
    pub ovulation: Date,
    /// Fertile days, first and last (shown only when the person has them on).
    pub fertile: (Date, Date),
    /// How many cycles the estimate came from (0: the usual lengths).
    pub from_cycles: usize,
}

/// Period starts, oldest first.
pub fn starts(logged: &[Logged]) -> Vec<Date> {
    let mut days: Vec<&Logged> = logged.iter().collect();
    days.sort_by_key(|l| l.date);
    let bleeding: Vec<Date> = days
        .iter()
        .filter(|l| l.bleeding())
        .map(|l| l.date)
        .collect();
    let mut out = Vec::new();
    let mut last: Option<Date> = None;
    for d in bleeding {
        match last {
            Some(l) if days_between(l, d) <= 3 => {}
            _ => out.push(d),
        }
        last = Some(d);
    }
    out
}

/// Each period's length from its start: the run of days with flow (spotting included) with no day missing.
fn period_lengths(logged: &[Logged], starts: &[Date]) -> Vec<i64> {
    let flowing: std::collections::BTreeSet<Date> = logged
        .iter()
        .filter(|l| l.any_flow())
        .map(|l| l.date)
        .collect();
    starts
        .iter()
        .map(|s| {
            let mut n = 0;
            while flowing.contains(&add_days(*s, n)) && n < 60 {
                n += 1;
            }
            n
        })
        .collect()
}

fn mean(v: &[i64]) -> Option<i64> {
    if v.is_empty() {
        return None;
    }
    let n = v.len() as i64;
    Some((v.iter().sum::<i64>() + n / 2) / n)
}

/// The estimates, or none: no period logged yet, or estimates paused.
pub fn estimate(logged: &[Logged], usual: Usual, today: Date) -> Option<Estimate> {
    if usual.paused {
        return None;
    }
    let st = starts(logged);
    let last_start = *st.last()?;
    let cycles: Vec<i64> = st
        .windows(2)
        .filter_map(|w| match w {
            [a, b] => Some(days_between(*a, *b)),
            _ => None,
        })
        .filter(|n| (15..=60).contains(n))
        .collect();
    let used: Vec<i64> = cycles.iter().rev().take(6).copied().collect();
    let (cycle_len, from_cycles) = if used.len() >= 2 {
        (mean(&used).unwrap_or(usual.cycle), used.len())
    } else {
        (usual.cycle.clamp(15, 60), 0)
    };
    // complete periods only: the last one may still be going
    let lens = period_lengths(logged, &st);
    let done: Vec<i64> = lens
        .iter()
        .take(lens.len().saturating_sub(1))
        .rev()
        .filter(|n| (2..=10).contains(*n))
        .take(6)
        .copied()
        .collect();
    let period_len = if done.len() >= 2 {
        mean(&done).unwrap_or(usual.period)
    } else {
        usual.period.clamp(2, 10)
    };
    let spread = match (used.iter().min(), used.iter().max()) {
        (Some(a), Some(b)) if from_cycles > 0 => b - a,
        _ => 0,
    };
    let irregular = spread > 9;
    // the next start after today (a late period rolls on a cycle at a time)
    let mut next = add_days(last_start, cycle_len);
    let mut rolled = 0;
    while next < today && rolled < 24 {
        next = add_days(next, cycle_len);
        rolled += 1;
    }
    let range = if irregular {
        let lo = used.iter().min().copied().unwrap_or(cycle_len);
        let hi = used.iter().max().copied().unwrap_or(cycle_len);
        let shift = days_between(add_days(last_start, cycle_len), next);
        (
            add_days(last_start, lo + shift).max(today),
            add_days(last_start, hi + shift),
        )
    } else {
        (next, next)
    };
    // a Peak test this cycle moves ovulation to the day after it
    let peak = logged
        .iter()
        .filter(|l| l.test == "peak" && l.date >= last_start && l.date < next)
        .map(|l| l.date)
        .max();
    let ovulation = match peak {
        Some(p) => add_days(p, 1),
        None => add_days(next, -14),
    };
    Some(Estimate {
        last_start,
        cycle_day: days_between(last_start, today) + 1,
        cycle_len,
        period_len,
        next: range,
        irregular,
        ovulation,
        fertile: (add_days(ovulation, -5), add_days(ovulation, 1)),
        from_cycles,
    })
}

/// One cycle as logged (the cycle report): its first day, its length in days (none while it's still going) and its
/// period's length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cycle {
    /// The period's first day.
    pub start: Date,
    /// Days to the next period's first day; none for the cycle still going.
    pub length: Option<i64>,
    /// Days with flow from the start (spotting included).
    pub period: i64,
}

/// Every cycle logged, oldest first.
pub fn cycles(logged: &[Logged]) -> Vec<Cycle> {
    let st = starts(logged);
    let lens = period_lengths(logged, &st);
    st.iter()
        .enumerate()
        .map(|(i, s)| Cycle {
            start: *s,
            length: st.get(i + 1).map(|n| days_between(*s, *n)),
            period: lens.get(i).copied().unwrap_or(0),
        })
        .collect()
}

/// Whether `date` is an expected period day (dashed on the calendar).
pub fn expected(e: &Estimate, date: Date) -> bool {
    date >= e.next.0 && days_between(e.next.0, date) < e.period_len
}

/// Days until the next period (0 when it's due today).
pub fn days_to_next(e: &Estimate, today: Date) -> i64 {
    days_between(today, e.next.0).max(0)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use jiff::civil::date;

    fn period(start: Date, days: i64, logged: &mut Vec<Logged>) {
        for i in 0..days {
            logged.push(Logged::flow(add_days(start, i), "medium"));
        }
    }

    #[test]
    fn regular_cycles() {
        let mut l = Vec::new();
        for (m, d) in [(8, 1), (8, 29), (9, 26), (10, 24), (11, 21), (12, 19)] {
            period(date(2026, m, d), 5, &mut l);
        }
        let e = estimate(&l, Usual::default(), date(2026, 12, 25)).unwrap();
        assert_eq!(e.cycle_len, 28);
        assert_eq!(e.period_len, 5);
        assert_eq!(e.from_cycles, 5);
        assert!(!e.irregular);
        assert_eq!(e.next, (date(2027, 1, 16), date(2027, 1, 16)));
        assert_eq!(e.ovulation, date(2027, 1, 2));
        assert_eq!(e.fertile, (date(2026, 12, 28), date(2027, 1, 3)));
        assert_eq!(e.cycle_day, 7);
        assert!(expected(&e, date(2027, 1, 20)));
        assert!(!expected(&e, date(2027, 1, 21)));
    }

    #[test]
    fn irregular_cycles_give_a_range() {
        let mut l = Vec::new();
        for (m, d) in [(9, 1), (9, 24), (10, 30), (11, 25)] {
            period(date(2026, m, d), 4, &mut l);
        }
        // cycles 23, 36, 26: spread 13
        let e = estimate(&l, Usual::default(), date(2026, 12, 1)).unwrap();
        assert!(e.irregular);
        assert_eq!(e.cycle_len, 28);
        assert_eq!(e.next, (date(2026, 12, 18), date(2026, 12, 31)));
    }

    #[test]
    fn spotting_alone_never_starts_a_period() {
        let l = vec![
            Logged::flow(date(2026, 12, 1), "spotting"),
            Logged::flow(date(2026, 12, 2), "spotting"),
        ];
        assert_eq!(estimate(&l, Usual::default(), date(2026, 12, 5)), None);
        // spotting then light: the light day starts it
        let l = vec![
            Logged::flow(date(2026, 12, 1), "spotting"),
            Logged::flow(date(2026, 12, 2), "light"),
        ];
        assert_eq!(starts(&l), [date(2026, 12, 2)]);
    }

    #[test]
    fn a_gap_of_three_days_is_still_one_period() {
        let l = vec![
            Logged::flow(date(2026, 12, 1), "heavy"),
            Logged::flow(date(2026, 12, 4), "light"),
            Logged::flow(date(2026, 12, 9), "light"),
        ];
        assert_eq!(starts(&l), [date(2026, 12, 1), date(2026, 12, 9)]);
    }

    #[test]
    fn peak_test_moves_ovulation() {
        let mut l = Vec::new();
        period(date(2026, 12, 1), 5, &mut l);
        l.push(Logged::test(date(2026, 12, 12), "peak"));
        l.push(Logged::test(date(2026, 12, 10), "high"));
        let e = estimate(&l, Usual::default(), date(2026, 12, 13)).unwrap();
        assert_eq!(e.ovulation, date(2026, 12, 13));
        assert_eq!(e.fertile, (date(2026, 12, 8), date(2026, 12, 14)));
        // High alone doesn't
        l.retain(|x| x.test != "peak");
        let e = estimate(&l, Usual::default(), date(2026, 12, 13)).unwrap();
        assert_eq!(e.ovulation, date(2026, 12, 15));
    }

    #[test]
    fn paused_and_empty_and_late() {
        let mut l = Vec::new();
        period(date(2026, 11, 1), 5, &mut l);
        let paused = Usual {
            paused: true,
            ..Usual::default()
        };
        assert_eq!(estimate(&l, paused, date(2026, 11, 10)), None);
        assert_eq!(estimate(&[], Usual::default(), date(2026, 11, 10)), None);
        // late: the next estimate rolls on
        let e = estimate(&l, Usual::default(), date(2026, 12, 5)).unwrap();
        assert_eq!(e.next.0, date(2026, 12, 27));
        assert_eq!(days_to_next(&e, date(2026, 12, 5)), 22);
    }

    #[test]
    fn cycles_as_logged() {
        let mut l = Vec::new();
        period(date(2026, 10, 1), 5, &mut l);
        period(date(2026, 10, 29), 4, &mut l);
        period(date(2026, 11, 27), 6, &mut l);
        let c = cycles(&l);
        let lengths: Vec<Option<i64>> = c.iter().map(|x| x.length).collect();
        assert_eq!(lengths, [Some(28), Some(29), None]);
        let periods: Vec<i64> = c.iter().map(|x| x.period).collect();
        assert_eq!(periods, [5, 4, 6]);
        assert!(cycles(&[]).is_empty());
    }

    #[test]
    fn odd_cycles_are_left_out() {
        let mut l = Vec::new();
        for (m, d) in [(6, 1), (6, 10), (7, 8), (8, 5)] {
            period(date(2026, m, d), 3, &mut l);
        }
        // 9 (left out), 28, 28
        let e = estimate(
            &l,
            Usual {
                cycle: 35,
                ..Usual::default()
            },
            date(2026, 8, 10),
        )
        .unwrap();
        assert_eq!(e.cycle_len, 28);
        assert_eq!(e.from_cycles, 2);
    }
}
