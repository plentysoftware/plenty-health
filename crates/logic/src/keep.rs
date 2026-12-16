//! What Health keeps on the phone: its records in Plenty Core's store (collections `health` and `cycle`), the
//! settings file (`health-settings.json`, the keys of handover §7) and the app's own state (`health-app.json`: first
//! open done, this phone's own person id when it isn't joined, the shared settings, the last Health Connect read).
//! Every read is fresh from the store, so a sync or another thread's change is always seen.

use std::path::{Path, PathBuf};

use health::model::Record;
use health::{COLLECTION, CYCLE};
use plenty_store::Store;
use serde_json::{json, Map, Value};

/// Health's settings: the keys of `health::settings`, each with its default when it isn't set.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Settings(pub Map<String, Value>);

impl Settings {
    /// From the settings file (an empty one when it can't be read).
    pub fn read(text: &str) -> Settings {
        Settings(
            serde_json::from_str::<Value>(text)
                .ok()
                .and_then(|v| v.as_object().cloned())
                .unwrap_or_default(),
        )
    }

    /// The settings file's words.
    pub fn to_json(&self) -> String {
        Value::Object(self.0.clone()).to_string()
    }

    /// A key's value (its default when it isn't set; null for a key Health doesn't have).
    pub fn get(&self, key: &str) -> Value {
        self.0
            .get(key)
            .cloned()
            .or_else(|| health::settings::default(key))
            .unwrap_or(Value::Null)
    }

    /// On or off.
    pub fn bool(&self, key: &str) -> bool {
        self.get(key).as_bool().unwrap_or(false)
    }

    /// A whole number (none when not set).
    pub fn int(&self, key: &str) -> Option<i64> {
        self.get(key).as_i64()
    }

    /// Words.
    pub fn text(&self, key: &str) -> String {
        self.get(key).as_str().unwrap_or("").to_string()
    }

    /// A list of words.
    pub fn list(&self, key: &str) -> Vec<String> {
        self.get(key)
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Sets a key (null takes it back to its default).
    pub fn put(&mut self, key: &str, v: Value) {
        if v.is_null() {
            self.0.remove(key);
        } else {
            self.0.insert(key.to_string(), v);
        }
    }

    /// A goal for today (weekend goals on Saturday and Sunday when they're on).
    pub fn goal(&self, key: &str, weekend: bool) -> i64 {
        health::settings::goal_for(&|k| self.get(k), key, weekend)
    }

    /// The day starts at (minutes after midnight).
    pub fn day_start(&self) -> i32 {
        health::day::clamp_start(self.int("day.start_min").unwrap_or(0) as i32)
    }

    /// The meals' names (1 to 6).
    pub fn meals(&self) -> Vec<String> {
        let mut m = self.list("food.meals");
        m.truncate(6);
        if m.is_empty() {
            m.push(crate::w("hl_snacks"));
        }
        m
    }
}

/// The app's own state, kept beside the store.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    /// First open is done.
    pub welcomed: bool,
    /// This phone's own person id (before joining Plenty Connect).
    pub me: String,
    /// This phone's own device id (before joining).
    pub device: String,
    /// The last record number made here.
    pub n: u64,
    /// Plenty Core's shared settings and App lock.
    pub shared: Map<String, Value>,
    /// The folder backups also go to (Android's address for it).
    pub backup_tree: String,
    /// When Health Connect was last read here (ms), and the problem then.
    pub hc_last: i64,
    /// The problem at the last read ("" for none).
    pub hc_problem: String,
    /// The sources Health Connect gave, in the order found (for the priority lists).
    pub sources: Vec<String>,
    /// Goal reached notifications already shown: the day's key.
    pub goal_told: String,
    /// This phone's step counter at its last reading (Android 8 to 13), never sent anywhere.
    pub counter: Option<health::steps::Counter>,
}

impl State {
    fn read(v: &Value) -> State {
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        State {
            welcomed: v.get("welcomed").and_then(Value::as_bool).unwrap_or(false),
            me: s("me"),
            device: s("device"),
            n: v.get("n").and_then(Value::as_u64).unwrap_or(0),
            shared: v
                .get("shared")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default(),
            backup_tree: s("backupTree"),
            hc_last: v.get("hcLast").and_then(Value::as_i64).unwrap_or(0),
            hc_problem: s("hcProblem"),
            sources: v
                .get("sources")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default(),
            goal_told: s("goalTold"),
            counter: v.get("counter").and_then(|c| {
                Some(health::steps::Counter {
                    count: c.get("count")?.as_i64()?,
                    boot: c.get("boot")?.as_i64()?,
                    at: c.get("at")?.as_i64()?,
                })
            }),
        }
    }

    fn to_value(&self) -> Value {
        json!({
            "welcomed": self.welcomed,
            "me": self.me,
            "device": self.device,
            "n": self.n,
            "shared": self.shared,
            "backupTree": self.backup_tree,
            "hcLast": self.hc_last,
            "hcProblem": self.hc_problem,
            "sources": self.sources,
            "goalTold": self.goal_told,
            "counter": self.counter.map(|c| json!({"count": c.count, "boot": c.boot, "at": c.at})),
        })
    }
}

/// Plenty Connect's last round, kept beside the store.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SyncInfo {
    /// The last good round (ms).
    pub last: i64,
    /// The last problem, in words.
    pub problem: String,
    /// How often it runs (minutes).
    pub minutes: i64,
}

impl SyncInfo {
    /// Reads it.
    pub fn read(dir: &Path) -> SyncInfo {
        let v: Value = std::fs::read_to_string(dir.join("health-sync.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or(Value::Null);
        SyncInfo {
            last: v.get("last").and_then(Value::as_i64).unwrap_or(0),
            problem: v
                .get("problem")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            minutes: v.get("minutes").and_then(Value::as_i64).unwrap_or(0),
        }
    }

    /// Changes it.
    pub fn change(dir: &Path, f: impl FnOnce(&mut SyncInfo)) {
        let mut i = SyncInfo::read(dir);
        f(&mut i);
        let v = json!({"last": i.last, "problem": i.problem, "minutes": i.minutes});
        let _ = std::fs::write(dir.join("health-sync.json"), v.to_string());
    }
}

/// Everything kept.
pub struct Kept {
    /// The store.
    pub store: Store,
    /// Health's settings.
    pub settings: Settings,
    /// The app's own state.
    pub state: State,
    dir: PathBuf,
}

/// Something that couldn't be kept, in words for the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem(pub String);

impl Kept {
    /// The app's folder.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Opens what's kept in `dir` (made when missing).
    pub fn open(dir: &Path) -> Result<Kept, Problem> {
        std::fs::create_dir_all(dir).map_err(|e| Problem(e.to_string()))?;
        let store = Store::open(&dir.join("store")).map_err(|e| Problem(e.to_string()))?;
        let settings = std::fs::read_to_string(dir.join("health-settings.json"))
            .map(|t| Settings::read(&t))
            .unwrap_or_default();
        let state = std::fs::read_to_string(dir.join("health-app.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .map(|v| State::read(&v))
            .unwrap_or_default();
        Ok(Kept {
            store,
            settings,
            state,
            dir: dir.to_path_buf(),
        })
    }

    /// Writes the settings and the state.
    pub fn save(&self) -> Result<(), Problem> {
        write_whole(
            &self.dir.join("health-settings.json"),
            &self.settings.to_json(),
        )?;
        write_whole(
            &self.dir.join("health-app.json"),
            &self.state.to_value().to_string(),
        )
    }

    /// Every record not in the bin, with its id, from both collections.
    pub fn records(&self) -> Vec<(String, Record)> {
        let mut v = Vec::new();
        for c in [COLLECTION, CYCLE] {
            for s in self.store.list(c).unwrap_or_default() {
                if s.deleted {
                    continue;
                }
                if let Ok(r) = Record::from_value(s.data) {
                    v.push((s.id, r));
                }
            }
        }
        v
    }

    /// One record.
    pub fn record(&self, id: &str) -> Option<Record> {
        for c in [COLLECTION, CYCLE] {
            if let Some(s) = self.store.get(c, id).ok().flatten() {
                if s.deleted {
                    return None;
                }
                return Record::from_value(s.data).ok();
            }
        }
        None
    }

    /// Keeps a record in its own collection.
    pub fn put(&self, id: &str, r: &Record, now: i64) -> Result<(), Problem> {
        self.store
            .put(r.collection(), id, r.to_value(), now)
            .map_err(|e| Problem(e.to_string()))
    }

    /// The collection a kept record is in.
    pub fn collection_of(&self, id: &str) -> &'static str {
        if self.store.get(CYCLE, id).ok().flatten().is_some() {
            CYCLE
        } else {
            COLLECTION
        }
    }

    /// Food and workout energy as Format says (`plenty_format_energy`: `cal` for Calories, else kilojoules). The
    /// screens also follow the region when nothing is chosen; this is for the widgets and notifications.
    pub fn energy(&self) -> health::units::Energy {
        match self
            .state
            .shared
            .get("plenty_format_energy")
            .and_then(Value::as_str)
        {
            Some("cal") => health::units::Energy::Cal,
            _ => health::units::Energy::Kj,
        }
    }

    /// The person on this phone (Plenty Connect's id once joined, else this phone's own).
    pub fn me(&self) -> String {
        self.state.me.clone()
    }

    /// What's in the bin: (id, record, when it went in).
    pub fn bin(&self) -> Vec<(String, Record, i64)> {
        let mut v = Vec::new();
        for c in [COLLECTION, CYCLE] {
            for s in self.store.bin(c).unwrap_or_default() {
                if let Ok(r) = Record::from_value(s.data) {
                    if !matches!(r, Record::Reading(_) | Record::Other(_)) {
                        v.push((s.id, r, s.deleted_at.unwrap_or(0)));
                    }
                }
            }
        }
        v.sort_by_key(|a| std::cmp::Reverse(a.2));
        v
    }
}

fn write_whole(path: &Path, text: &str) -> Result<(), Problem> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text).map_err(|e| Problem(e.to_string()))?;
    std::fs::rename(&tmp, path).map_err(|e| Problem(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use health::model::{CycleDay, Water};

    #[test]
    fn records_round_trip_through_both_collections() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::open(dir.path()).unwrap();
        let w = Water {
            time: 5,
            ml: 250,
            drink: "Glass".into(),
            ..Water::default()
        };
        k.put("d.water.1", &Record::Water(w), 1).unwrap();
        let c = CycleDay {
            date: "2026-12-01".into(),
            flow: Some("medium".into()),
            ..CycleDay::default()
        };
        k.put("p.day.2026-12-01", &Record::CycleDay(c), 1).unwrap();
        assert_eq!(k.records().len(), 2);
        assert_eq!(k.collection_of("p.day.2026-12-01"), CYCLE);
        assert_eq!(k.collection_of("d.water.1"), COLLECTION);
        assert!(matches!(k.record("d.water.1"), Some(Record::Water(_))));
        let mut k2 = k;
        k2.state.welcomed = true;
        k2.settings.put("goal.steps", json!(9000));
        k2.save().unwrap();
        drop(k2);
        let back = Kept::open(dir.path()).unwrap();
        assert!(back.state.welcomed);
        assert_eq!(back.settings.goal("goal.steps", false), 9000);
        assert_eq!(back.settings.goal("goal.water_ml", false), 2500);
        assert_eq!(back.settings.meals().len(), 4);
    }
}
