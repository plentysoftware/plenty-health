//! Energy used in a workout (handover §8.7), when it isn't typed and Health Connect doesn't give it:
//! **MET × weight kg × hours × 4.184 kJ**, MET by type and how hard. Needs a weight; without one it stays blank.
//! Always marked "estimate". Never added to the food energy goal.
//!
//! The MET values follow the Adult Compendium of Physical Activities (credited in About). They are held for a check
//! against the 2024 Compendium's published table before 1.0.0 (docs/STATUS.md).
//!
//! ```
//! use health::energy::estimate_kj;
//! use health::model::Effort;
//! // a 32-minute moderate walk at 82.4 kg: 3.5 MET
//! assert_eq!(estimate_kj("walk", Effort::Moderate, 32 * 60, Some(82_400)), Some(644));
//! assert_eq!(estimate_kj("walk", Effort::Moderate, 32 * 60, None), None);
//! ```

use crate::model::Effort;

/// MET in tenths, by type and effort.
pub fn met_tenths(kind: &str, effort: Effort) -> i64 {
    let (easy, moderate, hard) = match kind {
        "walk" => (28, 35, 50),
        "run" => (70, 98, 118),
        "cycle" => (40, 68, 100),
        "swim" => (48, 58, 98),
        "strength" => (30, 35, 60),
        "yoga" => (25, 30, 40),
        "pilates" => (28, 30, 38),
        _ => (30, 45, 65),
    };
    match effort {
        Effort::Easy => easy,
        Effort::Moderate => moderate,
        Effort::Hard => hard,
    }
}

/// The estimate in kJ (none without a weight or a length).
pub fn estimate_kj(
    kind: &str,
    effort: Effort,
    duration_s: i64,
    weight_g: Option<i64>,
) -> Option<i64> {
    let w = weight_g.filter(|w| *w > 0)?;
    if duration_s <= 0 {
        return None;
    }
    // MET/10 × kg × h × 4.184 = met10 × g × s × 4184 / (10 × 1000 × 3600 × 1000)
    let n = i128::from(met_tenths(kind, effort)) * i128::from(w) * i128::from(duration_s) * 4184;
    let d: i128 = 10 * 1000 * 3600 * 1000;
    i64::try_from((n + d / 2) / d).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimates() {
        assert_eq!(
            estimate_kj("run", Effort::Hard, 3600, Some(70_000)),
            Some(3456)
        );
        assert_eq!(estimate_kj("yoga", Effort::Easy, 0, Some(70_000)), None);
        assert_eq!(estimate_kj("other", Effort::Moderate, 3600, Some(0)), None);
        assert!(met_tenths("unknown", Effort::Hard) > met_tenths("unknown", Effort::Easy));
    }
}
