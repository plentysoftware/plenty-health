//! One read of every record, sorted by kind, for a screen or a widget (each screen reads once, then works out what it
//! shows from this).

use health::model::{
    CycleDay, Drink, Entry, Fast, Favourite, Food, Meal, Reading, Record, Sleep, Water, Weight,
    Workout, You,
};

use crate::keep::Kept;

/// Every record not in the bin, by kind, each with its id.
#[derive(Debug, Clone, Default)]
pub struct Snap {
    /// About you (this person's).
    pub you: You,
    /// Foods made here.
    pub foods: Vec<(String, Food)>,
    /// Saved meals.
    pub meals: Vec<(String, Meal)>,
    /// Food eaten.
    pub entries: Vec<(String, Entry)>,
    /// The drink buttons, in order (the defaults until any are kept).
    pub drinks: Vec<(String, Drink)>,
    /// Drinks had.
    pub waters: Vec<(String, Water)>,
    /// Workouts logged.
    pub workouts: Vec<(String, Workout)>,
    /// Weights.
    pub weights: Vec<(String, Weight)>,
    /// Sleep logged.
    pub sleeps: Vec<(String, Sleep)>,
    /// Fasts.
    pub fasts: Vec<(String, Fast)>,
    /// Favourites from the lists.
    pub favourites: Vec<(String, Favourite)>,
    /// What phones read from Health Connect.
    pub readings: Vec<(String, Reading)>,
    /// Cycle days, oldest first.
    pub cycle: Vec<(String, CycleDay)>,
}

impl Snap {
    /// Reads everything kept for `me`.
    pub fn read(k: &Kept, me: &str) -> Snap {
        let mut s = Snap::default();
        let you_id = health::model::ids::you(me);
        for (id, r) in k.records() {
            match r {
                Record::You(y) => {
                    if id == you_id || s.you.name.is_empty() {
                        s.you = y;
                    }
                }
                Record::Food(f) => s.foods.push((id, f)),
                Record::Meal(m) => s.meals.push((id, m)),
                Record::Entry(e) => s.entries.push((id, e)),
                Record::Drink(d) => s.drinks.push((id, d)),
                Record::Water(w) => s.waters.push((id, w)),
                Record::Workout(w) => s.workouts.push((id, w)),
                Record::Weight(w) => s.weights.push((id, w)),
                Record::Sleep(x) => s.sleeps.push((id, x)),
                Record::Fast(f) => s.fasts.push((id, f)),
                Record::Favourite(f) => s.favourites.push((id, f)),
                Record::Reading(r) => s.readings.push((id, r)),
                Record::CycleDay(c) => s.cycle.push((id, c)),
                Record::Goals(_) | Record::CycleSettings(_) | Record::Other(_) => {}
            }
        }
        if s.drinks.is_empty() {
            s.drinks = health::water::defaults()
                .into_iter()
                .enumerate()
                .map(|(i, d)| (format!("default.{i}"), d))
                .collect();
        }
        s.drinks.sort_by_key(|(_, d)| d.order);
        s.entries.sort_by_key(|(_, e)| e.time);
        s.waters.sort_by_key(|(_, w)| w.time);
        s.workouts.sort_by_key(|(_, w)| w.start);
        s.weights.sort_by_key(|(_, w)| w.time);
        s.sleeps.sort_by_key(|(_, x)| x.start);
        s.fasts.sort_by_key(|(_, f)| f.start);
        s.cycle.sort_by(|a, b| a.1.date.cmp(&b.1.date));
        s
    }

    /// The running fast, if any.
    pub fn running_fast(&self) -> Option<&(String, Fast)> {
        self.fasts.iter().rev().find(|(_, f)| f.end.is_none())
    }

    /// The newest weight in grams.
    pub fn last_weight_g(&self) -> Option<i64> {
        let mine = self
            .weights
            .iter()
            .rev()
            .find_map(|(_, w)| w.weight_g.map(|g| (w.time, g)));
        let read = self
            .readings
            .iter()
            .filter(|(_, r)| r.what == "weight")
            .flat_map(|(_, r)| {
                r.sessions
                    .iter()
                    .filter_map(|s| s.value.map(|v| (s.start, v)))
            })
            .max_by_key(|(t, _)| *t);
        match (mine, read) {
            (Some(a), Some(b)) => Some(if b.0 > a.0 { b.1 } else { a.1 }),
            (Some(a), None) => Some(a.1),
            (None, Some(b)) => Some(b.1),
            (None, None) => None,
        }
    }
}
