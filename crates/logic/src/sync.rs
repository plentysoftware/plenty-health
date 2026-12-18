//! Plenty Connect (handover §9.4, with answer H1): one round of push and pull for `health` and `cycle` (both
//! private-only on the server) through Plenty Core's engine, a sync 5 seconds after each change and when the app
//! comes to the front. `cycle` stays on the phone while "Keep cycle data on this phone only" is on.

use std::io::Read;

use plenty_model::record::{Change, Record as SyncRecord};
use plenty_model::source::{FileHash, Pending, SourceError, SyncSource};
use plenty_store::Store;
use plenty_sync::{Client, Engine};

use crate::keep::Kept;
use crate::phone::Phone;

/// The store, syncing Health's collections (even before anything is kept, so a new phone pulls).
pub struct Source<'a> {
    /// The store.
    pub store: &'a Store,
    /// Cycle data stays on this phone.
    pub cycle_here: bool,
}

impl SyncSource for Source<'_> {
    fn collections(&self) -> Vec<String> {
        let mut v = vec![health::COLLECTION.to_string()];
        if !self.cycle_here {
            v.push(health::CYCLE.to_string());
        }
        v
    }
    fn pending(&self, collection: &str) -> Result<Vec<Pending>, SourceError> {
        self.store.pending(collection)
    }
    fn sent(&self, collection: &str, id: &str, rev: i64, mark: u64) -> Result<(), SourceError> {
        self.store.sent(collection, id, rev, mark)
    }
    fn apply(&self, record: &SyncRecord) -> Result<(), SourceError> {
        self.store.apply(record)
    }
    fn open_file(&self, hash: &FileHash) -> Result<Box<dyn Read + Send>, SourceError> {
        self.store.open_file(hash)
    }
    fn save_file(&self, hash: &FileHash, data: &mut dyn Read) -> Result<(), SourceError> {
        self.store.save_file(hash, data)
    }
    fn stays_here(&self, change: &Change) -> bool {
        self.store.stays_here(change)
    }
}

/// A record's id once the phone has joined, for one made before (Plenty Core's `plenty_store::rekey`): one made by this phone or a paired
/// one (`h<8 hex>.…`, `crate::act::device` before joining) takes the phone's prefix; one kept by person
/// (`p<8 hex>.you`, `.goals`, `.fav.…`, `.day.…`, `.settings`: `crate::act::me` before joining) becomes the person's.
/// Sync with another device pairs a person's own phones, so a paired phone's person records are the same person's.
pub fn joined_id(id: &str, prefix: &str, person: &str) -> Option<String> {
    let (head, rest) = id.split_once('.')?;
    let local = |first: u8| {
        head.len() == 9
            && head.as_bytes().first() == Some(&first)
            && head
                .bytes()
                .skip(1)
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    };
    if local(b'h') {
        Some(format!("{prefix}{id}"))
    } else if local(b'p') && !person.is_empty() {
        Some(format!("{person}.{rest}"))
    } else {
        None
    }
}

/// Records made before joining take this phone's ids, in both collections (Plenty Core's `plenty_store::rekey`).
pub fn own_ids(k: &Kept, prefix: &str, person: &str) -> Result<plenty_store::rekey::Moves, String> {
    own_ids_in(&k.store, prefix, person)
}

fn own_ids_in(
    store: &Store,
    prefix: &str,
    person: &str,
) -> Result<plenty_store::rekey::Moves, String> {
    let mut all = plenty_store::rekey::Moves::new();
    for c in [health::COLLECTION, health::CYCLE] {
        all.extend(plenty_store::rekey::on_join(store, c, prefix, |id, _| {
            joined_id(id, prefix, person)
        })?);
    }
    Ok(all)
}

/// Before the first push to a server: what's there comes down first (a paired phone's records, already sent under
/// its prefix), then the records made before joining take this phone's ids. Nothing is sent until that's done.
fn ready(client: &Client, k: &Kept) -> Result<(), String> {
    let prefix = client.prefix().unwrap_or_default();
    let due = [health::COLLECTION, health::CYCLE]
        .iter()
        .any(|c| plenty_store::rekey::due(&k.store, c, &prefix));
    let source = Source {
        store: &k.store,
        cycle_here: k.settings.bool("cycle.phone_only"),
    };
    let person = client.person_id().unwrap_or_default();
    Engine::new(client, &source)
        .ready_to_push(due, || own_ids_in(&k.store, &prefix, &person).map(|_| ()))
        .map_err(|e| e.message)
}

/// One round with the server: what was sent and fetched, or the problem in plain words.
pub fn round(client: &Client, k: &mut Kept, phone: &dyn Phone) -> Result<(usize, usize), String> {
    let _ = client.hello();
    let dir = k.dir().to_path_buf();
    if let Err(e) = ready(client, k) {
        crate::keep::SyncInfo::change(&dir, |i| i.problem = e.clone());
        return Err(e);
    }
    let source = Source {
        store: &k.store,
        cycle_here: k.settings.bool("cycle.phone_only"),
    };
    // your own things back first after a reinstall or on a new phone (Plenty Core 0.32.0); cycle data only when it
    // syncs at all
    let prefix = client.prefix().unwrap_or_default();
    let colls: Vec<String> = source.collections();
    let colls: Vec<&str> = colls.iter().map(String::as_str).collect();
    let back = plenty_store::StoreRestore::new(&k.store, &prefix, &colls);
    let report = match Engine::new(client, &source).sync_restoring(&back) {
        Ok((r, _)) => r,
        Err(e) => {
            crate::keep::SyncInfo::change(&dir, |i| i.problem = e.message.clone());
            return Err(e.message);
        }
    };
    let now = phone.now();
    crate::keep::SyncInfo::change(&dir, |i| {
        i.last = now;
        i.problem.clear();
    });
    if report.received > 0 {
        crate::act::take_goals(k);
        crate::notes::replan(k, phone);
        phone.widgets_changed();
    }
    phone.log(&format!(
        "sync: sent {} got {}",
        report.sent, report.received
    ));
    Ok((report.sent, report.received))
}

#[cfg(test)]
mod tests {
    use super::*;
    use health::model::Record;
    use health::COLLECTION;

    #[test]
    fn records_made_before_joining_sync_under_the_phones_prefix() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::open(dir.path()).unwrap();
        let read = |s: &str| Record::read(s).unwrap();
        k.put(
            "h1234abcd.food.1",
            &read(r#"{"kind":"food","name":"Weet-Bix","per100":{"energy_kj":1500},"per":"g","servings":[{"name":"biscuit","amount":15}],"favourite":false,"source":"own"}"#),
            1,
        )
        .unwrap();
        k.put(
            "h1234abcd.meal.2",
            &read(r#"{"kind":"meal","name":"Brekky","items":[{"food":"h1234abcd.food.1","amount":30}]}"#),
            1,
        )
        .unwrap();
        k.put(
            "p1234abcd.you",
            &read(r#"{"kind":"you","name":"Sam","sex":"Own words","height_mm":1720}"#),
            1,
        )
        .unwrap();
        let p = "dev_abcdefgh.";
        own_ids(&k, p, "per_aaaaaaaa").unwrap();
        let mut sent: Vec<String> = k
            .store
            .pending(COLLECTION)
            .unwrap()
            .into_iter()
            .map(|x| x.change.id)
            .collect();
        sent.sort();
        assert_eq!(
            sent,
            vec![
                format!("{p}h1234abcd.food.1"),
                format!("{p}h1234abcd.meal.2"),
                "per_aaaaaaaa.you".to_string(),
            ]
        );
        // the meal still finds its food; About you is the person's
        let meal = k
            .store
            .get(COLLECTION, &format!("{p}h1234abcd.meal.2"))
            .unwrap()
            .unwrap();
        assert_eq!(
            meal.data["items"][0]["food"],
            serde_json::json!(format!("{p}h1234abcd.food.1"))
        );
        assert!(k.record("per_aaaaaaaa.you").is_some());
        assert_eq!(joined_id("dev_abcdefgh.food.3", p, "per_aaaaaaaa"), None);
        assert_eq!(joined_id("per_aaaaaaaa.you", p, "per_aaaaaaaa"), None);
    }
}
