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

/// One round with the server: what was sent and fetched, or the problem in plain words.
pub fn round(client: &Client, k: &mut Kept, phone: &dyn Phone) -> Result<(usize, usize), String> {
    let _ = client.hello();
    let dir = k.dir().to_path_buf();
    let source = Source {
        store: &k.store,
        cycle_here: k.settings.bool("cycle.phone_only"),
    };
    let report = match Engine::new(client, &source).sync() {
        Ok(r) => r,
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
