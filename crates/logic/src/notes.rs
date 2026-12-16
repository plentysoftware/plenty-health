//! Health's notifications (handover §8.12; every one can be turned off, none forced) and the reminders' plan.
//! Channel ids are fixed from 0.1.0. The reminders are handed to Plenty Core's shell as one plan (exact times,
//! shown without the app): the next water reminder, bedtime, the running fast's end, and the cycle's (period's due,
//! the pill, log today). Cycle reminders never say "cycle" or "period" where they can be read over a shoulder: their
//! title is only "Health reminder" (Plenty Core's notifications have no separate lock-screen version yet).

use crate::keep::Kept;
use crate::phone::{tz, Phone, Planned};
use crate::{fill, w};

/// The channels: (id, the word key for its name).
pub const CHANNELS: [(&str, &str); 8] = [
    ("water", "hl_ch_water"),
    ("bedtime", "hl_ch_bedtime"),
    ("fasting", "hl_ch_fasting"),
    ("cycle_due", "hl_ch_due"),
    ("cycle_pill", "hl_ch_pill"),
    ("cycle_log", "hl_ch_log"),
    ("goals", "hl_ch_goals"),
    ("hc_problem", "hl_ch_problem"),
];

/// The notification numbers.
pub const WATER_NOTE: i32 = 0x484C01;
/// Bedtime.
pub const BED_NOTE: i32 = 0x484C02;
/// The fast is done.
pub const FAST_NOTE: i32 = 0x484C03;
/// Period's due.
pub const DUE_NOTE: i32 = 0x484C04;
/// The pill.
pub const PILL_NOTE: i32 = 0x484C05;
/// Log today.
pub const LOG_NOTE: i32 = 0x484C06;
/// A goal reached.
pub const GOAL_NOTE: i32 = 0x484C07;
/// Health Connect can't be read.
pub const PROBLEM_NOTE: i32 = 0x484C08;

/// The next time at `minute` after midnight from `now` (today or tomorrow), on a day `ok` allows.
fn next_at(
    now: i64,
    minute: i32,
    zone: &jiff::tz::TimeZone,
    ok: &dyn Fn(jiff::civil::Date) -> bool,
) -> Option<i64> {
    let today = health::day::zoned(now, zone).date();
    for i in 0..8 {
        let d = health::day::add_days(today, i);
        let at = health::day::at_minute(d, minute, zone);
        if at > now && ok(d) {
            return Some(at);
        }
    }
    None
}

/// The whole plan of reminders from now.
pub fn plan(k: &Kept, phone: &dyn Phone) -> Vec<Planned> {
    let s = &k.settings;
    let now = phone.now();
    let zone = tz(phone);
    let mut v = Vec::new();
    let me = k.me();
    let snap = crate::snap::Snap::read(k, &me);
    // water: the next slot between From and Until
    if s.bool("water.remind_on") {
        let every = s.int("water.remind_every").unwrap_or(120).clamp(30, 240) as i32;
        let from = s.int("water.remind_from").unwrap_or(480) as i32;
        let until = s.int("water.remind_until").unwrap_or(1200) as i32;
        let today = health::day::zoned(now, &zone).date();
        let goal = s.goal("goal.water_ml", false);
        let device = k.state.device.clone();
        let cx = crate::view::Ctx {
            snap: &snap,
            s,
            now,
            tz: &zone,
            energy: health::units::Energy::Kj,
            device: &device,
            marks: true,
        };
        let (ml, _) = crate::view::water(&cx, cx.today());
        let reached = ml >= goal;
        let mut found = None;
        'days: for i in 0..2 {
            let d = health::day::add_days(today, i);
            let mut m = from;
            while m < until.max(from) && m < 24 * 60 {
                let at = health::day::at_minute(d, m, &zone);
                let stop_today = i == 0 && reached && s.bool("water.remind_stop_goal");
                if at > now && !stop_today {
                    found = Some(at);
                    break 'days;
                }
                m += every;
            }
        }
        if let Some(at) = found {
            let first = snap
                .drinks
                .first()
                .map(|(_, d)| d.default_ml)
                .unwrap_or(250);
            v.push(Planned {
                id: "water".into(),
                at,
                note: WATER_NOTE,
                channel: "water".into(),
                title: fill(
                    "hl_n_water",
                    &[&health::units::thousands((goal - ml).max(0), true)],
                ),
                text: String::new(),
                open: "water".into(),
                buttons: vec![("water:add".into(), fill("hl_add_ml", &[&first.to_string()]))],
            });
        }
    }
    // bedtime
    if s.bool("sleep.bed_remind") {
        let bed = s.int("sleep.bed_time").unwrap_or(1335) as i32;
        let days = s.text("sleep.bed_days");
        let ok = |d: jiff::civil::Date| -> bool {
            use jiff::civil::Weekday::*;
            match days.as_str() {
                "weeknights" => !matches!(d.weekday(), Friday | Saturday),
                _ => true,
            }
        };
        if let Some(at) = next_at(now, bed, &zone, &ok) {
            v.push(Planned {
                id: "bedtime".into(),
                at,
                note: BED_NOTE,
                channel: "bedtime".into(),
                title: fill(
                    "hl_n_bedtime",
                    &[&crate::view::hours_min(s.goal("goal.sleep_min", false))],
                ),
                open: "sleep".into(),
                ..Planned::default()
            });
        }
    }
    // the running fast
    if s.bool("fast.on") && s.bool("fast.tell_done") {
        if let Some((_, f)) = snap.running_fast() {
            let at = f.start + f.plan_h * health::HOUR;
            if at > now {
                v.push(Planned {
                    id: "fast".into(),
                    at,
                    note: FAST_NOTE,
                    channel: "fasting".into(),
                    title: fill("hl_n_fast", &[&f.plan_h.to_string()]),
                    open: "fasting".into(),
                    buttons: vec![("fast:end".into(), w("hl_end_fast_short"))],
                    ..Planned::default()
                });
            }
        }
    }
    // the cycle's, private on the lock screen
    if s.bool("cycle.on") {
        let private = w("hl_n_private");
        let due = s.int("cycle.remind_due").unwrap_or(-1);
        if due >= 0 && s.text("cycle.pause") == "off" {
            let device = k.state.device.clone();
            let cx = crate::view::Ctx {
                snap: &snap,
                s,
                now,
                tz: &zone,
                energy: health::units::Energy::Kj,
                device: &device,
                marks: true,
            };
            if let Some(e) = crate::view::cycle_estimate(&cx) {
                let day = health::day::add_days(e.next.0, -due);
                let at = health::day::at_minute(day, 9 * 60, &zone);
                if at > now {
                    v.push(Planned {
                        id: "cycle_due".into(),
                        at,
                        note: DUE_NOTE,
                        channel: "cycle_due".into(),
                        title: private.clone(),
                        open: "cycle".into(),
                        ..Planned::default()
                    });
                }
            }
        }
        if let Some(m) = s.int("cycle.remind_pill") {
            if let Some(at) = next_at(now, m as i32, &zone, &|_| true) {
                v.push(Planned {
                    id: "cycle_pill".into(),
                    at,
                    note: PILL_NOTE,
                    channel: "cycle_pill".into(),
                    title: private.clone(),
                    open: "cycle".into(),
                    buttons: vec![("pill:taken".into(), w("hl_taken"))],
                    ..Planned::default()
                });
            }
        }
        if let Some(m) = s.int("cycle.remind_log") {
            if let Some(at) = next_at(now, m as i32, &zone, &|_| true) {
                v.push(Planned {
                    id: "cycle_log".into(),
                    at,
                    note: LOG_NOTE,
                    channel: "cycle_log".into(),
                    title: private,
                    open: "cycle_day".into(),
                    ..Planned::default()
                });
            }
        }
    }
    v
}

/// Plans the reminders again (after any change, a sync, or one being shown).
pub fn replan(k: &Kept, phone: &dyn Phone) {
    phone.plan(&plan(k, phone));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::act::tests::{Fake, NOW};
    use serde_json::json;

    #[test]
    fn reminders_are_planned_only_when_turned_on() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        assert!(plan(&k, &phone).is_empty(), "all off to start");
        k.settings.put("water.remind_on", json!(true));
        k.settings.put("sleep.bed_remind", json!(true));
        let p = plan(&k, &phone);
        let water = p.iter().find(|r| r.id == "water").unwrap();
        // 9:00 now, every 2 hours from 8:00: the next is 10:00
        assert_eq!(water.at, NOW + 3_600_000);
        assert!(p.iter().any(|r| r.id == "bedtime" && r.at > NOW));
        k.settings.put("cycle.on", json!(true));
        k.settings.put("cycle.remind_pill", json!(8 * 60));
        let p = plan(&k, &phone);
        let pill = p.iter().find(|r| r.id == "cycle_pill").unwrap();
        assert_eq!(pill.title, "Health reminder");
        assert!(pill.at > NOW);
    }
}
