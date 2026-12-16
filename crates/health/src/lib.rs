//! Plenty Health's engine: everything the app knows and works out, without screens or a phone, so it's all tested on
//! a computer. Times are milliseconds since 1970 (UTC); days are worked out in the phone's time zone, handed in.
//! Records hold whole numbers only (kJ, mg, g, mL, mm, seconds). Nothing here gives advice: it records and shows
//! (design handover §1).
//!
//! - [`model`]: the records in `health` and `cycle` (handover §9), unknown fields kept.
//! - [`day`]: days that start at Day starts at (§8.1).
//! - [`units`]: kJ and Cal, rounding for display (§8.2).
//! - [`food`]: nutrients per 100 g, amounts, entry copies, search order (§8.3).
//! - [`steps`]: steps per hour by source priority, distance from steps (§8.4).
//! - [`moving`]: move minutes (§8.5).
//! - [`streak`]: runs, best runs and the month grid (§8.6).
//! - [`energy`]: workout energy from MET (§8.7).
//! - [`water`]: drinks, water and caffeine (§8.8).
//! - [`sleep`]: main sleep and naps (§8.9).
//! - [`fast`]: fasting plans and fasts (§8.10).
//! - [`cycle`]: cycle estimates (§8.11).
//! - [`settings`]: every key, its default, what stays on the phone, what's protected (§7).
//! - [`file`]: the Health file (`.plentyhealth`) and CSV with the formula guard (§9.5).
//! - [`import`]: bringing in from other apps (§9.5).
//! - [`words`]: every word a person sees.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod cycle;
pub mod day;
pub mod energy;
pub mod fast;
pub mod file;
pub mod food;
pub mod import;
pub mod model;
pub mod moving;
pub mod settings;
pub mod sleep;
pub mod steps;
pub mod streak;
pub mod units;
pub mod water;
pub mod words;

/// The collection most of Health's records live in (private-only on Plenty Connect).
pub const COLLECTION: &str = "health";
/// The cycle's own collection (private-only; synced unless "Keep cycle data on this phone only" is on).
pub const CYCLE: &str = "cycle";
/// The app key Plenty Connect sees.
pub const APP_KEY: &str = "health";
/// The app ID on Android.
pub const APP_ID: &str = "org.plentysoftware.health";

/// A minute in milliseconds.
pub const MINUTE: i64 = 60_000;
/// An hour in milliseconds.
pub const HOUR: i64 = 60 * MINUTE;
/// A day in milliseconds (24 hours; calendar days go through [`day`]).
pub const DAY: i64 = 24 * HOUR;

/// The handover's limits (§8.14).
pub mod limits {
    /// Foods logged in one day.
    pub const FOODS_A_DAY: usize = 200;
    /// Drinks in one day.
    pub const DRINKS_A_DAY: usize = 50;
    /// Workouts in one day.
    pub const WORKOUTS_A_DAY: usize = 30;
    /// A text field, in characters.
    pub const TEXT: usize = 200;
    /// Notes, in characters.
    pub const NOTES: usize = 2000;
    /// One file brought in, in bytes.
    pub const IMPORT_BYTES: u64 = 2 * 1024 * 1024 * 1024;
}

/// Cuts text to `most` characters (never in the middle of a character).
pub fn cut(text: &str, most: usize) -> String {
    text.chars().take(most).collect()
}
