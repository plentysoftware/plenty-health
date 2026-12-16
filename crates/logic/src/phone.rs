//! What Health's logic asks of the phone. On Android the app answers through Plenty Core's shell; in tests a fake
//! answers. Everything has a harmless default.

use std::path::PathBuf;

/// A notification (Plenty Core's `notify::Notice` on the phone).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Notice {
    /// The app's own number for it: showing the same number again replaces it.
    pub id: i32,
    /// Its channel.
    pub channel: String,
    /// Its title.
    pub title: String,
    /// Its words.
    pub text: String,
    /// Up to three buttons: (id, words).
    pub actions: Vec<(String, String)>,
    /// The place a tap opens.
    pub open: String,
}

/// One reminder at a time (Plenty Core's `remind::Reminder`): the whole plan is handed over at once.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Planned {
    /// Its id (`water`, `bedtime`, `fast`, `cycle_due`, `cycle_pill`, `cycle_log`).
    pub id: String,
    /// When (ms).
    pub at: i64,
    /// The notification's number.
    pub note: i32,
    /// The channel.
    pub channel: String,
    /// The title.
    pub title: String,
    /// The words.
    pub text: String,
    /// The place a tap opens.
    pub open: String,
    /// Buttons: (id, words).
    pub buttons: Vec<(String, String)>,
}

/// One of Health's own records to write to Health Connect (Plenty Core's `hconnect::Write`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HcWrite {
    /// `hydration`, `weight` or `exercise`.
    pub kind: String,
    /// Health's record id (Health Connect's client record id).
    pub client: String,
    /// Grows with each change.
    pub version: i64,
    /// Start (ms).
    pub start: i64,
    /// End (ms).
    pub end: i64,
    /// Water mL, weight g.
    pub value: i64,
    /// A workout's type (`walk`…).
    pub what: String,
    /// A workout's title.
    pub title: String,
}

/// The phone, as Health's logic sees it.
pub trait Phone {
    /// Now, in ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone (an IANA name).
    fn zone(&self) -> String;
    /// A random number for new ids.
    fn seed(&self) -> u64;
    /// Where the app keeps its store, settings and backups.
    fn data_dir(&self) -> Option<PathBuf>;
    /// Shows a notification.
    fn show(&self, _notice: &Notice) {}
    /// Takes a notification away.
    fn hide(&self, _id: i32) {}
    /// Hands over the whole plan of reminders.
    fn plan(&self, _reminders: &[Planned]) {}
    /// Runs a background job soon (`sync` a few seconds after a change).
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs a background job every `minutes` (0 stops it).
    fn every(&self, _job: &str, _minutes: i64) {}
    /// Draws the widgets again.
    fn widgets_changed(&self) {}
    /// Writes Health's own records to Health Connect (when allowed).
    fn hc_write(&self, _records: &[HcWrite]) {}
    /// Takes one of Health's own records out of Health Connect.
    fn hc_delete(&self, _kind: &str, _client: &str) {}
    /// This phone's device id (Plenty Connect's, else the app's own).
    fn device(&self) -> String {
        String::new()
    }
    /// This phone's name ("Declan's Pixel").
    fn device_name(&self) -> String {
        String::new()
    }
    /// A line in the phone's log: ids and counts only.
    fn log(&self, _line: &str) {}
}

/// The phone's time zone, as jiff knows it (UTC when the name isn't known).
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC)
}

/// The background jobs.
pub mod jobs {
    /// Plenty Connect's sync.
    pub const SYNC: &str = "sync";
    /// Reading Health Connect (every 30 minutes when allowed, handover §8.13).
    pub const READ: &str = "hc_read";
    /// Reading this phone's own step counter (every 30 minutes on Android 8 to 13 while Count steps on this phone is
    /// on).
    pub const STEPS: &str = "steps";
}
