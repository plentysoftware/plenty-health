//! Sync with another device (Settings › Other ways to sync): Health's records go between paired phones on the same
//! Wi-Fi through Plenty Core's runner (`plenty_sync::phone::runner`), each under the same id on every phone. A phone
//! joined to Plenty Connect leaves this to Plenty Connect, so nothing goes twice. Cycle data stays on the phone while
//! "Keep cycle data on this phone only" is on.

use std::io::Read;

use plenty_store::Store;
use plenty_sync::phone::core::{FileRef, Records, Store as SyncStore};
use serde_json::{Map, Value};

/// The app's key for pairing.
pub const APP: &str = health::APP_KEY;
/// The background job.
pub const JOB: &str = "other_sync";

/// Health's records as the runner sees them.
pub struct Phones<'a> {
    /// The store.
    pub store: &'a Store,
    /// This phone is joined to Plenty Connect (which keeps the records in step instead).
    pub joined: bool,
    /// Cycle data stays on this phone.
    pub cycle_here: bool,
}

impl SyncStore for Phones<'_> {
    fn records(&self, collection: &str) -> Result<Records, String> {
        Ok(self
            .store
            .list(collection)
            .map_err(|e| e.to_string())?
            .into_iter()
            .filter(|s| !s.deleted)
            .filter_map(|s| s.data.as_object().cloned().map(|m| (s.id, m)))
            .collect())
    }
    fn include(&self, collection: &str, _local: &str, _data: &Map<String, Value>) -> bool {
        !self.joined && !(self.cycle_here && collection == health::CYCLE)
    }
    fn changed_of(&self, _collection: &str, data: &Map<String, Value>) -> Option<i64> {
        plenty_sync::phone::core::changed_field(data)
    }
    fn shared_id_of(
        &self,
        _collection: &str,
        local: &str,
        _data: &Map<String, Value>,
    ) -> Option<String> {
        Some(local.to_string())
    }
    fn write(
        &self,
        collection: &str,
        local: Option<&str>,
        data: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        let Some(id) = local
            .map(str::to_string)
            .or_else(|| data.get("id").and_then(Value::as_str).map(str::to_string))
        else {
            return Ok(None);
        };
        if self.cycle_here && collection == health::CYCLE {
            return Ok(None);
        }
        if health::model::Record::from_value(Value::Object(data.clone())).is_err() {
            return Ok(None);
        }
        self.store
            .put(collection, &id, Value::Object(data.clone()), 0)
            .map_err(|e| e.to_string())?;
        Ok(Some(id))
    }
    fn delete(&self, collection: &str, local: &str) -> Result<(), String> {
        self.store
            .delete(collection, local, 0)
            .map_err(|e| e.to_string())
    }
    fn files(&self, _collection: &str, _data: &Map<String, Value>) -> Vec<FileRef> {
        Vec::new()
    }
    fn open_file(&self, _collection: &str, _file: &FileRef) -> Option<Box<dyn Read>> {
        None
    }
    fn save_file(&self, _collection: &str, _file: &FileRef, _path: &std::path::Path) -> bool {
        false
    }
}

/// When the next background sync with the other device runs (in seconds), from how often it's set to run.
pub fn next_in(now: i64, minutes: i64) -> i64 {
    plenty_sync::phone::runner::delay_to_slot(now, minutes.max(15)) / 1000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_go_out_and_come_in_under_the_same_id() {
        let d = tempfile::tempdir().unwrap();
        let store = Store::open(d.path()).unwrap();
        let p = Phones {
            store: &store,
            joined: false,
            cycle_here: true,
        };
        let mut water = Map::new();
        water.insert("kind".into(), Value::String("water".into()));
        water.insert("time".into(), Value::from(5));
        water.insert("ml".into(), Value::from(250));
        assert_eq!(
            p.write(health::COLLECTION, Some("d.water.1"), &water)
                .unwrap()
                .as_deref(),
            Some("d.water.1")
        );
        let mut day = Map::new();
        day.insert("kind".into(), Value::String("day".into()));
        day.insert("date".into(), Value::String("2026-12-01".into()));
        assert_eq!(
            p.write(health::CYCLE, Some("p.day.2026-12-01"), &day)
                .unwrap(),
            None,
            "cycle stays here"
        );
        let all = p.records(health::COLLECTION).unwrap();
        assert_eq!(all.len(), 1);
        assert!(p.include(health::COLLECTION, "d.water.1", &all[0].1));
        assert!(!p.include(health::CYCLE, "x", &all[0].1));
        let joined = Phones {
            store: &store,
            joined: true,
            cycle_here: false,
        };
        assert!(!joined.include(health::COLLECTION, "d.water.1", &all[0].1));
        assert!(next_in(0, 15) >= 0);
    }
}
