//! Sleep (handover §8.9). Main sleep is the longest session ending in the day's morning window (Day starts at + 4 h
//! to + 16 h), or failing that the longest session ending in the day. Naps are the other sessions of 20 minutes or
//! more that don't overlap main sleep; they count towards the day's total only when **Naps count towards sleep** is
//! on. A sleep belongs to the day it ends.
//!
//! ```
//! use health::sleep::{night, Slept};
//! let h = 3_600_000;
//! let main = Slept { start: -2 * h, end: 6 * h, source: "you".into() };
//! let nap = Slept { start: 14 * h, end: 14 * h + 35 * 60_000, source: "you".into() };
//! let n = night(&[main, nap], (0, 24 * h), true);
//! assert_eq!(n.total_min, 8 * 60 + 35);
//! assert_eq!(n.naps.len(), 1);
//! ```

use crate::{HOUR, MINUTE};

/// A sleep session from any source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slept {
    /// Went to sleep (ms).
    pub start: i64,
    /// Woke (ms).
    pub end: i64,
    /// The source (`you`, or an app).
    pub source: String,
}

impl Slept {
    fn len(&self) -> i64 {
        (self.end - self.start).max(0)
    }

    fn overlaps(&self, other: &Slept) -> bool {
        self.start < other.end && other.start < self.end
    }
}

/// A day's sleep.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Night {
    /// Main sleep.
    pub main: Option<Slept>,
    /// Naps (20 minutes or more, not overlapping main sleep).
    pub naps: Vec<Slept>,
    /// The day's total in minutes (naps only when they count).
    pub total_min: i64,
}

/// The shortest nap that counts.
pub const NAP_MIN: i64 = 20 * MINUTE;

/// The day's sleep from sessions (already picked by source priority), for the day `[start, end)`.
pub fn night(sessions: &[Slept], day: (i64, i64), naps_count: bool) -> Night {
    let ending: Vec<&Slept> = sessions
        .iter()
        .filter(|s| s.end >= day.0 && s.end < day.1 && s.len() > 0)
        .collect();
    let window = (day.0 + 4 * HOUR, day.0 + 16 * HOUR);
    let longest = |v: &mut dyn Iterator<Item = &&Slept>| -> Option<Slept> {
        v.max_by_key(|s| (s.len(), s.end)).map(|s| (*s).clone())
    };
    let main = longest(
        &mut ending
            .iter()
            .filter(|s| s.end >= window.0 && s.end < window.1),
    )
    .or_else(|| longest(&mut ending.iter()));
    let naps: Vec<Slept> = ending
        .iter()
        .filter(|s| s.len() >= NAP_MIN)
        .filter(|s| match &main {
            Some(m) => !(s.start == m.start && s.end == m.end) && !s.overlaps(m),
            None => true,
        })
        .map(|s| (*s).clone())
        .collect();
    let mut total = main.as_ref().map(|m| m.len()).unwrap_or(0);
    if naps_count {
        total += naps.iter().map(Slept::len).sum::<i64>();
    }
    Night {
        main,
        naps,
        total_min: total / MINUTE,
    }
}

/// Time in each stage (deep, light, REM, awake), in minutes, from (start, end, stage) segments.
pub fn stages(segments: &[(i64, i64, String)]) -> [(String, i64); 4] {
    let mut out = [
        ("deep".to_string(), 0),
        ("light".to_string(), 0),
        ("rem".to_string(), 0),
        ("awake".to_string(), 0),
    ];
    for (s, e, what) in segments {
        if let Some(slot) = out.iter_mut().find(|(k, _)| k == what) {
            slot.1 += (e - s).max(0) / MINUTE;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(a: i64, b: i64) -> Slept {
        Slept {
            start: a,
            end: b,
            source: "you".into(),
        }
    }

    #[test]
    fn main_sleep_in_the_morning_window() {
        // a long afternoon sleep (ends 3 pm... inside the window) against a night ending 6 am
        let n = night(
            &[s(-2 * HOUR, 6 * HOUR), s(17 * HOUR, 20 * HOUR)],
            (0, 24 * HOUR),
            true,
        );
        assert_eq!(n.main, Some(s(-2 * HOUR, 6 * HOUR)));
        assert_eq!(n.total_min, 11 * 60);
        let n = night(
            &[s(-2 * HOUR, 6 * HOUR), s(17 * HOUR, 20 * HOUR)],
            (0, 24 * HOUR),
            false,
        );
        assert_eq!(n.total_min, 8 * 60);
    }

    #[test]
    fn short_naps_and_overlaps_dont_count() {
        let n = night(
            &[
                s(-2 * HOUR, 6 * HOUR),
                s(5 * HOUR, 7 * HOUR),
                s(14 * HOUR, 14 * HOUR + 10 * MINUTE),
            ],
            (0, 24 * HOUR),
            true,
        );
        assert!(n.naps.is_empty());
        assert_eq!(n.total_min, 8 * 60);
    }

    #[test]
    fn nothing_in_the_window() {
        let n = night(&[s(20 * HOUR, 23 * HOUR)], (0, 24 * HOUR), true);
        assert_eq!(n.main, Some(s(20 * HOUR, 23 * HOUR)));
        assert_eq!(night(&[], (0, 24 * HOUR), true), Night::default());
    }

    #[test]
    fn stage_minutes() {
        let st = stages(&[
            (0, 30 * MINUTE, "deep".into()),
            (30 * MINUTE, 90 * MINUTE, "rem".into()),
            (0, 5, "odd".into()),
        ]);
        assert_eq!(st[0].1, 30);
        assert_eq!(st[2].1, 60);
    }
}
