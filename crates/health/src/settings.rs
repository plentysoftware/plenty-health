//! Every Health setting (handover §7): its key, its default, whether it stays on this phone (never synced, never in
//! Settings copy, Transfer or folder sync) and whether it's protected (an import can only turn it on).
//!
//! Changed by Declan's answer H1 (16 December 2026, "sync everything by default"): `cycle.phone_only` starts
//! **off**, and the Health Connect choices (`hc.*`) are no longer the reason data stays behind: what's read is synced
//! as records. The choices themselves stay per phone (each phone asks its own Health Connect).
//!
//! ```
//! use health::settings::{default, phone_only, protected};
//! assert_eq!(default("goal.steps"), Some(serde_json::json!(8000)));
//! assert_eq!(default("cycle.phone_only"), Some(serde_json::json!(false)));
//! assert!(phone_only("hc.read.steps"));
//! assert!(protected("cycle.lock"));
//! ```

use serde_json::{json, Value};

/// A row: (key, default, phone-only).
type Row = (&'static str, fn() -> Value, bool);

/// Every key: (key, default, phone-only).
const TABLE: &[Row] = &[
    // You
    ("you.step_length_mm", || json!(0), false),
    // Goals
    ("day.start_min", || json!(0), false),
    ("goal.steps", || json!(8000), false),
    ("goal.move_min", || json!(30), false),
    ("goal.move_per", || json!("day"), false),
    ("goal.water_ml", || json!(2500), false),
    ("goal.sleep_min", || json!(480), false),
    ("goal.energy_kj", || json!(8700), false),
    ("goal.protein_g", || json!(110), false),
    ("goal.carb_g", || json!(230), false),
    ("goal.fat_g", || json!(70), false),
    ("goal.fibre_g", || json!(30), false),
    ("goal.weekend_on", || json!(false), false),
    ("goal.weight_g", || Value::Null, false),
    // Today
    ("today.rings", || json!(["steps", "move", "water"]), false),
    (
        "today.cards",
        || {
            json!([
                {"card": "water", "large": true, "on": true},
                {"card": "food", "large": true, "on": true},
                {"card": "sleep", "large": false, "on": true},
                {"card": "weight", "large": false, "on": true},
                {"card": "resting_heart", "large": false, "on": true},
                {"card": "workouts", "large": false, "on": false},
                {"card": "caffeine", "large": false, "on": false},
                {"card": "oxygen", "large": false, "on": false},
                {"card": "pressure", "large": false, "on": false},
                {"card": "cycle", "large": false, "on": true},
                {"card": "fasting", "large": false, "on": true}
            ])
        },
        false,
    ),
    // Food
    (
        "food.meals",
        || json!(["Breakfast", "Lunch", "Dinner", "Snacks"]),
        false,
    ),
    ("food.split", || json!("even"), false),
    ("food.grams_first", || json!(false), false),
    ("food.n.label", || json!(true), false),
    ("food.n.satfat", || json!(true), false),
    ("food.n.calcium", || json!(false), false),
    ("food.n.iron", || json!(false), false),
    ("food.n.potassium", || json!(false), false),
    ("food.n.magnesium", || json!(false), false),
    ("food.n.vitd", || json!(false), false),
    ("food.n.b12", || json!(false), false),
    ("food.n.caffeine", || json!(true), false),
    ("fast.on", || json!(false), false),
    ("fast.plan", || json!("16:8"), false),
    ("fast.asked", || json!(false), false),
    ("fast.tell_done", || json!(true), false),
    // Going online (answer 27): Open Food Facts on to start
    ("online.off", || json!(true), false),
    // Water
    ("water.remind_on", || json!(false), false),
    ("water.remind_every", || json!(120), false),
    ("water.remind_from", || json!(480), false),
    ("water.remind_until", || json!(1200), false),
    ("water.remind_skip_sleep", || json!(true), false),
    ("water.remind_stop_goal", || json!(true), false),
    // Move and workouts
    ("move.phone_steps", || json!(true), true),
    (
        "move.types",
        || json!(["walk", "run", "cycle", "swim", "strength", "yoga", "pilates", "other"]),
        false,
    ),
    // Sleep
    ("sleep.naps", || json!(true), false),
    ("sleep.stages", || json!(true), false),
    ("sleep.bed_remind", || json!(false), false),
    ("sleep.bed_time", || json!(1335), false),
    ("sleep.bed_days", || json!("every"), false),
    // Cycle
    ("cycle.on", || json!(false), false),
    ("cycle.purpose", || json!("due"), false),
    ("cycle.fertile", || json!(true), false),
    ("cycle.period_len", || json!(5), false),
    ("cycle.cycle_len", || json!(28), false),
    ("cycle.pause", || json!("off"), false),
    (
        "cycle.log_kinds",
        || {
            json!([
                "period",
                "feel",
                "mood",
                "discharge",
                "test",
                "temp",
                "notes"
            ])
        },
        false,
    ),
    ("cycle.log_sex", || json!(false), false),
    ("cycle.remind_due", || json!(2), false),
    ("cycle.remind_pill", || Value::Null, false),
    ("cycle.remind_log", || Value::Null, false),
    ("cycle.phone_only", || json!(false), true),
    ("cycle.lock", || json!(false), true),
    ("cycle.on_today", || json!(true), false),
    ("cycle.hc", || json!(false), true),
    // Watches and Health Connect: each phone asks its own Health Connect
    ("hc.read.steps", || json!(true), true),
    ("hc.read.workouts", || json!(true), true),
    ("hc.read.sleep", || json!(true), true),
    ("hc.read.heart", || json!(true), true),
    ("hc.read.body", || json!(true), true),
    ("hc.read.vitals", || json!(false), true),
    ("hc.read.nutrition", || json!(false), true),
    ("hc.write.nutrition", || json!(true), true),
    ("hc.write.weight", || json!(true), true),
    ("hc.write.workouts", || json!(true), true),
    ("hc.background", || json!(true), true),
    ("hc.priority.steps", || json!([]), true),
    ("hc.priority.sleep", || json!([]), true),
    ("hc.priority.heart", || json!([]), true),
    ("hc.priority.weight", || json!([]), true),
    // Notifications (handover §8.12) that aren't a page's own switch
    ("notify.goals", || json!(false), false),
    ("notify.hc_problem", || json!(true), false),
    // what the lock screen shows of Health's notifications (Plenty Core 0.33.0's lock-screen words): its plain
    // words ("Health reminder") to start, as the cycle's always were
    ("notify.lock", || json!("words"), false),
];

/// Protected keys: an import or a sync can only turn them on, never off.
const PROTECTED: &[&str] = &["cycle.phone_only", "cycle.lock"];

/// Every key, in order.
pub fn keys() -> impl Iterator<Item = &'static str> {
    TABLE.iter().map(|(k, _, _)| *k)
}

/// A key's default (none for a key Health doesn't have). `goal.weekend.*` follow their every-day key.
pub fn default(key: &str) -> Option<Value> {
    if let Some(rest) = key.strip_prefix("goal.weekend.") {
        return default(&format!("goal.{rest}"));
    }
    TABLE
        .iter()
        .find(|(k, _, _)| *k == key)
        .map(|(_, f, _)| f())
}

/// Whether a key stays on this phone.
pub fn phone_only(key: &str) -> bool {
    key.starts_with("hc.") || TABLE.iter().any(|(k, _, p)| *k == key && *p)
}

/// Whether a key is protected.
pub fn protected(key: &str) -> bool {
    PROTECTED.contains(&key)
}

/// The value to keep when `incoming` arrives from an import or another phone for `key` (a protected key only turns
/// on; a phone-only key never changes).
pub fn merge(key: &str, now: &Value, incoming: &Value) -> Value {
    if phone_only(key) && !protected(key) {
        return now.clone();
    }
    if protected(key) {
        let on = now.as_bool().unwrap_or(false) || incoming.as_bool().unwrap_or(false);
        return Value::Bool(on);
    }
    incoming.clone()
}

/// The goal keys the Goals record carries to every device.
pub fn goal_keys() -> Vec<&'static str> {
    keys()
        .filter(|k| k.starts_with("goal.") || *k == "day.start_min")
        .collect()
}

/// Today's goal for a `goal.*` key, honouring Different goals on weekends.
pub fn goal_for(get: &dyn Fn(&str) -> Value, key: &str, weekend: bool) -> i64 {
    let value = |k: &str| {
        get(k)
            .as_i64()
            .or_else(|| default(k).and_then(|v| v.as_i64()))
    };
    if weekend && get("goal.weekend_on").as_bool().unwrap_or(false) {
        if let Some(rest) = key.strip_prefix("goal.") {
            if let Some(v) = value(&format!("goal.weekend.{rest}")) {
                return v;
            }
        }
    }
    value(key).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_a_default_and_is_unique() {
        let mut seen = std::collections::HashSet::new();
        for k in keys() {
            assert!(seen.insert(k), "{k} twice");
            assert!(default(k).is_some(), "{k}");
        }
        assert_eq!(default("goal.weekend.steps"), Some(json!(8000)));
        assert_eq!(default("nonsense"), None);
    }

    #[test]
    fn protected_keys_only_turn_on() {
        assert_eq!(
            merge("cycle.phone_only", &json!(true), &json!(false)),
            json!(true)
        );
        assert_eq!(
            merge("cycle.phone_only", &json!(false), &json!(true)),
            json!(true)
        );
        assert_eq!(
            merge("hc.read.steps", &json!(true), &json!(false)),
            json!(true)
        );
        assert_eq!(merge("goal.steps", &json!(8000), &json!(9000)), json!(9000));
    }

    #[test]
    fn weekend_goals() {
        let get = |k: &str| match k {
            "goal.weekend_on" => json!(true),
            "goal.weekend.steps" => json!(5000),
            "goal.steps" => json!(10000),
            _ => serde_json::Value::Null,
        };
        assert_eq!(goal_for(&get, "goal.steps", true), 5000);
        assert_eq!(goal_for(&get, "goal.steps", false), 10000);
        assert_eq!(goal_for(&get, "goal.water_ml", true), 2500);
        assert!(goal_keys().contains(&"day.start_min"));
    }
}
