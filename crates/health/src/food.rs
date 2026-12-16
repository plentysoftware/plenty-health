//! Food (handover §8.3): a food holds nutrients per 100 g (or 100 mL) plus named servings; a logged entry keeps a
//! **copy** of the nutrients for the amount eaten, so changing or deleting the food later never changes history.
//! Search order: Recent and Favourites, the person's own foods, the Australian food list, then Open Food Facts (only
//! while its switch is on), de-duplicated by barcode.
//!
//! ```
//! use health::model::{Food, Nutrients};
//! use health::food::for_grams;
//! let per100 = Nutrients { energy_kj: Some(1500), protein_mg: Some(12_000), ..Default::default() };
//! let eaten = for_grams(&per100, 30);
//! assert_eq!(eaten.energy_kj, Some(450));
//! assert_eq!(eaten.protein_mg, Some(3_600));
//! assert_eq!(eaten.fat_mg, None); // missing stays missing ("–"), never 0
//! ```

use crate::model::{Entry, Food, Nutrients};

/// Scales one value per 100 to `grams`, rounding half away from zero.
fn scale(v: Option<i64>, grams: i64) -> Option<i64> {
    v.map(|x| {
        let n = x.saturating_mul(grams);
        if n >= 0 {
            (n + 50) / 100
        } else {
            (n - 50) / 100
        }
    })
}

/// The nutrients in `grams` of a food given per 100 g.
pub fn for_grams(per100: &Nutrients, grams: i64) -> Nutrients {
    let g = grams.max(0);
    Nutrients {
        energy_kj: scale(per100.energy_kj, g),
        protein_mg: scale(per100.protein_mg, g),
        fat_mg: scale(per100.fat_mg, g),
        satfat_mg: scale(per100.satfat_mg, g),
        carb_mg: scale(per100.carb_mg, g),
        sugars_mg: scale(per100.sugars_mg, g),
        fibre_mg: scale(per100.fibre_mg, g),
        sodium_mg: scale(per100.sodium_mg, g),
        calcium_mg: scale(per100.calcium_mg, g),
        iron_mg: scale(per100.iron_mg, g),
        potassium_mg: scale(per100.potassium_mg, g),
        magnesium_mg: scale(per100.magnesium_mg, g),
        vitd_ug: scale(per100.vitd_ug, g),
        b12_ug: scale(per100.b12_ug, g),
        caffeine_mg: scale(per100.caffeine_mg, g),
    }
}

fn add(a: Option<i64>, b: Option<i64>) -> Option<i64> {
    match (a, b) {
        (None, None) => None,
        (x, y) => Some(x.unwrap_or(0).saturating_add(y.unwrap_or(0))),
    }
}

/// Adds two sets of nutrients (a value missing from both stays missing).
pub fn sum(a: &Nutrients, b: &Nutrients) -> Nutrients {
    Nutrients {
        energy_kj: add(a.energy_kj, b.energy_kj),
        protein_mg: add(a.protein_mg, b.protein_mg),
        fat_mg: add(a.fat_mg, b.fat_mg),
        satfat_mg: add(a.satfat_mg, b.satfat_mg),
        carb_mg: add(a.carb_mg, b.carb_mg),
        sugars_mg: add(a.sugars_mg, b.sugars_mg),
        fibre_mg: add(a.fibre_mg, b.fibre_mg),
        sodium_mg: add(a.sodium_mg, b.sodium_mg),
        calcium_mg: add(a.calcium_mg, b.calcium_mg),
        iron_mg: add(a.iron_mg, b.iron_mg),
        potassium_mg: add(a.potassium_mg, b.potassium_mg),
        magnesium_mg: add(a.magnesium_mg, b.magnesium_mg),
        vitd_ug: add(a.vitd_ug, b.vitd_ug),
        b12_ug: add(a.b12_ug, b.b12_ug),
        caffeine_mg: add(a.caffeine_mg, b.caffeine_mg),
    }
}

/// The day's total from its entries.
pub fn total<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> Nutrients {
    entries
        .into_iter()
        .fold(Nutrients::default(), |t, e| sum(&t, &e.nutrients))
}

/// How an amount is given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Amount {
    /// Grams (or mL).
    Grams(i64),
    /// Thousandths of a named serving ("2 biscuits" is `Serving("biscuit", 2000)`).
    Serving(String, i64),
}

/// Grams (or mL) in an amount of `food`; a serving the food doesn't have counts as 100 g a serving.
pub fn grams_of(food: &Food, amount: &Amount) -> i64 {
    match amount {
        Amount::Grams(g) => (*g).max(0),
        Amount::Serving(name, thousandths) => {
            let each = food
                .servings
                .iter()
                .find(|s| &s.name == name)
                .map(|s| s.amount)
                .unwrap_or(100);
            (each.saturating_mul(*thousandths) + 500) / 1000
        }
    }
}

/// A new entry for `amount` of `food` (`key` is its record id, `afcd:<code>` or `off:<barcode>`), with its own copy
/// of the nutrients.
pub fn entry(food: &Food, key: &str, amount: &Amount, time: i64, meal: u8) -> Entry {
    let grams = grams_of(food, amount);
    let (unit, n) = match amount {
        Amount::Grams(g) => (food.per.clone(), *g),
        Amount::Serving(name, t) => (name.clone(), *t),
    };
    Entry {
        time,
        meal,
        name: crate::cut(&food.name, crate::limits::TEXT),
        brand: crate::cut(&food.brand, crate::limits::TEXT),
        source: food.source.clone(),
        food: key.into(),
        amount: n,
        unit,
        grams,
        nutrients: for_grams(&food.per100, grams),
        extra: Default::default(),
    }
}

/// Quick add energy: a name (optional), kJ and optional protein, carbs and fat (mg).
pub fn quick(
    name: &str,
    kj: i64,
    protein_mg: Option<i64>,
    carb_mg: Option<i64>,
    fat_mg: Option<i64>,
    time: i64,
    meal: u8,
) -> Entry {
    Entry {
        time,
        meal,
        name: crate::cut(name, crate::limits::TEXT),
        source: "quick".into(),
        unit: "g".into(),
        nutrients: Nutrients {
            energy_kj: Some(kj.max(0)),
            protein_mg,
            carb_mg,
            fat_mg,
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Where a search result comes from, in the order they're shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    /// Recent and favourites.
    Recent,
    /// The person's own foods.
    Mine,
    /// The Australian food list (FSANZ).
    Australian,
    /// Open Food Facts (only while its switch is on and the phone's online).
    Online,
}

/// One search result.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// Its group.
    pub group: Group,
    /// Its key (`<record id>`, `afcd:<code>`, `off:<barcode>`).
    pub key: String,
    /// The food.
    pub food: Food,
}

/// Puts results in the handover's order and drops a later result with a barcode already shown.
pub fn merge(mut found: Vec<Found>) -> Vec<Found> {
    found.sort_by_key(|f| f.group);
    let mut seen = std::collections::HashSet::new();
    let mut keys = std::collections::HashSet::new();
    found.retain(|f| {
        if !keys.insert(f.key.clone()) {
            return false;
        }
        f.food.barcode.is_empty() || seen.insert(f.food.barcode.clone())
    });
    found
}

/// Whether a food's name or brand has every word typed (any case).
pub fn matches(food: &Food, typed: &str) -> bool {
    let hay = format!("{} {}", food.name, food.brand).to_lowercase();
    typed
        .to_lowercase()
        .split_whitespace()
        .all(|w| hay.contains(w))
}

/// The meal that fits the time of day (minutes since midnight) for `meals` slots: with the usual four, before
/// 10:30 am breakfast, before 3 pm lunch, before 9 pm dinner, else snacks. Other numbers of meals split the day evenly
/// from 5 am.
pub fn meal_for(minute: i32, meals: usize) -> u8 {
    if meals == 4 {
        return match minute {
            m if (300..630).contains(&m) => 0,
            m if (630..900).contains(&m) => 1,
            m if (900..1260).contains(&m) => 2,
            _ => 3,
        };
    }
    let n = meals.clamp(1, 6) as i32;
    let since = (minute - 300).rem_euclid(1440);
    ((since * n / 1440).clamp(0, n - 1)) as u8
}

/// The energy split across meals (§7.5 Split energy across meals), percent per meal.
pub fn split(kind: &str, meals: usize) -> Vec<i64> {
    let n = meals.clamp(1, 6);
    match (kind, n) {
        ("standard", 4) => vec![25, 35, 30, 10],
        ("two", 2) => vec![50, 50],
        ("five", 5) => vec![20, 20, 20, 20, 20],
        _ => {
            let each = 100 / n as i64;
            let mut v = vec![each; n];
            if let Some(first) = v.first_mut() {
                *first += 100 - each * n as i64;
            }
            v
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::model::Serving;

    fn weetbix() -> Food {
        Food {
            name: "Weet-Bix".into(),
            barcode: "9300652010015".into(),
            per100: Nutrients {
                energy_kj: Some(1500),
                protein_mg: Some(12_000),
                sodium_mg: Some(270),
                ..Default::default()
            },
            per: "g".into(),
            servings: vec![Serving {
                name: "biscuit".into(),
                amount: 15,
            }],
            source: "off".into(),
            ..Default::default()
        }
    }

    #[test]
    fn servings_and_copies() {
        let mut f = weetbix();
        let e = entry(
            &f,
            "off:9300652010015",
            &Amount::Serving("biscuit".into(), 2000),
            0,
            0,
        );
        assert_eq!(e.grams, 30);
        assert_eq!(e.nutrients.energy_kj, Some(450));
        assert_eq!(e.nutrients.sodium_mg, Some(81));
        // editing the food later never changes the entry
        f.per100.energy_kj = Some(9999);
        assert_eq!(e.nutrients.energy_kj, Some(450));
        assert_eq!(grams_of(&f, &Amount::Serving("cup".into(), 1000)), 100);
        assert_eq!(grams_of(&f, &Amount::Grams(-5)), 0);
    }

    #[test]
    fn totals_keep_missing_as_missing() {
        let a = entry(&weetbix(), "k", &Amount::Grams(100), 0, 0);
        let b = quick("Coffee", 200, None, None, None, 0, 0);
        let t = total([&a, &b]);
        assert_eq!(t.energy_kj, Some(1700));
        assert_eq!(t.protein_mg, Some(12_000));
        assert_eq!(t.fat_mg, None);
    }

    #[test]
    fn search_order_and_dupes() {
        let mut off = weetbix();
        off.source = "off".into();
        let mut mine = weetbix();
        mine.source = "own".into();
        let other = Food {
            name: "Apple".into(),
            ..Default::default()
        };
        let got = merge(vec![
            Found {
                group: Group::Online,
                key: "off:9300652010015".into(),
                food: off,
            },
            Found {
                group: Group::Australian,
                key: "afcd:F1".into(),
                food: other,
            },
            Found {
                group: Group::Mine,
                key: "d1.food.1".into(),
                food: mine,
            },
        ]);
        let keys: Vec<_> = got.iter().map(|f| f.key.as_str()).collect();
        assert_eq!(keys, ["d1.food.1", "afcd:F1"]);
        assert!(matches(&weetbix(), "weet BIX"));
        assert!(!matches(&weetbix(), "weet milk"));
    }

    #[test]
    fn meals_and_splits() {
        assert_eq!(meal_for(7 * 60, 4), 0);
        assert_eq!(meal_for(12 * 60, 4), 1);
        assert_eq!(meal_for(19 * 60, 4), 2);
        assert_eq!(meal_for(23 * 60, 4), 3);
        assert_eq!(meal_for(2 * 60, 4), 3);
        assert_eq!(meal_for(6 * 60, 3), 0);
        assert!(meal_for(23 * 60, 3) <= 2);
        assert_eq!(split("standard", 4), [25, 35, 30, 10]);
        assert_eq!(split("even", 3), [34, 33, 33]);
        assert_eq!(split("even", 3).iter().sum::<i64>(), 100);
    }
}
