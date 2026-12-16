//! Energy used in a workout (handover §8.7), when it isn't typed and Health Connect doesn't give it:
//! **MET × weight kg × hours × 4.184 kJ**, MET by type and how hard. Needs a weight; without one it stays blank.
//! Always marked "estimate". Never added to the food energy goal.
//!
//! The MET values are the 2024 Adult Compendium of Physical Activities' (Herrmann SD, Willis EA, Ainsworth BE and
//! others, Journal of Sport and Health Science 2024; pacompendium.com; credited in About), checked row by row on
//! 17 December 2026. Each value names its Compendium code below.
//!
//! ```
//! use health::energy::estimate_kj;
//! use health::model::Effort;
//! // a 32-minute moderate walk at 82.4 kg: 3.8 MET
//! assert_eq!(estimate_kj("walk", Effort::Moderate, 32 * 60, Some(82_400)), Some(699));
//! assert_eq!(estimate_kj("walk", Effort::Moderate, 32 * 60, None), None);
//! ```

use crate::model::Effort;

/// MET in tenths, by type and effort.
pub fn met_tenths(kind: &str, effort: Effort) -> i64 {
    let (easy, moderate, hard) = match kind {
        // 17152 walking 2.0–2.4 mph, slow · 17190 2.8–3.4 mph, moderate pace · 17200 3.5–3.9 mph, brisk
        "walk" => (28, 38, 48),
        // 12020 jogging, general · 12050 running 6–6.3 mph · 12080 running 7.5 mph
        "run" => (75, 93, 118),
        // 01010 bicycling <10 mph, leisure · 01030 12–13.9 mph, moderate effort · 01040 14–15.9 mph, vigorous
        "cycle" => (40, 80, 100),
        // 18240 laps, freestyle, slow · 18290 crawl, medium speed · 18230 laps, freestyle, fast, vigorous
        "swim" => (58, 80, 98),
        // 02054 resistance training, multiple exercises · 02052 squats, deadlift · 02050 vigorous effort
        "strength" => (35, 50, 60),
        // 02175 yoga, general · 02185 Vinyasa · 02160 Power
        "yoga" => (23, 27, 40),
        // 02103 Pilates, traditional, mat · 02105 Pilates, general · 02022 calisthenics, moderate (the Compendium
        // has no harder Pilates row)
        "pilates" => (18, 28, 38),
        // no one row: the Compendium's light (under 3), moderate (3 to 6) and vigorous (over 6) bands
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
