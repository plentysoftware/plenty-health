//! Water and caffeine (handover §8.8): every drink counts fully towards water, caffeine adds per drink, a quick add
//! uses the drink's own amount. The default drinks are §7.6's.
//!
//! ```
//! use health::water::{defaults, totals};
//! let d = defaults();
//! assert_eq!(d[0].default_ml, 250);
//! let (ml, caffeine) = totals(&[(250, 0), (200, 80)]);
//! assert_eq!((ml, caffeine), (450, 80));
//! ```

use crate::model::Drink;

/// The most drink buttons.
pub const MOST_DRINKS: usize = 8;

fn drink(name: &str, ml: i64, caffeine: i64, icon: &str, order: i64) -> Drink {
    Drink {
        name: name.into(),
        default_ml: ml,
        caffeine_mg: caffeine,
        icon: icon.into(),
        order,
        extra: Default::default(),
    }
}

/// Glass 250 mL, Bottle 600 mL, Coffee 200 mL (80 mg), Tea 350 mL (45 mg).
pub fn defaults() -> Vec<Drink> {
    vec![
        drink("Glass", 250, 0, "glass", 0),
        drink("Bottle", 600, 0, "bottle", 1),
        drink("Coffee", 200, 80, "cup", 2),
        drink("Tea", 350, 45, "cup", 3),
    ]
}

/// The day's water and caffeine from (mL, caffeine mg) per drink.
pub fn totals(drinks: &[(i64, i64)]) -> (i64, i64) {
    drinks.iter().fold((0, 0), |(w, c), (ml, mg)| {
        (w + (*ml).max(0), c + (*mg).max(0))
    })
}

/// Caffeine in `ml` of a drink whose usual amount `default_ml` has `caffeine_mg` (the Other amount).
pub fn caffeine_for(ml: i64, default_ml: i64, caffeine_mg: i64) -> i64 {
    if default_ml <= 0 {
        return 0;
    }
    (ml.max(0) * caffeine_mg.max(0) + default_ml / 2) / default_ml
}

/// Whether a water reminder is due now: reminders on, inside From and Until (minutes since midnight), not asleep
/// (when that's asked), and the goal not reached (when that's asked).
pub fn remind_now(
    minute: i32,
    from: i32,
    until: i32,
    asleep: bool,
    skip_asleep: bool,
    reached: bool,
    stop_at_goal: bool,
) -> bool {
    let inside = if from <= until {
        minute >= from && minute < until
    } else {
        minute >= from || minute < until
    };
    inside && !(skip_asleep && asleep) && !(stop_at_goal && reached)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caffeine_and_reminders() {
        assert_eq!(caffeine_for(400, 200, 80), 160);
        assert_eq!(caffeine_for(100, 0, 80), 0);
        assert!(remind_now(600, 480, 1200, false, true, false, true));
        assert!(!remind_now(1300, 480, 1200, false, true, false, true));
        assert!(!remind_now(600, 480, 1200, true, true, false, true));
        assert!(!remind_now(600, 480, 1200, false, true, true, true));
        assert!(remind_now(60, 1320, 120, false, true, false, true));
        assert_eq!(defaults().len(), 4);
    }
}
