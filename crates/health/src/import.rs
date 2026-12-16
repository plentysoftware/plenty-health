//! Bringing in from other apps (handover §9.5). Every row is checked, nothing crashes, and the app adds only what
//! isn't there already (same time and value, checked by the logic against what's kept). Here:
//!
//! - a plain weight CSV (date, weight in kg);
//! - openScale's CSV (`dateTime`, `weight`, `fat`, `waist`);
//! - Apple Health's `export.xml`, **streamed** (an export can be gigabytes): weight, body fat, water, food energy,
//!   sleep, workouts, steps (as a `reading` from `apple`, hourly) and menstrual flow (kept only while Cycle is on).
//!
//! - OpenNutriTracker's export (the `.zip` from its Settings › Export, JSON or CSV), as its `docs/export-format.md`
//!   describes it: what was eaten (with its nutrients for the amount eaten) and workouts.
//!
//! Samsung Health's CSV is held: Samsung doesn't publish what its export's files and columns mean (docs/STATUS.md).
//!
//! ```
//! use health::import::weights_csv;
//! let tz = jiff::tz::TimeZone::get("Australia/Melbourne").unwrap();
//! let got = weights_csv("date,weight\n2026-12-14,82.4\nnonsense,row\n", &tz);
//! assert_eq!(got.records.len(), 1);
//! assert_eq!(got.skipped, 1);
//! ```

use std::collections::BTreeMap;
use std::io::BufRead;

use jiff::tz::TimeZone;
use quick_xml::events::{BytesStart, Event};

use crate::model::{
    CycleDay, Effort, Entry, Nutrients, Reading, Record, Sleep, Water, Weight, Workout,
};
use crate::units::read_thousandths;

/// What came in.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Brought {
    /// The records, new ids still to be given (`Reading`s carry theirs in their fields).
    pub records: Vec<Record>,
    /// Rows that couldn't be read.
    pub skipped: usize,
}

fn date_ms(text: &str, tz: &TimeZone) -> Option<i64> {
    let t = text.trim();
    if let Ok(ts) = t.parse::<jiff::Timestamp>() {
        return Some(ts.as_millisecond());
    }
    // Apple: "2026-12-14 07:05:00 +1000"
    if let Ok(z) =
        jiff::fmt::strtime::parse("%Y-%m-%d %H:%M:%S %z", t).and_then(|p| p.to_timestamp())
    {
        return Some(z.as_millisecond());
    }
    if let Ok(dt) = t.parse::<jiff::civil::DateTime>() {
        return dt
            .to_zoned(tz.clone())
            .ok()
            .map(|z| z.timestamp().as_millisecond());
    }
    if let Ok(d) = t.parse::<jiff::civil::Date>() {
        return Some(crate::day::at_minute(d, 0, tz));
    }
    // openScale and spreadsheets: "2026-12-14 07:05"
    jiff::civil::DateTime::strptime("%Y-%m-%d %H:%M", t)
        .ok()
        .and_then(|dt| dt.to_zoned(tz.clone()).ok())
        .map(|z| z.timestamp().as_millisecond())
}

fn weight(time: i64, g: Option<i64>, fat_pm: Option<i64>, waist_mm: Option<i64>) -> Record {
    Record::Weight(Weight {
        time,
        weight_g: g,
        body_fat_pm: fat_pm,
        waist_mm,
        ..Default::default()
    })
}

/// A plain weight CSV: a date (or date and time) and a weight in kg; a header row is skipped.
pub fn weights_csv(text: &str, tz: &TimeZone) -> Brought {
    let mut out = Brought::default();
    let mut r = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());
    for (i, row) in r.records().enumerate() {
        let Ok(row) = row else {
            out.skipped += 1;
            continue;
        };
        let t = row.get(0).and_then(|c| date_ms(c, tz));
        let g = row
            .get(1)
            .and_then(read_thousandths)
            .filter(|g| *g > 0 && *g < 700_000);
        match (t, g) {
            (Some(t), Some(g)) => out.records.push(weight(t, Some(g), None, None)),
            _ if i == 0 => {}
            _ => out.skipped += 1,
        }
    }
    out
}

/// openScale's CSV export (`dateTime`, `weight`, and when present `fat` in percent and `waist` in cm).
pub fn openscale_csv(text: &str, tz: &TimeZone) -> Brought {
    let mut out = Brought::default();
    let mut r = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(text.as_bytes());
    let Ok(head) = r.headers().cloned() else {
        return out;
    };
    let col = |name: &str| {
        head.iter()
            .position(|h| h.trim().eq_ignore_ascii_case(name))
    };
    let (Some(dc), Some(wc)) = (col("dateTime"), col("weight")) else {
        out.skipped = 1;
        return out;
    };
    let fc = col("fat");
    let wa = col("waist");
    for row in r.records() {
        let Ok(row) = row else {
            out.skipped += 1;
            continue;
        };
        let t = row.get(dc).and_then(|c| date_ms(c, tz));
        let g = row.get(wc).and_then(read_thousandths).filter(|g| *g > 0);
        // percent to per mille: thousandths of a percent / 100
        let fat = fc
            .and_then(|c| row.get(c))
            .and_then(read_thousandths)
            .filter(|f| *f > 0)
            .map(|f| (f + 50) / 100);
        let waist = wa
            .and_then(|c| row.get(c))
            .and_then(read_thousandths)
            .filter(|w| *w > 0)
            .map(|w| (w + 50) / 100);
        match (t, g) {
            (Some(t), Some(g)) => out.records.push(weight(t, Some(g), fat, waist)),
            _ => out.skipped += 1,
        }
    }
    out
}

fn attrs(e: &BytesStart<'_>) -> BTreeMap<String, String> {
    e.attributes()
        .flatten()
        .filter_map(|a| {
            let k = String::from_utf8_lossy(a.key.as_ref()).to_string();
            a.unescape_value().ok().map(|v| (k, v.to_string()))
        })
        .collect()
}

fn apple_workout(kind: &str) -> &'static str {
    match kind.trim_start_matches("HKWorkoutActivityType") {
        "Walking" | "Hiking" => "walk",
        "Running" => "run",
        "Cycling" => "cycle",
        "Swimming" => "swim",
        "TraditionalStrengthTraining" | "FunctionalStrengthTraining" => "strength",
        "Yoga" => "yoga",
        "Pilates" => "pilates",
        _ => "other",
    }
}

/// Apple Health's `export.xml`, read as a stream. `day_start` is Day starts at, for the hourly steps.
pub fn apple<R: BufRead>(xml: R, tz: &TimeZone, day_start: i32) -> Brought {
    let mut out = Brought::default();
    let mut reader = quick_xml::Reader::from_reader(xml);
    let mut buf = Vec::new();
    // steps per Health day, hourly
    let mut steps: BTreeMap<String, Vec<Option<i64>>> = BTreeMap::new();
    let mut flows: BTreeMap<String, String> = BTreeMap::new();
    loop {
        let ev = reader.read_event_into(&mut buf);
        let e = match ev {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => e,
            Ok(Event::Eof) => break,
            Err(_) => {
                out.skipped += 1;
                break;
            }
            _ => {
                buf.clear();
                continue;
            }
        };
        let name = e.name().as_ref().to_vec();
        let a = attrs(&e);
        buf.clear();
        let get = |k: &str| a.get(k).map(String::as_str).unwrap_or("");
        let start = date_ms(get("startDate"), tz);
        let end = date_ms(get("endDate"), tz);
        let value = read_thousandths(get("value"));
        match (name.as_slice(), get("type")) {
            (b"Record", "HKQuantityTypeIdentifierBodyMass") => match (start, value) {
                (Some(t), Some(v)) => {
                    let g = if get("unit") == "lb" {
                        v * 45_359 / 100_000
                    } else {
                        v
                    };
                    out.records.push(weight(t, Some(g), None, None));
                }
                _ => out.skipped += 1,
            },
            (b"Record", "HKQuantityTypeIdentifierBodyFatPercentage") => match (start, value) {
                // 0.25 is 25%: thousandths 250 is 250 per mille
                (Some(t), Some(v)) => out.records.push(weight(t, None, Some(v), None)),
                _ => out.skipped += 1,
            },
            (b"Record", "HKQuantityTypeIdentifierDietaryWater") => match (start, value) {
                (Some(t), Some(v)) => {
                    let ml = if get("unit") == "L" { v } else { v / 1000 };
                    out.records.push(Record::Water(Water {
                        time: t,
                        ml,
                        drink: "Apple Health".into(),
                        ..Default::default()
                    }));
                }
                _ => out.skipped += 1,
            },
            (b"Record", "HKQuantityTypeIdentifierDietaryEnergyConsumed") => match (start, value) {
                (Some(t), Some(v)) => {
                    let kj = if get("unit") == "kJ" {
                        v / 1000
                    } else {
                        crate::units::cal_to_kj(v / 1000)
                    };
                    out.records.push(Record::Entry(Entry {
                        time: t,
                        name: "Apple Health".into(),
                        source: "apple".into(),
                        unit: "g".into(),
                        nutrients: Nutrients {
                            energy_kj: Some(kj),
                            ..Default::default()
                        },
                        ..Default::default()
                    }));
                }
                _ => out.skipped += 1,
            },
            (b"Record", "HKCategoryTypeIdentifierSleepAnalysis") => {
                if get("value").contains("Asleep") {
                    match (start, end) {
                        (Some(s), Some(e)) if e > s => out.records.push(Record::Sleep(Sleep {
                            start: s,
                            end: e,
                            ..Default::default()
                        })),
                        _ => out.skipped += 1,
                    }
                }
            }
            (b"Record", "HKQuantityTypeIdentifierStepCount") => match (start, value) {
                (Some(s), Some(v)) => {
                    let day = crate::day::day_of(s, tz, day_start);
                    let (d0, _) = crate::day::bounds(day, tz, day_start);
                    let hour = ((s - d0) / crate::HOUR).clamp(0, 24) as usize;
                    let hours = steps
                        .entry(crate::day::key(day))
                        .or_insert_with(|| vec![None; 25]);
                    if let Some(slot) = hours.get_mut(hour) {
                        *slot = Some(slot.unwrap_or(0) + v / 1000);
                    }
                }
                _ => out.skipped += 1,
            },
            (b"Record", "HKCategoryTypeIdentifierMenstrualFlow") => match start {
                Some(s) => {
                    let flow = match get("value").trim_start_matches("HKCategoryValueMenstrualFlow")
                    {
                        "Light" => "light",
                        "Medium" | "Unspecified" => "medium",
                        "Heavy" => "heavy",
                        "None" => "none",
                        _ => "medium",
                    };
                    flows.insert(crate::day::key(crate::day::day_of(s, tz, 0)), flow.into());
                }
                None => out.skipped += 1,
            },
            (b"Workout", _) => match start {
                Some(s) => {
                    let mins = read_thousandths(get("duration")).unwrap_or(0);
                    let duration_s = match get("durationUnit") {
                        "s" | "sec" => mins / 1000,
                        "hr" => mins * 3600 / 1000,
                        _ => mins * 60 / 1000,
                    };
                    let distance_mm = read_thousandths(get("totalDistance")).map(|d| {
                        match get("totalDistanceUnit") {
                            "mi" => d * 1_609_344 / 1000,
                            "m" => d,
                            _ => d * 1000,
                        }
                    });
                    let energy_kj = read_thousandths(get("totalEnergyBurned")).map(|e| {
                        if get("totalEnergyBurnedUnit") == "kJ" {
                            e / 1000
                        } else {
                            crate::units::cal_to_kj(e / 1000)
                        }
                    });
                    out.records.push(Record::Workout(Workout {
                        kind: apple_workout(get("workoutActivityType")).into(),
                        start: s,
                        duration_s,
                        distance_mm,
                        energy_kj,
                        effort: Effort::Moderate,
                        ..Default::default()
                    }));
                }
                None => out.skipped += 1,
            },
            _ => {}
        }
    }
    for (day, hours) in steps {
        out.records.push(Record::Reading(Reading {
            what: "steps".into(),
            source: "apple".into(),
            source_name: "Apple Health".into(),
            device: "apple".into(),
            day,
            hours,
            ..Default::default()
        }));
    }
    for (date, flow) in flows {
        out.records.push(Record::CycleDay(CycleDay {
            date,
            flow: Some(flow),
            ..Default::default()
        }));
    }
    out
}

// ---------------------------------------------------------------- OpenNutriTracker

/// A number from JSON, or from CSV text with `.` or `,` as the decimal mark (`Infinity` and `NaN` are no number).
fn ont_number(v: Option<&serde_json::Value>) -> Option<f64> {
    let n = match v? {
        serde_json::Value::Number(n) => n.as_f64(),
        serde_json::Value::String(s) => s.trim().replace(',', ".").parse::<f64>().ok(),
        _ => None,
    }?;
    n.is_finite().then_some(n)
}

fn ont_text(v: Option<&serde_json::Value>) -> String {
    match v {
        Some(serde_json::Value::String(s)) => s.trim().to_string(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

/// The meal slot from OpenNutriTracker's `type`.
fn ont_meal(t: &str) -> u8 {
    match t.trim().to_ascii_lowercase().as_str() {
        "lunch" => 1,
        "dinner" => 2,
        "snack" => 3,
        _ => 0,
    }
}

/// One intake (`user_intake.json`'s shape; the CSV rows are turned into it first) as an Entry.
fn ont_intake(row: &serde_json::Value, tz: &TimeZone) -> Option<Entry> {
    let time = date_ms(&ont_text(row.get("dateTime")), tz)?;
    let meal = row.get("meal")?;
    let n = meal.get("nutriments").cloned().unwrap_or_default();
    let amount = ont_number(row.get("amount")).filter(|a| *a > 0.0)?;
    let unit = ont_text(row.get("unit")).to_ascii_lowercase();
    // grams (or mL) eaten
    let grams = match unit.as_str() {
        "g" | "ml" => amount,
        "serving" => amount * ont_number(meal.get("servingQuantity")).filter(|q| *q > 0.0)?,
        _ => return None,
    };
    let name = ont_text(meal.get("name"));
    let source = ont_text(meal.get("source"));
    let code = ont_text(meal.get("code"));
    // Open Food Facts rows from before dataVersion 1 kept minerals and vitamins in grams
    let old_off = source == "off" && ont_number(meal.get("dataVersion")).unwrap_or(0.0) < 1.0;
    let per = |key: &str, scale: f64| -> Option<i64> {
        let v = ont_number(n.get(key))?;
        Some((v * grams / 100.0 * scale).round() as i64).filter(|x| *x >= 0)
    };
    let small = |key: &str, unit: f64| per(key, if old_off { unit * 1_000.0 } else { 1.0 });
    let nutrients = Nutrients {
        energy_kj: per("energyKcal100", 4.184),
        protein_mg: per("proteins100", 1000.0),
        fat_mg: per("fat100", 1000.0),
        satfat_mg: per("saturatedFat100", 1000.0),
        carb_mg: per("carbohydrates100", 1000.0),
        sugars_mg: per("sugars100", 1000.0),
        fibre_mg: per("fiber100", 1000.0),
        sodium_mg: small("sodium100", 1.0),
        calcium_mg: small("calcium100", 1.0),
        iron_mg: small("iron100", 1.0),
        potassium_mg: small("potassium100", 1.0),
        magnesium_mg: small("magnesium100", 1.0),
        vitd_ug: small("vitaminD100", 1_000.0),
        b12_ug: small("vitaminB12100", 1_000.0),
        ..Nutrients::default()
    };
    let (unit_out, amount_out) = match unit.as_str() {
        "g" => ("g".to_string(), amount.round() as i64),
        "ml" => ("mL".to_string(), amount.round() as i64),
        _ => ("serving".to_string(), (amount * 1000.0).round() as i64),
    };
    Some(Entry {
        time,
        meal: ont_meal(&ont_text(row.get("type"))),
        name: if name.is_empty() {
            "OpenNutriTracker".into()
        } else {
            crate::cut(&name, crate::limits::TEXT)
        },
        brand: crate::cut(&ont_text(meal.get("brands")), crate::limits::TEXT),
        source: "ont".into(),
        food: if source == "off" && !code.is_empty() {
            format!("off:{code}")
        } else {
            String::new()
        },
        amount: amount_out,
        unit: unit_out,
        grams: grams.round() as i64,
        nutrients,
        ..Default::default()
    })
}

/// One activity (`user_activity.json`'s shape) as a Workout: its kind from the Compendium code and words, how hard
/// from its MET, its energy as OpenNutriTracker kept it.
fn ont_activity(row: &serde_json::Value, tz: &TimeZone) -> Option<Workout> {
    let start = date_ms(&ont_text(row.get("date")), tz)?;
    let minutes = ont_number(row.get("duration")).filter(|m| *m > 0.0 && *m < 24.0 * 60.0)?;
    let a = row.get("physicalActivityDBO").cloned().unwrap_or_default();
    let code = ont_text(a.get("code"));
    let words = format!(
        "{} {}",
        ont_text(a.get("specificActivity")),
        ont_text(a.get("description"))
    )
    .to_lowercase();
    let kind = if words.contains("yoga") {
        "yoga"
    } else if words.contains("pilates") {
        "pilates"
    } else if words.contains("swim") {
        "swim"
    } else if code.starts_with("17") || words.starts_with("walking") {
        "walk"
    } else if code.starts_with("12") {
        "run"
    } else if code.starts_with("01") {
        "cycle"
    } else if words.contains("resistance") || words.contains("weight") {
        "strength"
    } else {
        "other"
    };
    let mets = ont_number(a.get("mets")).unwrap_or(4.0);
    let kcal = ont_number(row.get("userKcal")).or_else(|| ont_number(row.get("burnedKcal")));
    Some(Workout {
        kind: kind.into(),
        own_name: if kind == "other" {
            crate::cut(&ont_text(a.get("specificActivity")), crate::limits::TEXT)
        } else {
            String::new()
        },
        start,
        duration_s: (minutes * 60.0).round() as i64,
        energy_kj: kcal
            .filter(|k| *k >= 0.0)
            .map(|k| (k * 4.184).round() as i64),
        effort: if mets < 3.0 {
            Effort::Easy
        } else if mets <= 6.0 {
            Effort::Moderate
        } else {
            Effort::Hard
        },
        ..Default::default()
    })
}

/// A CSV file's rows as objects, by lower-case header.
fn ont_csv(text: &str) -> Vec<serde_json::Map<String, serde_json::Value>> {
    let mut r = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(text.as_bytes());
    let Ok(head) = r.headers().cloned() else {
        return Vec::new();
    };
    let head: Vec<String> = head.iter().map(|h| h.trim().to_lowercase()).collect();
    r.records()
        .map(|row| {
            let mut m = serde_json::Map::new();
            if let Ok(row) = row {
                for (h, v) in head.iter().zip(row.iter()) {
                    if !v.trim().is_empty() {
                        m.insert(h.clone(), serde_json::Value::String(v.to_string()));
                    }
                }
            }
            m
        })
        .collect()
}

/// `user_intake.csv`'s flat row in the JSON shape.
fn ont_intake_of_csv(m: &serde_json::Map<String, serde_json::Value>) -> serde_json::Value {
    let g = |k: &str| m.get(k).cloned().unwrap_or(serde_json::Value::Null);
    let mut n = serde_json::Map::new();
    for (csv_key, json_key) in [
        ("kcal_per_100g", "energyKcal100"),
        ("carbs_per_100g", "carbohydrates100"),
        ("fat_per_100g", "fat100"),
        ("protein_per_100g", "proteins100"),
        ("sugars_per_100g", "sugars100"),
        ("saturated_fat_per_100g", "saturatedFat100"),
        ("fiber_per_100g", "fiber100"),
        ("sodium_per_100g", "sodium100"),
        ("calcium_per_100g", "calcium100"),
        ("iron_per_100g", "iron100"),
        ("potassium_per_100g", "potassium100"),
        ("magnesium_per_100g", "magnesium100"),
        ("vitamin_d_per_100g", "vitaminD100"),
        ("vitamin_b12_per_100g", "vitaminB12100"),
    ] {
        n.insert(json_key.into(), g(csv_key));
    }
    serde_json::json!({
        "dateTime": g("date_time"),
        "type": g("type"),
        "amount": g("amount"),
        "unit": g("unit"),
        "meal": {
            "code": g("meal_code"),
            "name": g("meal_name"),
            "brands": g("meal_brands"),
            "source": g("meal_source"),
            "servingQuantity": g("meal_serving_quantity"),
            "dataVersion": g("meal_data_version"),
            "nutriments": n,
        }
    })
}

/// `user_activity.csv`'s flat row in the JSON shape.
fn ont_activity_of_csv(m: &serde_json::Map<String, serde_json::Value>) -> serde_json::Value {
    let g = |k: &str| m.get(k).cloned().unwrap_or(serde_json::Value::Null);
    serde_json::json!({
        "date": g("date"),
        "duration": g("duration"),
        "burnedKcal": g("burned_kcal"),
        "userKcal": g("user_kcal"),
        "physicalActivityDBO": {
            "code": g("activity_code"),
            "specificActivity": g("specific_activity"),
            "description": g("description"),
            "mets": g("mets"),
        }
    })
}

/// OpenNutriTracker's export, its files by name (`user_intake.json`, `user_activity.json`, or the CSV bundle's
/// `user_intake.csv`, `user_activity.csv`): what was eaten and the workouts. Tracked days, recipes and goals aren't
/// brought in (Health works its days out from what was eaten).
pub fn opennutritracker(files: &[(String, String)], tz: &TimeZone) -> Brought {
    let mut out = Brought::default();
    let file = |name: &str| {
        files
            .iter()
            .find(|(n, _)| n.rsplit('/').next() == Some(name))
            .map(|(_, t)| t.as_str())
    };
    let rows = |json: Option<&str>,
                csv: Option<&str>,
                of_csv: fn(&serde_json::Map<String, serde_json::Value>) -> serde_json::Value|
     -> Vec<serde_json::Value> {
        if let Some(j) = json {
            return match serde_json::from_str::<serde_json::Value>(j) {
                Ok(serde_json::Value::Array(a)) => a,
                _ => Vec::new(),
            };
        }
        csv.map(|c| ont_csv(c).iter().map(of_csv).collect())
            .unwrap_or_default()
    };
    for row in rows(
        file("user_intake.json"),
        file("user_intake.csv"),
        ont_intake_of_csv,
    ) {
        match ont_intake(&row, tz) {
            Some(e) => out.records.push(Record::Entry(e)),
            None => out.skipped += 1,
        }
    }
    for row in rows(
        file("user_activity.json"),
        file("user_activity.csv"),
        ont_activity_of_csv,
    ) {
        match ont_activity(&row, tz) {
            Some(w) => out.records.push(Record::Workout(w)),
            None => out.skipped += 1,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use super::*;

    fn mel() -> TimeZone {
        TimeZone::get("Australia/Melbourne").unwrap()
    }

    #[test]
    fn openscale() {
        let text = "\"biceps\",\"dateTime\",\"fat\",\"waist\",\"weight\"\n0,\"2026-12-14 07:05\",22.5,90,82.4\n0,\"bad\",1,1,1\n";
        let got = openscale_csv(text, &mel());
        assert_eq!(got.skipped, 1);
        let Record::Weight(w) = &got.records[0] else {
            panic!()
        };
        assert_eq!(w.weight_g, Some(82_400));
        assert_eq!(w.body_fat_pm, Some(225));
        assert_eq!(w.waist_mm, Some(900));
        assert_eq!(openscale_csv("a,b\n1,2\n", &mel()).skipped, 1);
    }

    #[test]
    fn apple_export_streamed() {
        let xml = r#"<?xml version="1.0"?>
<HealthData>
 <Record type="HKQuantityTypeIdentifierBodyMass" unit="kg" value="82.4" startDate="2026-12-14 07:05:00 +1100" endDate="2026-12-14 07:05:00 +1100"/>
 <Record type="HKQuantityTypeIdentifierStepCount" unit="count" value="120" startDate="2026-12-14 08:10:00 +1100" endDate="2026-12-14 08:20:00 +1100"/>
 <Record type="HKQuantityTypeIdentifierStepCount" unit="count" value="30" startDate="2026-12-14 08:40:00 +1100" endDate="2026-12-14 08:45:00 +1100"/>
 <Record type="HKQuantityTypeIdentifierDietaryWater" unit="mL" value="250" startDate="2026-12-14 09:00:00 +1100" endDate="2026-12-14 09:00:00 +1100"/>
 <Record type="HKCategoryTypeIdentifierSleepAnalysis" value="HKCategoryValueSleepAnalysisAsleepCore" startDate="2026-12-13 22:48:00 +1100" endDate="2026-12-14 06:00:00 +1100"/>
 <Record type="HKCategoryTypeIdentifierSleepAnalysis" value="HKCategoryValueSleepAnalysisInBed" startDate="2026-12-13 22:30:00 +1100" endDate="2026-12-14 06:10:00 +1100"/>
 <Record type="HKCategoryTypeIdentifierMenstrualFlow" value="HKCategoryValueMenstrualFlowHeavy" startDate="2026-12-14 08:00:00 +1100" endDate="2026-12-14 08:00:00 +1100"/>
 <Record type="HKQuantityTypeIdentifierBodyMass" unit="kg" value="lots" startDate="2026-12-14 07:05:00 +1100"/>
 <Workout workoutActivityType="HKWorkoutActivityTypeWalking" duration="32" durationUnit="min" totalDistance="3.1" totalDistanceUnit="km" startDate="2026-12-14 06:40:00 +1100" endDate="2026-12-14 07:12:00 +1100"/>
</HealthData>"#;
        let got = apple(xml.as_bytes(), &mel(), 0);
        assert_eq!(got.skipped, 1);
        let kinds: Vec<&str> = got.records.iter().map(Record::kind).collect();
        assert_eq!(
            kinds,
            ["weight", "water", "sleep", "workout", "reading", "day"]
        );
        let Record::Reading(r) = &got.records[4] else {
            panic!()
        };
        assert_eq!(r.hours[8], Some(150));
        let Record::Workout(w) = &got.records[3] else {
            panic!()
        };
        assert_eq!(
            (w.kind.as_str(), w.duration_s, w.distance_mm),
            ("walk", 1920, Some(3_100_000))
        );
    }

    #[test]
    fn opennutritracker_json_and_csv() {
        let intake = r#"[
          {"id": "a", "unit": "g", "amount": 120.0, "type": "breakfast", "dateTime": "2026-12-14T08:15:00.000",
           "meal": {"code": "9300633", "name": "Whole Milk", "brands": "Acme", "source": "off", "servingQuantity": 250.0,
                    "nutriments": {"energyKcal100": 61.0, "proteins100": 3.2, "fat100": 3.3, "sodium100": 0.044},
                    "dataVersion": 0}},
          {"id": "b", "unit": "serving", "amount": 2, "type": "snack", "dateTime": "2026-12-14T15:00:00.000",
           "meal": {"name": "Biscuit", "source": "custom", "servingQuantity": 15,
                    "nutriments": {"energyKcal100": 480, "sodium100": 300}, "dataVersion": 1}},
          {"id": "c", "unit": "oz", "amount": 1, "type": "lunch", "dateTime": "2026-12-14T12:00:00.000", "meal": {}}
        ]"#;
        let activity = r#"[
          {"id": "r", "duration": 45.0, "burnedKcal": 320.0, "userKcal": null, "date": "2026-12-14T18:00:00.000",
           "physicalActivityDBO": {"code": "12050", "specificActivity": "Running, 6 mph", "description": "", "mets": 9.3, "type": "running"}},
          {"id": "y", "duration": 30, "burnedKcal": 90, "date": "2026-12-15T07:00:00.000",
           "physicalActivityDBO": {"code": "02185", "specificActivity": "Yoga, Vinyasa", "mets": 2.7, "type": "conditioningExercise"}}
        ]"#;
        let files = vec![
            ("export/user_intake.json".to_string(), intake.to_string()),
            ("user_activity.json".to_string(), activity.to_string()),
        ];
        let got = opennutritracker(&files, &mel());
        assert_eq!(got.skipped, 1, "ounces aren't a unit Health keeps");
        let entries: Vec<&Entry> = got
            .records
            .iter()
            .filter_map(|r| match r {
                Record::Entry(e) => Some(e),
                _ => None,
            })
            .collect();
        let milk = entries.first().unwrap();
        assert_eq!((milk.grams, milk.unit.as_str(), milk.meal), (120, "g", 0));
        assert_eq!(milk.nutrients.energy_kj, Some(306)); // 61 kcal × 1.2 × 4.184
        assert_eq!(milk.nutrients.protein_mg, Some(3840));
        assert_eq!(
            milk.nutrients.sodium_mg,
            Some(53),
            "an old Open Food Facts row: grams"
        );
        assert_eq!(milk.food, "off:9300633");
        let biscuit = entries.get(1).unwrap();
        assert_eq!((biscuit.grams, biscuit.amount, biscuit.meal), (30, 2000, 3));
        assert_eq!(biscuit.nutrients.sodium_mg, Some(90));
        let kinds: Vec<(&str, Effort)> = got
            .records
            .iter()
            .filter_map(|r| match r {
                Record::Workout(w) => Some((w.kind.as_str(), w.effort)),
                _ => None,
            })
            .collect();
        assert_eq!(kinds, [("run", Effort::Hard), ("yoga", Effort::Easy)]);

        // the CSV bundle: the same rows, flat, with a decimal comma
        let csv = "id,date_time,type,amount,unit,meal_name,meal_source,kcal_per_100g\nx,2026-12-14T08:15:00.000,lunch,\"100,5\",g,Toast,custom,250\n";
        let act = "id,date,duration,burned_kcal,activity_code,specific_activity,description,mets,type\nw,2026-12-14T06:40:00.000,32,150,17200,\"Walking, brisk\",,4.8,sport\n";
        let got = opennutritracker(
            &[
                ("user_intake.csv".into(), csv.into()),
                ("user_activity.csv".into(), act.into()),
            ],
            &mel(),
        );
        assert_eq!(got.skipped, 0);
        let Some(Record::Entry(toast)) = got.records.first() else {
            panic!()
        };
        assert_eq!(
            (toast.grams, toast.meal, toast.nutrients.energy_kj),
            (101, 1, Some(1051))
        );
        let Some(Record::Workout(walk)) = got.records.get(1) else {
            panic!()
        };
        assert_eq!(
            (walk.kind.as_str(), walk.duration_s, walk.energy_kj),
            ("walk", 1920, Some(628))
        );
        assert!(opennutritracker(&[], &mel()).records.is_empty());
    }

    #[test]
    fn broken_xml_never_crashes() {
        let got = apple("<HealthData><Record type=".as_bytes(), &mel(), 0);
        assert!(got.records.is_empty());
    }
}
