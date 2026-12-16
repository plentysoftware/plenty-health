//! The changes people make (design handover §5 and §8): drinks, food, workouts, weights, sleep, fasts and cycle days
//! kept, deleting to the bin with Undo and bringing back. After each change the reminders are planned again, the
//! widgets drawn again, Health Connect is written (when allowed) and a sync is asked for soon.

use health::model::{
    ids, CycleDay, Drink, Entry, Fast, Goals, Record, Sleep, Water, Weight, Workout, You,
};
use serde_json::Value;

use crate::keep::{Kept, Problem};
use crate::phone::{jobs, HcWrite, Phone};

/// This phone's device id (Plenty Connect's, else one made once here).
pub fn device(k: &mut Kept, phone: &dyn Phone) -> String {
    let d = phone.device();
    if !d.is_empty() {
        return d;
    }
    if k.state.device.is_empty() {
        k.state.device = format!("h{:08x}", phone.seed() as u32);
        let _ = k.save();
    }
    k.state.device.clone()
}

/// The person on this phone: Plenty Connect's id once joined, else one made once here.
pub fn me(k: &mut Kept, phone: &dyn Phone, joined: Option<&str>) -> String {
    if let Some(p) = joined.filter(|p| !p.is_empty()) {
        if k.state.me != p {
            k.state.me = p.to_string();
            let _ = k.save();
        }
        return p.to_string();
    }
    if k.state.me.is_empty() {
        k.state.me = format!("p{:08x}", phone.seed() as u32);
        let _ = k.save();
    }
    k.state.me.clone()
}

/// A new record id made on this phone.
pub fn new_id(k: &mut Kept, phone: &dyn Phone, kind: &str) -> String {
    let d = device(k, phone);
    k.state.n += 1;
    let _ = k.save();
    ids::new(&d, kind, k.state.n)
}

/// After any change: reminders, widgets, a sync soon.
pub fn changed(k: &mut Kept, phone: &dyn Phone) {
    crate::notes::replan(k, phone);
    phone.widgets_changed();
    phone.run_job(jobs::SYNC, true);
}

fn keep_new(k: &mut Kept, phone: &dyn Phone, r: Record) -> Result<String, Problem> {
    let id = new_id(k, phone, r.kind());
    k.put(&id, &r, phone.now())?;
    hc_write(k, phone, &id, &r);
    changed(k, phone);
    Ok(id)
}

/// Keeps a changed record under its id.
pub fn keep(k: &mut Kept, phone: &dyn Phone, id: &str, r: Record) -> Result<(), Problem> {
    k.put(id, &r, phone.now())?;
    hc_write(k, phone, id, &r);
    changed(k, phone);
    Ok(())
}

/// Writes Health's own record to Health Connect when that's allowed (handover §8.13: client id = Health's id).
fn hc_write(k: &Kept, phone: &dyn Phone, id: &str, r: &Record) {
    let s = &k.settings;
    let w = match r {
        Record::Water(w) if s.bool("hc.write.nutrition") => HcWrite {
            kind: "hydration".into(),
            client: id.into(),
            version: phone.now(),
            start: w.time,
            end: w.time + 60_000,
            value: w.ml,
            ..HcWrite::default()
        },
        Record::Weight(w) if s.bool("hc.write.weight") => match w.weight_g {
            Some(g) => HcWrite {
                kind: "weight".into(),
                client: id.into(),
                version: phone.now(),
                start: w.time,
                end: w.time,
                value: g,
                ..HcWrite::default()
            },
            None => return,
        },
        Record::Workout(w) if s.bool("hc.write.workouts") && w.hc_written => HcWrite {
            kind: "exercise".into(),
            client: id.into(),
            version: phone.now(),
            start: w.start,
            end: w.start + w.duration_s * 1000,
            what: w.kind.clone(),
            title: crate::view::workout_name(w),
            ..HcWrite::default()
        },
        _ => return,
    };
    phone.hc_write(&[w]);
}

fn hc_kind(r: &Record) -> Option<&'static str> {
    match r {
        Record::Water(_) => Some("hydration"),
        Record::Weight(_) => Some("weight"),
        Record::Workout(_) => Some("exercise"),
        _ => None,
    }
}

/// Some water: a drink button (its usual amount), or Other (amount and drink).
pub fn drink(k: &mut Kept, phone: &dyn Phone, d: &Drink, ml: i64) -> Result<String, Problem> {
    let ml = ml.clamp(1, 5000);
    let w = Water {
        time: phone.now(),
        ml,
        drink: d.name.clone(),
        caffeine_mg: health::water::caffeine_for(ml, d.default_ml.max(1), d.caffeine_mg),
        ..Water::default()
    };
    keep_new(k, phone, Record::Water(w))
}

/// The first drink button (the tile, the widget, the notification's Add 250 mL).
pub fn first_drink(k: &mut Kept, phone: &dyn Phone) -> Result<(String, i64), Problem> {
    let me = k.me();
    let snap = crate::snap::Snap::read(k, &me);
    let d = snap
        .drinks
        .first()
        .map(|(_, d)| d.clone())
        .unwrap_or_default();
    let ml = d.default_ml.max(1);
    drink(k, phone, &d, ml).map(|id| (id, ml))
}

/// Something eaten.
pub fn eat(k: &mut Kept, phone: &dyn Phone, e: Entry) -> Result<String, Problem> {
    keep_new(k, phone, Record::Entry(e))
}

/// A weight (and body fat and waist).
pub fn weigh(k: &mut Kept, phone: &dyn Phone, w: Weight) -> Result<String, Problem> {
    keep_new(k, phone, Record::Weight(w))
}

/// A workout.
pub fn workout(k: &mut Kept, phone: &dyn Phone, w: Workout) -> Result<String, Problem> {
    keep_new(k, phone, Record::Workout(w))
}

/// A sleep the person logged.
pub fn slept(k: &mut Kept, phone: &dyn Phone, s: Sleep) -> Result<String, Problem> {
    keep_new(k, phone, Record::Sleep(s))
}

/// Starts a fast on the plan (none while one is running).
pub fn start_fast(k: &mut Kept, phone: &dyn Phone) -> Option<String> {
    let me = k.me();
    let snap = crate::snap::Snap::read(k, &me);
    let running: Vec<(i64, Option<i64>)> =
        snap.fasts.iter().map(|(_, f)| (f.start, f.end)).collect();
    if !health::fast::may_start(&running) {
        return None;
    }
    let plan_h = health::fast::plan_hours(&k.settings.text("fast.plan")).unwrap_or(16);
    let f = Fast {
        start: phone.now(),
        end: None,
        plan_h,
        ..Fast::default()
    };
    keep_new(k, phone, Record::Fast(f)).ok()
}

/// Ends the running fast.
pub fn end_fast(k: &mut Kept, phone: &dyn Phone) -> Option<String> {
    let me = k.me();
    let snap = crate::snap::Snap::read(k, &me);
    let (id, mut f) = snap.running_fast().cloned()?;
    f.end = Some(phone.now());
    keep(k, phone, &id, Record::Fast(f)).ok()?;
    Some(id)
}

/// A cycle day (one per person and day: saving again changes it).
pub fn cycle_day(k: &mut Kept, phone: &dyn Phone, day: CycleDay) -> Result<String, Problem> {
    let me = k.me();
    let id = ids::cycle_day(&me, &day.date);
    keep(k, phone, &id, Record::CycleDay(day))?;
    Ok(id)
}

/// About you.
pub fn save_you(k: &mut Kept, phone: &dyn Phone, you: You) -> Result<(), Problem> {
    let me = k.me();
    keep(k, phone, &ids::you(&me), Record::You(you))
}

/// The goals travel to the person's other phones in their Goals record.
pub fn save_goals(k: &mut Kept, phone: &dyn Phone) {
    let me = k.me();
    let mut values = serde_json::Map::new();
    for key in health::settings::goal_keys() {
        if let Some(v) = k.settings.0.get(key) {
            values.insert(key.to_string(), v.clone());
        }
    }
    for (key, v) in &k.settings.0 {
        if key.starts_with("goal.weekend.") {
            values.insert(key.clone(), v.clone());
        }
    }
    let _ = k.save();
    let _ = keep(k, phone, &ids::goals(&me), Record::Goals(Goals { values }));
}

/// Goals that came from another phone (after a sync): taken into the settings.
pub fn take_goals(k: &mut Kept) {
    let me = k.me();
    if let Some(Record::Goals(g)) = k.record(&ids::goals(&me)) {
        for (key, v) in g.values {
            if key.starts_with("goal.") || key == "day.start_min" {
                k.settings.put(&key, v);
            }
        }
        let _ = k.save();
    }
}

/// Undo a save straight after it: a record never sent goes without a trace; one already sent goes to the bin, so
/// other phones hear it's gone.
pub fn undo(k: &mut Kept, phone: &dyn Phone, id: &str) {
    let c = k.collection_of(id);
    if let Some(r) = k.record(id) {
        if let Some(kind) = hc_kind(&r) {
            phone.hc_delete(kind, id);
        }
    }
    let sent = k.store.get(c, id).ok().flatten().is_some_and(|s| s.rev > 0);
    if sent {
        let _ = k.store.delete(c, id, phone.now());
    } else {
        let _ = k.store.forget(c, id);
    }
    changed(k, phone);
}

/// Delete: to the bin, with Undo (family answer 36).
pub fn delete(k: &mut Kept, phone: &dyn Phone, id: &str) {
    if let Some(r) = k.record(id) {
        if let Some(kind) = hc_kind(&r) {
            phone.hc_delete(kind, id);
        }
    }
    let c = k.collection_of(id);
    let _ = k.store.delete(c, id, phone.now());
    changed(k, phone);
}

/// Bring it back from the bin.
pub fn put_back(k: &mut Kept, phone: &dyn Phone, id: &str) {
    let c = k.collection_of(id);
    let _ = k.store.put_back(c, id);
    if let Some(r) = k.record(id) {
        hc_write(k, phone, id, &r);
    }
    changed(k, phone);
}

/// Delete all cycle data (asked first; gone once the bin is emptied).
pub fn delete_cycle(k: &mut Kept, phone: &dyn Phone) -> usize {
    let mut n = 0;
    for s in k.store.list(health::CYCLE).unwrap_or_default() {
        if !s.deleted && k.store.delete(health::CYCLE, &s.id, phone.now()).is_ok() {
            n += 1;
        }
    }
    let _ = k.store.empty_bin(phone.now(), true);
    changed(k, phone);
    n
}

/// Ends first open.
pub fn welcomed(k: &mut Kept) {
    k.state.welcomed = true;
    let _ = k.save();
}

/// A setting changed on one of Health's pages: kept; goals go to the Goals record.
pub fn set(k: &mut Kept, phone: &dyn Phone, key: &str, v: Value) {
    k.settings.put(key, v);
    let _ = k.save();
    if key.starts_with("goal.") || key == "day.start_min" {
        save_goals(k, phone);
    } else {
        changed(k, phone);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::path::PathBuf;

    /// A fake phone that remembers what it was asked.
    pub struct Fake {
        pub now: i64,
        pub dir: PathBuf,
        pub written: RefCell<Vec<HcWrite>>,
        pub deleted: RefCell<Vec<String>>,
        pub plans: RefCell<Vec<Vec<crate::phone::Planned>>>,
    }

    impl Fake {
        pub fn new(dir: &std::path::Path, now: i64) -> Fake {
            Fake {
                now,
                dir: dir.to_path_buf(),
                written: RefCell::new(Vec::new()),
                deleted: RefCell::new(Vec::new()),
                plans: RefCell::new(Vec::new()),
            }
        }
    }

    impl Phone for Fake {
        fn now(&self) -> i64 {
            self.now
        }
        fn zone(&self) -> String {
            "Australia/Sydney".into()
        }
        fn seed(&self) -> u64 {
            0xABCD_1234
        }
        fn data_dir(&self) -> Option<PathBuf> {
            Some(self.dir.clone())
        }
        fn hc_write(&self, records: &[HcWrite]) {
            self.written.borrow_mut().extend_from_slice(records);
        }
        fn hc_delete(&self, _kind: &str, client: &str) {
            self.deleted.borrow_mut().push(client.into());
        }
        fn plan(&self, reminders: &[crate::phone::Planned]) {
            self.plans.borrow_mut().push(reminders.to_vec());
        }
    }

    /// 1 December 2026, 9:00 am in Sydney.
    pub const NOW: i64 = 1_796_076_000_000;

    #[test]
    fn water_is_kept_written_to_health_connect_and_undone() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        me(&mut k, &phone, None);
        let (id, ml) = first_drink(&mut k, &phone).unwrap();
        assert_eq!(ml, 250);
        assert!(matches!(k.record(&id), Some(Record::Water(w)) if w.ml == 250));
        assert_eq!(phone.written.borrow()[0].kind, "hydration");
        assert_eq!(phone.written.borrow()[0].client, id);
        undo(&mut k, &phone, &id);
        assert!(k.record(&id).is_none());
        assert_eq!(phone.deleted.borrow().as_slice(), std::slice::from_ref(&id));
        assert!(k.bin().is_empty(), "never sent: gone without a trace");
    }

    #[test]
    fn deleting_goes_to_the_bin_and_comes_back() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        let id = weigh(
            &mut k,
            &phone,
            Weight {
                time: NOW,
                weight_g: Some(82_400),
                ..Weight::default()
            },
        )
        .unwrap();
        delete(&mut k, &phone, &id);
        assert_eq!(k.bin().len(), 1);
        put_back(&mut k, &phone, &id);
        assert!(k.record(&id).is_some());
    }

    #[test]
    fn one_fast_at_a_time() {
        let dir = tempfile::tempdir().unwrap();
        let mut phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        assert!(start_fast(&mut k, &phone).is_some());
        assert!(start_fast(&mut k, &phone).is_none());
        phone.now += 3_600_000;
        assert!(end_fast(&mut k, &phone).is_some());
        assert!(start_fast(&mut k, &phone).is_some());
    }

    #[test]
    fn goals_travel_in_their_record() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        me(&mut k, &phone, Some("p1"));
        set(&mut k, &phone, "goal.steps", serde_json::json!(10_000));
        k.settings.put("goal.steps", serde_json::json!(5000));
        take_goals(&mut k);
        assert_eq!(k.settings.goal("goal.steps", false), 10_000);
    }
}
