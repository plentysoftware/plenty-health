//! Days (handover §8.1): a day runs from **Day starts at** to the same time the next day, in local time. Every daily
//! total, ring, streak and month cell uses this. A sleep belongs to the day it ends; a fast to the day it starts.
//! The zone is handed in, so tests pick theirs.
//!
//! ```
//! use health::day::{day_of, bounds};
//! let tz = jiff::tz::TimeZone::get("Australia/Melbourne").unwrap();
//! // 2:00 am on 15 December, with the day starting at 4:00 am, is still 14 December's day
//! let at = jiff::civil::date(2026, 12, 15).at(2, 0, 0, 0).to_zoned(tz.clone()).unwrap().timestamp().as_millisecond();
//! assert_eq!(day_of(at, &tz, 240), jiff::civil::date(2026, 12, 14));
//! let (start, end) = bounds(jiff::civil::date(2026, 12, 14), &tz, 240);
//! assert_eq!(end - start, 24 * 3_600_000);
//! ```

use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;
use jiff::Timestamp;

/// Day starts at may be 0 (midnight) to 1410 (11:30 pm), in 30-minute steps.
pub fn clamp_start(minute: i32) -> i32 {
    (minute.clamp(0, 1410) / 30) * 30
}

/// The moment `ms` in `tz`, or 1970 for a moment out of range (never a crash).
pub fn zoned(ms: i64, tz: &TimeZone) -> jiff::Zoned {
    Timestamp::from_millisecond(ms)
        .unwrap_or(Timestamp::UNIX_EPOCH)
        .to_zoned(tz.clone())
}

/// The moment `minute` after midnight on `date` in `tz` (the first moment after a daylight-saving gap).
pub fn at_minute(date: Date, minute: i32, tz: &TimeZone) -> i64 {
    let m = minute.clamp(0, 1439);
    let t = Time::new((m / 60) as i8, (m % 60) as i8, 0, 0).unwrap_or(Time::midnight());
    date.to_datetime(t)
        .to_zoned(tz.clone())
        .map(|z| z.timestamp().as_millisecond())
        .unwrap_or(0)
}

/// The Health day `ms` falls in, with the day starting `start_min` minutes after midnight.
pub fn day_of(ms: i64, tz: &TimeZone, start_min: i32) -> Date {
    let z = zoned(ms, tz);
    let date = z.date();
    let minute = i32::from(z.hour()) * 60 + i32::from(z.minute());
    if minute < clamp_start(start_min) {
        date.yesterday().unwrap_or(date)
    } else {
        date
    }
}

/// The Health day's bounds `[start, end)` (23 or 25 hours across a daylight-saving change).
pub fn bounds(date: Date, tz: &TimeZone, start_min: i32) -> (i64, i64) {
    let s = clamp_start(start_min);
    let next = date.tomorrow().unwrap_or(date);
    (at_minute(date, s, tz), at_minute(next, s, tz))
}

/// The Monday (or Sunday, `first` = 7 for Sunday as Format gives it; 1 for Monday) that starts `date`'s week.
pub fn week_start(date: Date, first_monday: bool) -> Date {
    let back = if first_monday {
        i64::from(date.weekday().to_monday_zero_offset())
    } else {
        i64::from(date.weekday().to_sunday_zero_offset())
    };
    date.checked_sub(jiff::Span::new().days(back))
        .unwrap_or(date)
}

/// `n` days after `date` (before, when negative).
pub fn add_days(date: Date, n: i64) -> Date {
    date.checked_add(jiff::Span::new().days(n)).unwrap_or(date)
}

/// Whole days from `a` to `b` (negative when `b` is earlier).
pub fn days_between(a: Date, b: Date) -> i64 {
    a.until(b).map(|s| i64::from(s.get_days())).unwrap_or(0)
}

/// `YYYY-MM-DD`, as the cycle's ids use.
pub fn key(date: Date) -> String {
    date.to_string()
}

/// A `YYYY-MM-DD` key read back.
pub fn parse_key(key: &str) -> Option<Date> {
    key.parse().ok()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use jiff::civil::date;

    fn mel() -> TimeZone {
        TimeZone::get("Australia/Melbourne").unwrap()
    }

    fn at(d: Date, h: i8, m: i8) -> i64 {
        d.at(h, m, 0, 0)
            .to_zoned(mel())
            .unwrap()
            .timestamp()
            .as_millisecond()
    }

    #[test]
    fn every_day_start() {
        let d = date(2026, 12, 14);
        for start in (0..1440).step_by(30) {
            let (s, e) = bounds(d, &mel(), start);
            assert_eq!(day_of(s, &mel(), start), d);
            assert_eq!(day_of(e - 1, &mel(), start), d);
            assert_eq!(day_of(e, &mel(), start), date(2026, 12, 15));
        }
    }

    #[test]
    fn midnight_by_default() {
        assert_eq!(
            day_of(at(date(2026, 12, 15), 0, 0), &mel(), 0),
            date(2026, 12, 15)
        );
        assert_eq!(
            day_of(at(date(2026, 12, 14), 23, 59), &mel(), 0),
            date(2026, 12, 14)
        );
    }

    #[test]
    fn night_worker() {
        // day starts at 6 pm: 5 pm on the 15th is still the 14th
        assert_eq!(
            day_of(at(date(2026, 12, 15), 17, 0), &mel(), 1080),
            date(2026, 12, 14)
        );
        assert_eq!(
            day_of(at(date(2026, 12, 15), 18, 0), &mel(), 1080),
            date(2026, 12, 15)
        );
    }

    #[test]
    fn daylight_saving_days() {
        // Melbourne: clocks forward on 4 October 2026 (23 hours), back on 5 April 2026 (25 hours)
        let (s, e) = bounds(date(2026, 10, 4), &mel(), 0);
        assert_eq!(e - s, 23 * 3_600_000);
        let (s, e) = bounds(date(2026, 4, 5), &mel(), 0);
        assert_eq!(e - s, 25 * 3_600_000);
    }

    #[test]
    fn weeks_and_keys() {
        let d = date(2026, 12, 16); // a Wednesday
        assert_eq!(week_start(d, true), date(2026, 12, 14));
        assert_eq!(week_start(d, false), date(2026, 12, 13));
        assert_eq!(days_between(date(2026, 12, 1), d), 15);
        assert_eq!(parse_key(&key(d)), Some(d));
        assert_eq!(parse_key("nonsense"), None);
        assert_eq!(clamp_start(1439), 1410);
        assert_eq!(clamp_start(-5), 0);
    }
}
