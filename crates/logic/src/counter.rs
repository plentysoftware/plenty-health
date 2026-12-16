//! This phone's own steps (handover §8.4 and outline §6.5; Android 8 to 13, where Health Connect doesn't count the
//! phone's steps): Settings › Move › Count steps on this phone. Plenty Core's `steps` piece reads the sensor's count
//! since the phone started, at app open and with the background reads; this keeps the steps taken since the last
//! reading in the hours they were taken in (shared out by time, so steps across the day's start count once, split
//! between the two days), as this phone's `reading` record for steps from the source `phone`, one per Health day.
//! Health Connect's sources come first: the phone's count fills only the hours they have nothing for.
//! The last reading (the count and when the phone started) stays on this phone.

use health::model::{ids, Reading, Record};
use health::steps::{share, taken, Counter, PHONE};

use crate::keep::Kept;
use crate::phone::{tz, Phone};

/// Steps further back than this are put in the last two days (a phone that wasn't read for days).
const MOST_BACK: i64 = 48 * health::HOUR;

/// Keeps a step counter reading (`count` since the phone started at `boot`, ms). Gives the steps added.
pub fn take(k: &mut Kept, phone: &dyn Phone, count: i64, boot: i64) -> i64 {
    if !k.settings.bool("move.phone_steps") || count < 0 {
        return 0;
    }
    let now = phone.now();
    let reading = Counter {
        count,
        boot,
        at: now,
    };
    let (steps, since) = taken(k.state.counter, reading);
    k.state.counter = Some(reading);
    if steps <= 0 {
        let _ = k.save();
        return 0;
    }
    let zone = tz(phone);
    let start = k.settings.day_start();
    // the hours between: (day, hour of the day, ms in it)
    let mut parts: Vec<(jiff::civil::Date, usize, i64)> = Vec::new();
    let mut t = since.max(now - MOST_BACK).min(now);
    if t == now {
        // nothing to share over (a restart just now): the steps go in this hour
        t = now - 1;
    }
    while t < now && parts.len() < 60 {
        let day = health::day::day_of(t, &zone, start);
        let (a, b) = health::day::bounds(day, &zone, start);
        let hour = (t - a) / health::HOUR;
        let end = (a + (hour + 1) * health::HOUR).min(b).min(now);
        if end <= t {
            break;
        }
        parts.push((day, usize::try_from(hour).unwrap_or(0), end - t));
        t = end;
    }
    let shares = share(
        steps,
        &parts.iter().map(|(_, _, ms)| *ms).collect::<Vec<_>>(),
    );
    let device = crate::act::device(k, phone);
    let device_name = phone.device_name();
    let mut days: Vec<(String, Reading)> = Vec::new();
    for ((day, hour, _), n) in parts.iter().zip(shares) {
        if n <= 0 {
            continue;
        }
        let key = health::day::key(*day);
        if !days.iter().any(|(d, _)| *d == key) {
            let id = ids::reading(&device, "steps", PHONE, &key);
            let r = match k.record(&id) {
                Some(Record::Reading(r)) => r,
                _ => Reading {
                    what: "steps".into(),
                    source: PHONE.into(),
                    device: device.clone(),
                    device_name: device_name.clone(),
                    day: key.clone(),
                    ..Reading::default()
                },
            };
            days.push((key.clone(), r));
        }
        if let Some((_, r)) = days.iter_mut().find(|(d, _)| *d == key) {
            if r.hours.len() < 24.max(hour + 1) {
                r.hours.resize(24.max(hour + 1), None);
            }
            if let Some(slot) = r.hours.get_mut(*hour) {
                *slot = Some(slot.unwrap_or(0) + n);
            }
        }
    }
    for (key, r) in days {
        let id = ids::reading(&device, "steps", PHONE, &key);
        let _ = k.put(&id, &Record::Reading(r), now);
    }
    if !k.state.sources.iter().any(|s| s == PHONE) {
        k.state.sources.push(PHONE.into());
    }
    let _ = k.save();
    crate::act::changed(k, phone);
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::act::tests::{Fake, NOW};

    fn phone_steps(k: &Kept) -> Vec<(String, i64)> {
        let snap = crate::snap::Snap::read(k, "");
        let mut v: Vec<(String, i64)> = snap
            .readings
            .iter()
            .filter(|(_, r)| r.source == PHONE)
            .map(|(_, r)| (r.day.clone(), r.hours.iter().flatten().sum()))
            .collect();
        v.sort();
        v
    }

    #[test]
    fn steps_between_readings_and_after_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let mut phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        let boot = NOW - 5 * health::DAY;
        // the first reading only sets the mark
        assert_eq!(take(&mut k, &phone, 10_000, boot), 0);
        phone.now = NOW + 30 * 60_000;
        assert_eq!(take(&mut k, &phone, 10_600, boot), 600);
        assert_eq!(phone_steps(&k).iter().map(|(_, n)| n).sum::<i64>(), 600);
        // a restart: the count starts again
        phone.now = NOW + 60 * 60_000;
        assert_eq!(take(&mut k, &phone, 150, NOW + 50 * 60_000), 150);
        assert_eq!(phone_steps(&k).iter().map(|(_, n)| n).sum::<i64>(), 750);
        // switched off: nothing kept
        k.settings.put("move.phone_steps", serde_json::json!(false));
        phone.now = NOW + 90 * 60_000;
        assert_eq!(take(&mut k, &phone, 400, NOW + 50 * 60_000), 0);
    }

    #[test]
    fn steps_across_the_days_start_count_once() {
        let dir = tempfile::tempdir().unwrap();
        let mut phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        let zone = tz(&phone);
        let today = health::day::day_of(NOW, &zone, 0);
        let (midnight, _) = health::day::bounds(today, &zone, 0);
        let boot = midnight - 3 * health::DAY;
        phone.now = midnight - 30 * 60_000;
        take(&mut k, &phone, 1_000, boot);
        phone.now = midnight + 30 * 60_000;
        assert_eq!(take(&mut k, &phone, 2_000, boot), 1_000);
        let got = phone_steps(&k);
        assert_eq!(
            got,
            [
                (health::day::key(health::day::add_days(today, -1)), 500),
                (health::day::key(today), 500)
            ]
        );
        // the phone's count comes after Health Connect's sources
        assert!(health::steps::rank(PHONE, &[]) > health::steps::rank("com.garmin.x", &[]));
    }
}
