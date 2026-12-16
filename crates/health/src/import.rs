//! Bringing in from other apps (handover §9.5). Every row is checked, nothing crashes, and the app adds only what
//! isn't there already (same time and value, checked by the logic against what's kept). Here:
//!
//! - a plain weight CSV (date, weight in kg);
//! - openScale's CSV (`dateTime`, `weight`, `fat`, `waist`);
//! - Apple Health's `export.xml`, **streamed** (an export can be gigabytes): weight, body fat, water, food energy,
//!   sleep, workouts, steps (as a `reading` from `apple`, hourly) and menstrual flow (kept only while Cycle is on).
//!
//! Samsung Health's CSV and OpenNutriTracker's export are held for part B (docs/STATUS.md).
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
    fn broken_xml_never_crashes() {
        let got = apple("<HealthData><Record type=".as_bytes(), &mel(), 0);
        assert!(got.records.is_empty());
    }
}
