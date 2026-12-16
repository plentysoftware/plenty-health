//! Plenty Health's app logic, with no screens: what the Slint app (`crates/app`) and the shell's hooks (reminders'
//! buttons, background sync and Health Connect reads, the widgets and the Add water tile) use.
//!
//! - [`phone::Phone`]: everything the logic asks of the phone (the shell on Android, a fake in tests).
//! - [`keep`]: what's kept, in Plenty Core's store (collections `health` and `cycle`), with the settings file and
//!   the app's own state beside it.
//! - [`snap`]: one read of every record, sorted by kind, for the screens.
//! - [`act`]: the changes people make: drinks, food, workouts, weight, sleep, fasts, cycle days, Undo and the bin.
//! - [`view`]: what each screen shows, as data the app draws (rings, cards, bars, rows, the month grid).
//! - [`forms`]: the short forms (Log a workout, Add weight, Make a food…), as data, and saving them.
//! - [`hc`]: Health Connect: what a phone read becomes `reading` records (synced, answer H1), and what Health writes.
//! - [`notes`]: the channels and the reminders' plan.
//! - [`sync`]: Plenty Connect's round.
//! - [`rekey`]: records made before joining Plenty Connect take this phone's ids when it joins.
//! - [`devices`]: Sync with another device.
//! - [`data`]: Your data and Backups: the Health file, CSV and the imports.
//! - [`widgets`]: the Today, Water and Steps widgets' words.
//! - [`pages`]: Health's own Settings pages.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod act;
pub mod counter;
pub mod data;
pub mod devices;
pub mod forms;
pub mod hc;
pub mod keep;
pub mod notes;
pub mod pages;
pub mod phone;
pub mod rekey;
pub mod report;
pub mod snap;
pub mod sync;
pub mod view;
pub mod widgets;

/// The app colour (handover §3): green-teal.
pub const BAR: u32 = 0x0F7A6C;
/// The accent: coral.
pub const ACCENT: u32 = 0xFF8A65;
/// The app's key (Plenty Connect, backups, the Keystore key).
pub const APP: &str = health::APP_KEY;
/// The app's ID.
pub const APP_ID: &str = health::APP_ID;
/// The version.
pub const VERSION: &str = "0.1.0";

/// A word: Health's own, else Plenty Core's.
pub fn w(key: &str) -> String {
    if health::words::has(key) {
        health::words::w(key)
    } else {
        plenty_ui::words::word(key).to_string()
    }
}

/// A word with its blanks filled (`%1$s`…).
pub fn fill(key: &str, args: &[&str]) -> String {
    let mut s = w(key);
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("%{}$s", i + 1), a);
    }
    s
}
