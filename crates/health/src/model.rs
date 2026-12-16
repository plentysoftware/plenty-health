//! The records (design handover §9.2 and §9.3): collection `health` (private-only) and collection `cycle`
//! (private-only), one `kind` in each record's data. Every record keeps the fields it doesn't know (`extra`), so a
//! newer phone's fields survive an older one; whole numbers only.
//!
//! New since the handover (Declan's answer H1, 16 December 2026: "sync everything by default"): **`reading`**, what
//! one phone read from Health Connect for one kind, one source app and one day, synced like everything else.
//!
//! ```
//! use health::model::Record;
//! let json = r#"{"kind":"water","time":1000,"ml":250,"drink":"Glass","future":7}"#;
//! let Record::Water(w) = Record::read(json).unwrap() else { unreachable!() };
//! assert_eq!(w.ml, 250);
//! assert!(Record::Water(w).to_json().contains("\"future\":7"));
//! ```

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Unknown fields, kept as they came.
pub type Extra = Map<String, Value>;

/// Nutrients, each optional (missing shows "–", never 0). Mass in mg, vitamin D and B12 in µg, energy in kJ.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nutrients {
    /// Energy (kJ).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy_kj: Option<i64>,
    /// Protein (mg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protein_mg: Option<i64>,
    /// Fat, total (mg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fat_mg: Option<i64>,
    /// Saturated fat (mg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub satfat_mg: Option<i64>,
    /// Carbohydrate (mg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carb_mg: Option<i64>,
    /// Sugars (mg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sugars_mg: Option<i64>,
    /// Dietary fibre (mg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fibre_mg: Option<i64>,
    /// Sodium (mg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sodium_mg: Option<i64>,
    /// Calcium (mg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calcium_mg: Option<i64>,
    /// Iron (mg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iron_mg: Option<i64>,
    /// Potassium (mg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub potassium_mg: Option<i64>,
    /// Magnesium (mg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magnesium_mg: Option<i64>,
    /// Vitamin D (µg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vitd_ug: Option<i64>,
    /// Vitamin B12 (µg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub b12_ug: Option<i64>,
    /// Caffeine (mg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caffeine_mg: Option<i64>,
}

/// A named serving: "1 biscuit" is 15 g.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Serving {
    /// "biscuit", "cup".
    pub name: String,
    /// Grams (or mL) in one.
    pub amount: i64,
}

/// About you (§7.2): one per person, id `<personId>.you`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct You {
    /// Name.
    #[serde(default)]
    pub name: String,
    /// Birthday, `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birthday: Option<String>,
    /// `female`, `male`, `intersex`, the person's own words, or none. Never used to work anything out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sex: Option<String>,
    /// `woman`, `man`, `nonbinary`, the person's own words, or none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gender: Option<String>,
    /// Height (mm).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_mm: Option<i64>,
    /// A typed step length (mm); 0 or none means from height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step_length_mm: Option<i64>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// Goals (§7.3): every `goal.*` and `day.start_min` value, so goals follow the person. Id `<personId>.goals`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Goals {
    /// Key to value, as Settings keeps them.
    #[serde(flatten)]
    pub values: Extra,
}

/// A food (the person's own, or a copy kept as a favourite): nutrients per 100 g (or 100 mL).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Food {
    /// Name.
    pub name: String,
    /// Brand.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub brand: String,
    /// Barcode.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub barcode: String,
    /// Nutrients per 100 g or 100 mL.
    #[serde(default)]
    pub per100: Nutrients,
    /// `g` or `mL`.
    #[serde(default = "grams")]
    pub per: String,
    /// Named servings.
    #[serde(default)]
    pub servings: Vec<Serving>,
    /// A favourite.
    #[serde(default)]
    pub favourite: bool,
    /// `own`, `afcd` (the Australian food list), `off` (Open Food Facts).
    #[serde(default = "own")]
    pub source: String,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

fn grams() -> String {
    "g".into()
}

fn own() -> String {
    "own".into()
}

/// One item in a saved meal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MealItem {
    /// The food's record id, when it's one of the person's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub food: Option<String>,
    /// A copy of the food, when it isn't.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<Food>,
    /// Grams (or mL).
    pub amount: i64,
}

/// A saved meal or recipe.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Meal {
    /// Name.
    pub name: String,
    /// What's in it.
    #[serde(default)]
    pub items: Vec<MealItem>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// Something eaten: a copy of the nutrients for the amount, so editing the food later never changes history.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// When (ms).
    pub time: i64,
    /// The meal slot (0 = the first meal in Settings › Food › Meals).
    #[serde(default)]
    pub meal: u8,
    /// The food's name.
    pub name: String,
    /// Its brand.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub brand: String,
    /// `afcd`, `off`, `own`, `quick`, `apple`, `ont`.
    #[serde(default = "own")]
    pub source: String,
    /// The food's key (a record id, `afcd:<code>` or `off:<barcode>`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub food: String,
    /// The amount, in `unit`s.
    #[serde(default)]
    pub amount: i64,
    /// `g`, `mL` or a serving's name (then `amount` is in thousandths of a serving).
    #[serde(default = "grams")]
    pub unit: String,
    /// Grams (or mL) eaten.
    #[serde(default)]
    pub grams: i64,
    /// The nutrients for what was eaten.
    #[serde(default)]
    pub nutrients: Nutrients,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// One of the person's drink buttons.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Drink {
    /// "Glass".
    pub name: String,
    /// The amount a tap adds.
    pub default_ml: i64,
    /// Caffeine in that amount.
    #[serde(default)]
    pub caffeine_mg: i64,
    /// `glass`, `bottle`, `cup`.
    #[serde(default)]
    pub icon: String,
    /// Where it sits (0 first).
    #[serde(default)]
    pub order: i64,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// Some water (any drink).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Water {
    /// When (ms).
    pub time: i64,
    /// How much.
    pub ml: i64,
    /// The drink's name.
    #[serde(default)]
    pub drink: String,
    /// Caffeine in it.
    #[serde(default)]
    pub caffeine_mg: i64,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// How hard a workout was.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    /// Easy.
    Easy,
    /// Moderate (counts towards move minutes).
    #[default]
    Moderate,
    /// Hard (counts towards move minutes).
    Hard,
}

/// A workout the person logged.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Workout {
    /// `walk`, `run`, `cycle`, `swim`, `strength`, `yoga`, `pilates`, `other`.
    #[serde(rename = "type")]
    pub kind: String,
    /// The name for Other.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub own_name: String,
    /// Started (ms).
    pub start: i64,
    /// How long (seconds).
    pub duration_s: i64,
    /// Distance (mm).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance_mm: Option<i64>,
    /// Energy used (kJ).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy_kj: Option<i64>,
    /// The energy is Health's estimate.
    #[serde(default)]
    pub energy_estimated: bool,
    /// How hard.
    #[serde(default)]
    pub effort: Effort,
    /// Notes.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// Also written to Health Connect.
    #[serde(default)]
    pub hc_written: bool,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// A weight (and body) entry.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Weight {
    /// When (ms).
    pub time: i64,
    /// Weight (g).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_g: Option<i64>,
    /// Body fat, per mille.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_fat_pm: Option<i64>,
    /// Waist (mm).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waist_mm: Option<i64>,
    /// A note.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// Sleep the person logged.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Sleep {
    /// Went to bed (ms).
    pub start: i64,
    /// Woke up (ms).
    pub end: i64,
    /// A nap.
    #[serde(default)]
    pub nap: bool,
    /// A note.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// A fast.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Fast {
    /// Started (ms).
    pub start: i64,
    /// Ended (ms); none while it's running.
    #[serde(default)]
    pub end: Option<i64>,
    /// The plan's fasting hours (16 for 16:8).
    pub plan_h: i64,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// A food from the Australian food list or Open Food Facts marked as a favourite, with a copy of it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Favourite {
    /// `afcd:<code>` or `off:<barcode>`.
    pub key: String,
    /// The copy.
    pub food: Food,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// A session inside a reading (a workout, a sleep, a reading at a moment when `start == end`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Session {
    /// Start (ms).
    pub start: i64,
    /// End (ms).
    pub end: i64,
    /// The value (steps, beats a minute, g, per mille, mL, kJ, mmHg × 1000 for blood pressure's top number…).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<i64>,
    /// A second value (blood pressure's bottom number).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value2: Option<i64>,
    /// A workout's type, as Health's types (`walk`…).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub what: String,
    /// Sleep stages: (start ms, end ms, `deep`/`light`/`rem`/`awake`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stages: Vec<(i64, i64, String)>,
}

/// What one phone read from Health Connect for one kind, one source app and one day (answer H1: synced).
/// Id `<device>.r.<kind>.<source>.<YYYY-MM-DD>`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// `steps`, `distance`, `floors`, `heart`, `resting_heart`, `weight`, `body_fat`, `sleep`, `exercise`, `oxygen`,
    /// `pressure`, `hydration`, `energy`.
    pub what: String,
    /// The source app's package (`com.garmin.android.apps.connectmobile`).
    pub source: String,
    /// The source's name for people ("Garmin Connect").
    #[serde(default)]
    pub source_name: String,
    /// The phone that read it (its device id).
    pub device: String,
    /// The phone's name ("Declan's Pixel").
    #[serde(default)]
    pub device_name: String,
    /// The Health day, `YYYY-MM-DD`.
    pub day: String,
    /// Hourly sums for steps, distance (mm) and floors, from the day's start: none where the source had nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hours: Vec<Option<i64>>,
    /// Sessions and single readings.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sessions: Vec<Session>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// A day in the cycle (collection `cycle`), id `<personId>.day.<YYYY-MM-DD>`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CycleDay {
    /// The day, `YYYY-MM-DD` (also in the id).
    pub date: String,
    /// `none`, `spotting`, `light`, `medium`, `heavy`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flow: Option<String>,
    /// How you feel (Cramps…), the person's own words included.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub feelings: Vec<String>,
    /// Mood.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mood: Vec<String>,
    /// Discharge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discharge: Option<String>,
    /// `negative`, `high`, `peak`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ovulation_test: Option<String>,
    /// Temperature on waking, milli-°C.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temp_mc: Option<i64>,
    /// The pill was taken.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pill_taken: Option<bool>,
    /// `protected`, `unprotected`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sex: Option<String>,
    /// Notes.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// The cycle's own settings (collection `cycle`), id `<personId>.settings`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CycleSettings {
    /// `due`, `baby`, `record`.
    #[serde(default)]
    pub purpose: String,
    /// Usual period length (days).
    #[serde(default)]
    pub period_len: i64,
    /// Usual cycle length (days).
    #[serde(default)]
    pub cycle_len: i64,
    /// `off`, `pregnant`, `breastfeeding`, `menopause`, `other`.
    #[serde(default)]
    pub pause: String,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// Any Health record.
#[derive(Debug, Clone, PartialEq)]
pub enum Record {
    /// About you.
    You(You),
    /// Goals.
    Goals(Goals),
    /// A food.
    Food(Food),
    /// A saved meal.
    Meal(Meal),
    /// Something eaten.
    Entry(Entry),
    /// A drink button.
    Drink(Drink),
    /// Some water.
    Water(Water),
    /// A workout.
    Workout(Workout),
    /// A weight.
    Weight(Weight),
    /// A sleep.
    Sleep(Sleep),
    /// A fast.
    Fast(Fast),
    /// A favourite from a list.
    Favourite(Favourite),
    /// What a phone read from Health Connect.
    Reading(Reading),
    /// A cycle day (collection `cycle`).
    CycleDay(CycleDay),
    /// The cycle's settings (collection `cycle`).
    CycleSettings(CycleSettings),
    /// A kind this version doesn't know: kept as it came.
    Other(Value),
}

/// A record that couldn't be read (never a crash).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable(pub String);

impl std::fmt::Display for Unreadable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "couldn't read a record: {}", self.0)
    }
}

impl std::error::Error for Unreadable {}

fn typed<T: for<'de> Deserialize<'de>>(v: Value) -> Result<T, Unreadable> {
    serde_json::from_value(v).map_err(|e| Unreadable(e.to_string()))
}

fn untyped<T: Serialize>(kind: &str, t: &T) -> Value {
    let mut v = serde_json::to_value(t).unwrap_or(Value::Null);
    if let Value::Object(m) = &mut v {
        m.shift_insert(0, "kind".into(), Value::String(kind.into()));
    }
    v
}

impl Record {
    /// Reads a record's JSON.
    pub fn read(json: &str) -> Result<Record, Unreadable> {
        let v: Value = serde_json::from_str(json).map_err(|e| Unreadable(e.to_string()))?;
        Record::from_value(v)
    }

    /// Reads a record's data.
    pub fn from_value(v: Value) -> Result<Record, Unreadable> {
        let kind = v
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let mut body = v.clone();
        if let Value::Object(m) = &mut body {
            m.shift_remove("kind");
        }
        Ok(match kind.as_str() {
            "you" => Record::You(typed(body)?),
            "goals" => Record::Goals(typed(body)?),
            "food" => Record::Food(typed(body)?),
            "meal" => Record::Meal(typed(body)?),
            "entry" => Record::Entry(typed(body)?),
            "drink" => Record::Drink(typed(body)?),
            "water" => Record::Water(typed(body)?),
            "workout" => Record::Workout(typed(body)?),
            "weight" => Record::Weight(typed(body)?),
            "sleep" => Record::Sleep(typed(body)?),
            "fast" => Record::Fast(typed(body)?),
            "favourite" => Record::Favourite(typed(body)?),
            "reading" => Record::Reading(typed(body)?),
            "day" => Record::CycleDay(typed(body)?),
            "cyclesettings" => Record::CycleSettings(typed(body)?),
            "" => return Err(Unreadable("no kind".into())),
            _ => Record::Other(v),
        })
    }

    /// The record's kind.
    pub fn kind(&self) -> &str {
        match self {
            Record::You(_) => "you",
            Record::Goals(_) => "goals",
            Record::Food(_) => "food",
            Record::Meal(_) => "meal",
            Record::Entry(_) => "entry",
            Record::Drink(_) => "drink",
            Record::Water(_) => "water",
            Record::Workout(_) => "workout",
            Record::Weight(_) => "weight",
            Record::Sleep(_) => "sleep",
            Record::Fast(_) => "fast",
            Record::Favourite(_) => "favourite",
            Record::Reading(_) => "reading",
            Record::CycleDay(_) => "day",
            Record::CycleSettings(_) => "cyclesettings",
            Record::Other(v) => v.get("kind").and_then(Value::as_str).unwrap_or(""),
        }
    }

    /// The collection it belongs in.
    pub fn collection(&self) -> &'static str {
        match self {
            Record::CycleDay(_) | Record::CycleSettings(_) => crate::CYCLE,
            _ => crate::COLLECTION,
        }
    }

    /// The record's data, `kind` first.
    pub fn to_value(&self) -> Value {
        match self {
            Record::You(r) => untyped("you", r),
            Record::Goals(r) => untyped("goals", r),
            Record::Food(r) => untyped("food", r),
            Record::Meal(r) => untyped("meal", r),
            Record::Entry(r) => untyped("entry", r),
            Record::Drink(r) => untyped("drink", r),
            Record::Water(r) => untyped("water", r),
            Record::Workout(r) => untyped("workout", r),
            Record::Weight(r) => untyped("weight", r),
            Record::Sleep(r) => untyped("sleep", r),
            Record::Fast(r) => untyped("fast", r),
            Record::Favourite(r) => untyped("favourite", r),
            Record::Reading(r) => untyped("reading", r),
            Record::CycleDay(r) => untyped("day", r),
            Record::CycleSettings(r) => untyped("cyclesettings", r),
            Record::Other(v) => v.clone(),
        }
    }

    /// The record's JSON.
    pub fn to_json(&self) -> String {
        self.to_value().to_string()
    }
}

/// Ids (§9.2): the person's own records by person, the rest by device so two phones never clash.
pub mod ids {
    /// About you.
    pub fn you(person: &str) -> String {
        format!("{person}.you")
    }
    /// Goals.
    pub fn goals(person: &str) -> String {
        format!("{person}.goals")
    }
    /// A favourite from a list.
    pub fn favourite(person: &str, food_key: &str) -> String {
        format!("{person}.fav.{food_key}")
    }
    /// A cycle day.
    pub fn cycle_day(person: &str, date: &str) -> String {
        format!("{person}.day.{date}")
    }
    /// The cycle's settings.
    pub fn cycle_settings(person: &str) -> String {
        format!("{person}.settings")
    }
    /// What a phone read.
    pub fn reading(device: &str, what: &str, source: &str, day: &str) -> String {
        format!("{device}.r.{what}.{source}.{day}")
    }
    /// A new record made on this device (`<device>.<kind>.<n>`).
    pub fn new(device: &str, kind: &str, n: u64) -> String {
        format!("{device}.{kind}.{n:x}")
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use super::*;

    #[test]
    fn every_kind_round_trips() {
        let samples = [
            r#"{"kind":"you","name":"Sam","sex":"Own words","height_mm":1720}"#,
            r#"{"kind":"goals","goal.steps":8000,"day.start_min":0}"#,
            r#"{"kind":"food","name":"Weet-Bix","per100":{"energy_kj":1500},"per":"g","servings":[{"name":"biscuit","amount":15}],"favourite":false,"source":"own"}"#,
            r#"{"kind":"meal","name":"Brekky","items":[{"food":"d1.food.1","amount":30}]}"#,
            r#"{"kind":"entry","time":5,"meal":1,"name":"Apple","source":"quick","amount":1,"unit":"g","grams":0,"nutrients":{"energy_kj":300}}"#,
            r#"{"kind":"drink","name":"Glass","default_ml":250,"caffeine_mg":0,"icon":"glass","order":0}"#,
            r#"{"kind":"workout","type":"walk","start":1,"duration_s":1920,"energy_estimated":true,"effort":"hard","hc_written":false}"#,
            r#"{"kind":"weight","time":1,"weight_g":82400}"#,
            r#"{"kind":"sleep","start":1,"end":2,"nap":true}"#,
            r#"{"kind":"fast","start":1,"end":null,"plan_h":16}"#,
            r#"{"kind":"reading","what":"steps","source":"com.garmin","device":"d1","day":"2026-12-14","hours":[null,5]}"#,
            r#"{"kind":"day","date":"2026-12-14","flow":"light","feelings":["Cramps"]}"#,
            r#"{"kind":"cyclesettings","purpose":"due","period_len":5,"cycle_len":28,"pause":"off"}"#,
        ];
        for s in samples {
            let r = Record::read(s).unwrap();
            let again = Record::read(&r.to_json()).unwrap();
            assert_eq!(r, again, "{s}");
            assert!(!matches!(r, Record::Other(_)), "{s}");
        }
    }

    #[test]
    fn unknown_kinds_and_fields_survive() {
        let r = Record::read(r#"{"kind":"newthing","x":1}"#).unwrap();
        assert_eq!(r.kind(), "newthing");
        assert_eq!(r.to_json(), r#"{"kind":"newthing","x":1}"#);
        let r = Record::read(r#"{"kind":"sleep","start":1,"end":2,"quality":4}"#).unwrap();
        assert!(r.to_json().contains("\"quality\":4"));
    }

    #[test]
    fn bad_input_is_an_error_not_a_crash() {
        assert!(Record::read("not json").is_err());
        assert!(Record::read(r#"{"x":1}"#).is_err());
        assert!(Record::read(r#"{"kind":"water","ml":"lots"}"#).is_err());
    }

    #[test]
    fn cycle_records_go_in_their_own_collection() {
        let r = Record::read(r#"{"kind":"day","date":"2026-12-14"}"#).unwrap();
        assert_eq!(r.collection(), "cycle");
        let r = Record::read(r#"{"kind":"sleep","start":1,"end":2}"#).unwrap();
        assert_eq!(r.collection(), "health");
        assert_eq!(ids::cycle_day("p1", "2026-12-14"), "p1.day.2026-12-14");
        assert_eq!(ids::new("d1", "water", 255), "d1.water.ff");
    }
}
