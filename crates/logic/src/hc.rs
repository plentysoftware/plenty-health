//! Health Connect (handover §8.13, with Declan's answer H1 of 16 December 2026: "sync everything by default"). What
//! a phone reads becomes `reading` records, one per kind, source app and Health day (hourly sums for steps, distance
//! and floors; sessions for the rest), synced like everything else, so a second phone shows what the first read.
//! Source priority stops anything counting twice. Health's own records (written by Health) are never read back.
//!
//! The shell asks Health Connect and hands each answer here as [`Got`]; this works out the records. A read covers
//! whole days, so each day's record is replaced, never added to.

use std::collections::BTreeMap;

use health::model::{ids, Reading, Record, Session};

use crate::keep::{Kept, Settings};
use crate::phone::{tz, Notice, Phone};
use crate::{fill, w};

/// One record Health Connect gave (Plenty Core's `hconnect::Read`, with its type and stages in Health's words).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Got {
    /// Start (ms).
    pub start: i64,
    /// End (ms).
    pub end: i64,
    /// The value.
    pub value: Option<i64>,
    /// A second value (blood pressure's bottom number).
    pub value2: Option<i64>,
    /// A workout's type (`walk`…), "" for none.
    pub what: String,
    /// The app that wrote it.
    pub source: String,
    /// The writer's own id for it.
    pub client: String,
    /// Sleep stages: (start, end, `deep`/`light`/`rem`/`awake`).
    pub stages: Vec<(i64, i64, String)>,
}

/// The kinds to read (Plenty Core's `hconnect::Kind` keys) from what's turned on in Watches and Health Connect.
pub fn kinds(s: &Settings) -> Vec<&'static str> {
    let mut v = Vec::new();
    if s.bool("hc.read.steps") {
        v.extend(["steps", "distance", "floors"]);
    }
    if s.bool("hc.read.workouts") {
        v.push("exercise");
    }
    if s.bool("hc.read.sleep") {
        v.push("sleep");
    }
    if s.bool("hc.read.heart") {
        v.extend(["heart", "resting_heart"]);
    }
    if s.bool("hc.read.body") {
        v.extend(["weight", "body_fat"]);
    }
    if s.bool("hc.read.vitals") {
        v.extend(["oxygen", "pressure"]);
    }
    if s.bool("hc.read.nutrition") {
        v.extend(["hydration", "nutrition"]);
    }
    v
}

/// The kinds Health writes (asked for with the reading ones).
pub fn writes(s: &Settings) -> Vec<&'static str> {
    let mut v = Vec::new();
    if s.bool("hc.write.nutrition") {
        v.push("hydration");
    }
    if s.bool("hc.write.weight") {
        v.push("weight");
    }
    if s.bool("hc.write.workouts") {
        v.push("exercise");
    }
    v
}

/// Health's word for a kind (`nutrition` is kept as `energy`).
pub fn what_of(kind: &str) -> &str {
    match kind {
        "nutrition" => "energy",
        other => other,
    }
}

fn hourly(what: &str) -> bool {
    matches!(what, "steps" | "distance" | "floors")
}

/// The stretch to read: the last 30 days the first time, then from the day before the last read.
pub fn window(k: &Kept, phone: &dyn Phone) -> (i64, i64) {
    let zone = tz(phone);
    let start = k.settings.day_start();
    let now = phone.now();
    let today = health::day::day_of(now, &zone, start);
    let back = if k.state.hc_last <= 0 {
        30
    } else {
        let last = health::day::day_of(k.state.hc_last, &zone, start);
        health::day::days_between(last, today).clamp(0, 29) + 1
    };
    let first = health::day::add_days(today, -back);
    (health::day::bounds(first, &zone, start).0, now)
}

/// Keeps what Health Connect gave for one kind over `[from, to)`: one record per source and day, replacing the day's
/// old one. Gives how many records were kept.
pub fn take_in(
    k: &mut Kept,
    phone: &dyn Phone,
    kind: &str,
    got: &[Got],
    from: i64,
    to: i64,
) -> usize {
    let zone = tz(phone);
    let start = k.settings.day_start();
    let what = what_of(kind).to_string();
    let device = crate::act::device(k, phone);
    let device_name = phone.device_name();
    let mut days: BTreeMap<(String, String), Reading> = BTreeMap::new();
    for g in got {
        if g.source.starts_with(crate::APP_ID) || g.start < from || g.start >= to {
            continue;
        }
        let day = health::day::day_of(g.start, &zone, start);
        let key = health::day::key(day);
        let r = days
            .entry((g.source.clone(), key.clone()))
            .or_insert_with(|| Reading {
                what: what.clone(),
                source: g.source.clone(),
                source_name: crate::view::source_name(&g.source),
                device: device.clone(),
                device_name: device_name.clone(),
                day: key.clone(),
                ..Reading::default()
            });
        if hourly(&what) {
            let (a, _) = health::day::bounds(day, &zone, start);
            let hour = ((g.start - a) / health::HOUR).clamp(0, 24) as usize;
            if r.hours.len() < 24 {
                r.hours.resize(24, None);
            }
            if let Some(slot) = r.hours.get_mut(hour.min(23)) {
                *slot = Some(slot.unwrap_or(0) + g.value.unwrap_or(0));
            }
        } else {
            r.sessions.push(Session {
                start: g.start,
                end: g.end,
                value: g.value,
                value2: g.value2,
                what: g.what.clone(),
                stages: g.stages.clone(),
            });
        }
    }
    // heart rate comes as many samples: one a minute or more is kept as an hour's average
    if what == "heart" {
        for r in days.values_mut() {
            let mut hours: BTreeMap<i64, (i64, i64)> = BTreeMap::new();
            for s in &r.sessions {
                if let Some(v) = s.value {
                    let e = hours.entry(s.start / health::HOUR).or_insert((0, 0));
                    e.0 += v;
                    e.1 += 1;
                }
            }
            r.sessions = hours
                .into_iter()
                .map(|(h, (sum, n))| Session {
                    start: h * health::HOUR,
                    end: (h + 1) * health::HOUR,
                    value: Some(sum / n.max(1)),
                    ..Session::default()
                })
                .collect();
        }
    }
    // the days read: each source's old record for them goes (a day with nothing now has nothing)
    let read_days: Vec<String> = {
        let mut d = health::day::day_of(from, &zone, start);
        let last = health::day::day_of(to.max(from), &zone, start);
        let mut v = Vec::new();
        while d <= last && v.len() < 400 {
            v.push(health::day::key(d));
            d = health::day::add_days(d, 1);
        }
        v
    };
    let prefix = format!("{device}.r.{what}.");
    for s in k.store.list(health::COLLECTION).unwrap_or_default() {
        if s.deleted || !s.id.starts_with(&prefix) {
            continue;
        }
        let day = s.id.rsplit('.').next().unwrap_or("").to_string();
        let still = days
            .keys()
            .any(|(src, d)| *d == day && s.id == ids::reading(&device, &what, src, d));
        if read_days.contains(&day) && !still {
            let _ = k.store.forget(health::COLLECTION, &s.id);
        }
    }
    let mut n = 0;
    for ((source, day), r) in days {
        if !k.state.sources.contains(&source) {
            k.state.sources.push(source.clone());
        }
        let id = ids::reading(&device, &what, &source, &day);
        let same = matches!(k.record(&id), Some(Record::Reading(old)) if old == r);
        if !same && k.put(&id, &Record::Reading(r), phone.now()).is_ok() {
            n += 1;
        }
    }
    let _ = k.save();
    n
}

/// A read's problem in plain words: Health Connect's own error names (a raw "SecurityException" was shown at every
/// start) become what to do about them.
pub fn problem_words(p: &str) -> String {
    if p.contains("Security") || p.contains("ermission") {
        w("hl_hc_not_allowed")
    } else if p.contains("RemoteException") || p.contains("IllegalState") || p.contains("Exception")
    {
        w("hl_hc_failed")
    } else {
        p.to_string()
    }
}

/// After a read: the time it ended, any problem, and the goal reached notification (once a day, when it's on).
pub fn done(k: &mut Kept, phone: &dyn Phone, problem: Option<&str>) {
    match problem {
        Some(p) => {
            k.state.hc_problem = problem_words(p);
            if k.settings.bool("notify.hc_problem") {
                phone.show(&Notice {
                    id: crate::notes::PROBLEM_NOTE,
                    channel: "hc_problem".into(),
                    title: w("hl_n_problem"),
                    text: String::new(),
                    actions: Vec::new(),
                    open: "watches".into(),
                });
            }
        }
        None => {
            k.state.hc_last = phone.now();
            k.state.hc_problem.clear();
            phone.hide(crate::notes::PROBLEM_NOTE);
        }
    }
    let _ = k.save();
    goal_reached(k, phone);
    phone.widgets_changed();
    phone.run_job(crate::phone::jobs::SYNC, true);
}

/// "You reached 8,000 steps today", once a day, when Goal reached is on.
pub fn goal_reached(k: &mut Kept, phone: &dyn Phone) {
    if !k.settings.bool("notify.goals") {
        return;
    }
    let zone = tz(phone);
    let me = k.me();
    let snap = crate::snap::Snap::read(k, &me);
    let device = k.state.device.clone();
    let cx = crate::view::Ctx {
        snap: &snap,
        s: &k.settings,
        now: phone.now(),
        tz: &zone,
        energy: health::units::Energy::Kj,
        device: &device,
        marks: true,
    };
    let today = cx.today();
    let key = health::day::key(today);
    let (_, total, _) = crate::view::steps(&cx, today);
    let goal = cx.goal("goal.steps", today);
    if goal > 0 && total >= goal && k.state.goal_told != key {
        phone.show(&Notice {
            id: crate::notes::GOAL_NOTE,
            channel: "goals".into(),
            title: fill("hl_n_goal", &[&health::units::thousands(goal, true)]),
            text: String::new(),
            actions: Vec::new(),
            open: "move".into(),
        });
        k.state.goal_told = key;
        let _ = k.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::act::tests::{Fake, NOW};

    #[test]
    fn steps_become_one_record_per_source_and_day_and_are_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        let (from, to) = window(&k, &phone);
        assert!(to - from > 29 * health::DAY);
        let g = |start: i64, v: i64, src: &str| Got {
            start,
            end: start + 60_000,
            value: Some(v),
            source: src.into(),
            ..Got::default()
        };
        let got = vec![
            g(NOW - 30 * 60_000, 100, "com.garmin.x"),
            g(NOW - 20 * 60_000, 50, "com.garmin.x"),
            g(NOW - 10 * 60_000, 70, "com.sec.android.app.shealth"),
            g(NOW - 5 * 60_000, 999, "org.plentysoftware.health"),
        ];
        assert_eq!(take_in(&mut k, &phone, "steps", &got, from, to), 2);
        let snap = crate::snap::Snap::read(&k, "");
        assert_eq!(snap.readings.len(), 2);
        let garmin = snap
            .readings
            .iter()
            .find(|(_, r)| r.source == "com.garmin.x")
            .unwrap();
        assert_eq!(garmin.1.hours.iter().flatten().sum::<i64>(), 150);
        assert_eq!(garmin.1.source_name, "Garmin");
        // read again with only Garmin's: Samsung's day record goes
        assert_eq!(take_in(&mut k, &phone, "steps", &got[..2], from, to), 0);
        let snap = crate::snap::Snap::read(&k, "");
        assert_eq!(snap.readings.len(), 1);
        assert_eq!(k.state.sources.len(), 2);
    }

    #[test]
    fn heart_rate_is_kept_as_hourly_averages() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        let (from, to) = window(&k, &phone);
        let got: Vec<Got> = (0..10)
            .map(|i| Got {
                start: NOW - 3_000_000 + i * 60_000,
                end: NOW,
                value: Some(60 + i),
                source: "com.garmin.x".into(),
                ..Got::default()
            })
            .collect();
        take_in(&mut k, &phone, "heart", &got, from, to);
        let snap = crate::snap::Snap::read(&k, "");
        let r = &snap.readings[0].1;
        assert!(r.sessions.len() <= 2);
    }
    #[test]
    fn a_read_problem_is_said_in_plain_words() {
        assert_eq!(problem_words("SecurityException"), w("hl_hc_not_allowed"));
        assert_eq!(
            problem_words("java.lang.IllegalStateException"),
            w("hl_hc_failed")
        );
        assert!(!problem_words("SecurityException").contains("Exception"));
    }
}
