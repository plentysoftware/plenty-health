//! Your data and Backups (handover §7.11, §9.5): the Health file (`.plentyhealth`: every record and the settings
//! that travel), bringing one back (adding only what isn't there; protected settings only turn on), the food diary
//! as CSV (Plenty Core's formula guard), and bringing in from other apps (Apple Health, openScale, plain weights).
//! Daily backups go to the app's own `backups` folder, the newest 7 kept.

use std::io::{Cursor, Read};

use health::model::Record;
use serde_json::{json, Map, Value};

use crate::keep::Kept;
use crate::phone::{tz, Phone};

/// The backup file's name for now ("plenty-health-2026-12-16-0302.plentyhealth").
pub fn backup_name(phone: &dyn Phone) -> String {
    let z = health::day::zoned(phone.now(), &tz(phone));
    format!(
        "plenty-health-{}.{}",
        z.strftime("%Y-%m-%d-%H%M"),
        health::file::EXTENSION
    )
}

/// What marks a record that was in the bin, in a Health file: when it was deleted (ms).
const BINNED_AT: &str = "binnedAt";

/// The Health file: every record (cycle data too, unless `no_cycle`) and the settings that travel. What's in the bin
/// goes too, marked with when it was deleted (Declan, 17 December 2026: every app's backup carries the bin).
pub fn backup(k: &Kept, no_cycle: bool) -> Result<Vec<u8>, String> {
    export(k, true, !no_cycle, true)
}

/// Your data's Choose what to export: a Health file with only what's ticked (your records, cycle data, your
/// settings). Ticking only settings makes a settings file.
pub fn export(
    k: &Kept,
    records_too: bool,
    cycle: bool,
    settings_too: bool,
) -> Result<Vec<u8>, String> {
    if !records_too && !cycle && !settings_too {
        return Err(crate::w("hl_export_nothing"));
    }
    let mut records: Vec<(String, Value)> = Vec::new();
    for c in [health::COLLECTION, health::CYCLE] {
        if (c == health::CYCLE && !cycle) || (c == health::COLLECTION && !records_too) {
            continue;
        }
        for s in k.store.list(c).unwrap_or_default() {
            if !s.deleted {
                records.push((s.id, s.data));
            }
        }
        for s in k.store.bin(c).unwrap_or_default() {
            let mut data = s.data;
            if let Value::Object(m) = &mut data {
                m.insert(BINNED_AT.into(), json!(s.deleted_at.unwrap_or(0)));
            }
            records.push((s.id, data));
        }
    }
    let mut settings = Map::new();
    settings.insert("kind".into(), json!("settings"));
    for (key, v) in &k.settings.0 {
        if !health::settings::phone_only(key) || health::settings::protected(key) {
            settings.insert(key.clone(), v.clone());
        }
    }
    if settings_too {
        records.push(("settings".into(), Value::Object(settings)));
    }
    health::file::write(&records, crate::VERSION).map_err(|e| e.0)
}

/// Brings a Health file back: records that aren't here are added; settings are taken in (a protected one only
/// turns on; this phone's own stay). Gives how many records were added.
pub fn restore(k: &mut Kept, phone: &dyn Phone, bytes: &[u8]) -> Result<usize, String> {
    let rows = health::file::read(bytes).map_err(|e| e.0)?;
    let mut added = 0;
    for (id, v) in rows {
        if v.get("kind").and_then(Value::as_str) == Some("settings") {
            if let Value::Object(m) = v {
                for (key, incoming) in m {
                    if key == "kind" || health::settings::default(&key).is_none() {
                        continue;
                    }
                    let now = k.settings.get(&key);
                    k.settings
                        .put(&key, health::settings::merge(&key, &now, &incoming));
                }
            }
            continue;
        }
        // anything here already (in the bin too) is left as it is
        let here = [health::COLLECTION, health::CYCLE]
            .iter()
            .any(|c| k.store.get(c, &id).ok().flatten().is_some());
        if id.is_empty() || id.len() > 160 || here {
            continue;
        }
        // the bin's go back to the bin with the day they were deleted; what has waited 30 days stays out
        let mut v = v;
        let binned_at = match &mut v {
            Value::Object(m) => m.remove(BINNED_AT).and_then(|b| b.as_i64()),
            _ => None,
        };
        if binned_at.is_some_and(|at| phone.now() - at >= 30 * 86_400_000) {
            continue;
        }
        let Ok(r) = Record::from_value(v) else {
            continue;
        };
        if k.put(&id, &r, phone.now()).is_ok() {
            added += 1;
            if let Some(at) = binned_at {
                let _ = k.store.delete(r.collection(), &id, at);
            }
        }
    }
    let _ = k.save();
    crate::act::changed(k, phone);
    Ok(added)
}

/// Whether a daily backup is due (the last over 24 hours ago).
pub fn backup_due(last: i64, now: i64) -> bool {
    now - last >= health::DAY
}

/// Writes a daily backup into `dir`, keeping the newest 7.
pub fn daily_backup(k: &Kept, phone: &dyn Phone, dir: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let bytes = backup(k, false)?;
    std::fs::write(dir.join(backup_name(phone)), bytes).map_err(|e| e.to_string())?;
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with("plenty-health-"))
        .collect();
    names.sort();
    while names.len() > 7 {
        let old = names.remove(0);
        let _ = std::fs::remove_file(dir.join(old));
    }
    Ok(())
}

/// The food diary as CSV: date, time, meal, food, brand, amount, grams, energy (kJ), protein, carbohydrate, fat (g).
pub fn food_csv(k: &Kept, phone: &dyn Phone) -> Result<Vec<u8>, String> {
    let zone = tz(phone);
    let meals = k.settings.meals();
    let me = k.me();
    let snap = crate::snap::Snap::read(k, &me);
    let g = |mg: Option<i64>| health::units::grams_text(mg);
    let rows: Vec<Vec<String>> = snap
        .entries
        .iter()
        .map(|(_, e)| {
            let z = health::day::zoned(e.time, &zone);
            vec![
                z.date().to_string(),
                crate::view::clock(e.time, &zone),
                meals.get(usize::from(e.meal)).cloned().unwrap_or_default(),
                e.name.clone(),
                e.brand.clone(),
                crate::view::entry_amount(e),
                e.grams.to_string(),
                e.nutrients
                    .energy_kj
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
                g(e.nutrients.protein_mg),
                g(e.nutrients.carb_mg),
                g(e.nutrients.fat_mg),
            ]
        })
        .collect();
    health::file::csv(
        &[
            "Date",
            "Time",
            "Meal",
            "Food",
            "Brand",
            "Amount",
            "Grams",
            "Energy (kJ)",
            "Protein (g)",
            "Carbohydrate (g)",
            "Fat (g)",
        ],
        &rows,
    )
    .map_err(|e| e.0)
}

/// Bringing in from another app: `apple` (export.zip or export.xml), `ont` (OpenNutriTracker's export .zip),
/// `openscale` or `weights` (CSV). Gives how
/// many weights and meals (and other records) were added.
pub fn bring_in(
    k: &mut Kept,
    phone: &dyn Phone,
    what: &str,
    bytes: &[u8],
) -> Result<(usize, usize, usize), String> {
    let zone = tz(phone);
    let brought = match what {
        "apple" => {
            if bytes.starts_with(b"PK") {
                let mut zip =
                    zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
                let name = zip
                    .file_names()
                    .find(|n| n.ends_with("export.xml"))
                    .map(str::to_string)
                    .ok_or_else(|| crate::w("hl_not_apple"))?;
                let f = zip.by_name(&name).map_err(|e| e.to_string())?;
                let reader = std::io::BufReader::new(f.take(health::limits::IMPORT_BYTES));
                health::import::apple(reader, &zone, k.settings.day_start())
            } else {
                health::import::apple(Cursor::new(bytes), &zone, k.settings.day_start())
            }
        }
        "ont" => {
            let mut zip =
                zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| crate::w("hl_not_ont"))?;
            let mut files = Vec::new();
            for i in 0..zip.len() {
                let Ok(f) = zip.by_index(i) else { continue };
                let name = f.name().to_string();
                let wanted = [
                    "user_intake.json",
                    "user_activity.json",
                    "user_intake.csv",
                    "user_activity.csv",
                ];
                if !wanted.iter().any(|w| name.rsplit('/').next() == Some(*w)) {
                    continue;
                }
                let mut text = String::new();
                if f.take(health::limits::IMPORT_BYTES)
                    .read_to_string(&mut text)
                    .is_ok()
                {
                    files.push((name, text));
                }
            }
            if files.is_empty() {
                return Err(crate::w("hl_not_ont"));
            }
            health::import::opennutritracker(&files, &zone)
        }
        "openscale" => health::import::openscale_csv(&String::from_utf8_lossy(bytes), &zone),
        _ => health::import::weights_csv(&String::from_utf8_lossy(bytes), &zone),
    };
    let (mut weights, mut meals, mut other) = (0, 0, 0);
    let me = k.me();
    let snap = crate::snap::Snap::read(k, &me);
    for r in brought.records {
        // the same weight at the same moment isn't added twice; nor the same food or workout
        let there = match &r {
            Record::Weight(wt) => snap
                .weights
                .iter()
                .any(|(_, x)| x.time == wt.time && x.weight_g == wt.weight_g),
            Record::Entry(e) => snap
                .entries
                .iter()
                .any(|(_, x)| x.time == e.time && x.name == e.name && x.grams == e.grams),
            Record::Workout(wk) => snap
                .workouts
                .iter()
                .any(|(_, x)| x.start == wk.start && x.kind == wk.kind),
            _ => false,
        };
        if there {
            continue;
        }
        let id = match &r {
            Record::CycleDay(c) => health::model::ids::cycle_day(&me, &c.date),
            Record::Reading(x) => health::model::ids::reading("import", &x.what, &x.source, &x.day),
            _ => crate::act::new_id(k, phone, r.kind()),
        };
        if k.record(&id).is_some() && !matches!(r, Record::Reading(_)) {
            continue;
        }
        if k.put(&id, &r, phone.now()).is_ok() {
            match r {
                Record::Weight(_) => weights += 1,
                Record::Entry(_) => meals += 1,
                _ => other += 1,
            }
        }
    }
    crate::act::changed(k, phone);
    Ok((weights, meals, other))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::act::tests::{Fake, NOW};

    #[test]
    fn a_backup_comes_back_and_protected_settings_only_turn_on() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        crate::act::first_drink(&mut k, &phone).unwrap();
        k.settings.put("goal.steps", json!(12_000));
        k.settings.put("cycle.phone_only", json!(true));
        let file = backup(&k, false).unwrap();
        let dir2 = tempfile::tempdir().unwrap();
        let phone2 = Fake::new(dir2.path(), NOW);
        let mut k2 = Kept::open(dir2.path()).unwrap();
        assert_eq!(restore(&mut k2, &phone2, &file).unwrap(), 1);
        assert_eq!(k2.settings.goal("goal.steps", false), 12_000);
        assert!(k2.settings.bool("cycle.phone_only"));
        assert_eq!(
            restore(&mut k2, &phone2, &file).unwrap(),
            0,
            "nothing twice"
        );
        assert!(backup_name(&phone).ends_with(".plentyhealth"));
    }

    #[test]
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        let (kept, _) = crate::act::first_drink(&mut k, &phone).unwrap();
        let (gone, _) = crate::act::first_drink(&mut k, &phone).unwrap();
        assert_ne!(kept, gone);
        crate::act::delete(&mut k, &phone, &gone);
        let file = backup(&k, false).unwrap();
        let dir2 = tempfile::tempdir().unwrap();
        let phone2 = Fake::new(dir2.path(), NOW);
        let mut k2 = Kept::open(dir2.path()).unwrap();
        assert_eq!(
            restore(&mut k2, &phone2, &file).unwrap(),
            2,
            "the bin's too"
        );
        assert!(k2.record(&kept).is_some());
        assert!(k2.record(&gone).is_none(), "not back in the diary");
        let bin = k2.store.bin(health::COLLECTION).unwrap();
        assert_eq!(bin.len(), 1, "back in the bin");
        assert_eq!(bin[0].id, gone);
        assert_eq!(bin[0].deleted_at, Some(NOW));
        assert!(!bin[0].data.as_object().unwrap().contains_key("binnedAt"));
        // a record in the bin here isn't brought back out of it
        assert_eq!(restore(&mut k2, &phone2, &file).unwrap(), 0);
        assert!(k2.record(&gone).is_none());
        // 30 days on, what was in the bin stays out
        let dir3 = tempfile::tempdir().unwrap();
        let phone3 = Fake::new(dir3.path(), NOW + 30 * 86_400_000);
        let mut k3 = Kept::open(dir3.path()).unwrap();
        assert_eq!(restore(&mut k3, &phone3, &file).unwrap(), 1);
    }

    #[test]
    fn opennutritracker_comes_in_once() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("user_intake.json", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(br#"[{"id":"a","unit":"g","amount":50,"type":"lunch","dateTime":"2026-12-01T12:00:00.000","meal":{"name":"Rice","source":"custom","nutriments":{"energyKcal100":130}}}]"#)
            .unwrap();
        let file = zip.finish().unwrap().into_inner();
        assert_eq!(bring_in(&mut k, &phone, "ont", &file).unwrap(), (0, 1, 0));
        assert_eq!(bring_in(&mut k, &phone, "ont", &file).unwrap(), (0, 0, 0));
        assert!(bring_in(&mut k, &phone, "ont", b"not a zip").is_err());
    }

    #[test]
    fn weights_come_in_once() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        let csv = b"date,weight\n2026-12-01,82.4\n2026-12-02,82.1\n";
        assert_eq!(bring_in(&mut k, &phone, "weights", csv).unwrap().0, 2);
        assert_eq!(bring_in(&mut k, &phone, "weights", csv).unwrap().0, 0);
        assert!(!food_csv(&k, &phone).unwrap().is_empty());
    }
}
