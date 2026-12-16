//! Steps, distance and floors (handover §8.4). Per hour, steps come from the **highest-priority source** with data
//! for that hour (Settings › When two apps record the same thing); two sources are never added together. With
//! Declan's answer H1 a phone also sees what another phone read, so the same source read on two phones counts once.
//! Distance from steps (only when no source gives distance) is steps × step length, step length = height × 0.415
//! unless typed, and is marked "estimate".
//!
//! ```
//! use health::steps::{Hourly, by_priority};
//! let watch = Hourly { source: "garmin".into(), hours: vec![Some(100), None, Some(50)] };
//! let phone = Hourly { source: "phone".into(), hours: vec![Some(90), Some(30), Some(70)] };
//! let (hours, total) = by_priority(&[watch, phone], &["garmin".to_string(), "phone".to_string()]);
//! assert_eq!(hours, vec![100, 30, 50]);
//! assert_eq!(total, 180);
//! ```

/// One source's hourly counts for a day (none where it had nothing that hour).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hourly {
    /// The source app (or `phone`, `you`).
    pub source: String,
    /// From the day's start.
    pub hours: Vec<Option<i64>>,
}

/// The rank of `source` in `priority` (sources not listed come after, in the order found).
fn rank(source: &str, priority: &[String]) -> usize {
    priority
        .iter()
        .position(|p| p == source)
        .unwrap_or(priority.len())
}

/// Per hour, the highest-priority source's count; and the day's total. The same source appearing twice (read on
/// two phones) is the same data: the first is used.
pub fn by_priority(sources: &[Hourly], priority: &[String]) -> (Vec<i64>, i64) {
    let mut order: Vec<&Hourly> = sources.iter().collect();
    order.sort_by_key(|h| rank(&h.source, priority));
    let len = sources.iter().map(|h| h.hours.len()).max().unwrap_or(0);
    let mut out = vec![0; len];
    for (i, slot) in out.iter_mut().enumerate() {
        if let Some(v) = order.iter().find_map(|h| h.hours.get(i).copied().flatten()) {
            *slot = v.max(0);
        }
    }
    let total = out.iter().sum();
    (out, total)
}

/// The step length in mm: the typed one, else height × 0.415 (none without either).
pub fn step_length_mm(height_mm: Option<i64>, typed_mm: Option<i64>) -> Option<i64> {
    match typed_mm {
        Some(t) if t > 0 => Some(t),
        _ => height_mm.filter(|h| *h > 0).map(|h| (h * 415 + 500) / 1000),
    }
}

/// Distance in mm from steps (an estimate).
pub fn distance_mm(steps: i64, step_length_mm: i64) -> i64 {
    steps.max(0).saturating_mul(step_length_mm.max(0))
}

/// This phone's step counter (Android 8 to 13 without a watch): the sensor gives a running count since the phone
/// started; keep the hour's difference, and after a restart (the count went down) start again from the new count.
pub fn counter_delta(last: Option<i64>, now: i64) -> i64 {
    match last {
        Some(l) if now >= l => now - l,
        Some(_) => now.max(0),
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(s: &str, v: &[Option<i64>]) -> Hourly {
        Hourly {
            source: s.into(),
            hours: v.to_vec(),
        }
    }

    #[test]
    fn never_added_together() {
        let p = vec!["b".to_string(), "a".to_string()];
        let (hours, total) = by_priority(
            &[h("a", &[Some(10), Some(10)]), h("b", &[None, Some(3)])],
            &p,
        );
        assert_eq!(hours, [10, 3]);
        assert_eq!(total, 13);
    }

    #[test]
    fn same_source_from_two_phones_counts_once() {
        let p = vec!["garmin".to_string()];
        let (_, total) = by_priority(&[h("garmin", &[Some(100)]), h("garmin", &[Some(100)])], &p);
        assert_eq!(total, 100);
    }

    #[test]
    fn unlisted_sources_come_last() {
        let (hours, _) = by_priority(
            &[h("new", &[Some(1)]), h("listed", &[Some(2)])],
            &["listed".to_string()],
        );
        assert_eq!(hours, [2]);
        assert_eq!(by_priority(&[], &[]).1, 0);
    }

    #[test]
    fn step_lengths_and_distance() {
        assert_eq!(step_length_mm(Some(1720), None), Some(714));
        assert_eq!(step_length_mm(Some(1720), Some(750)), Some(750));
        assert_eq!(step_length_mm(Some(1720), Some(0)), Some(714));
        assert_eq!(step_length_mm(None, None), None);
        assert_eq!(distance_mm(6240, 714), 4_455_360);
    }

    #[test]
    fn counter_after_a_restart() {
        assert_eq!(counter_delta(Some(1000), 1500), 500);
        assert_eq!(counter_delta(Some(1000), 200), 200);
        assert_eq!(counter_delta(None, 500), 0);
    }
}
