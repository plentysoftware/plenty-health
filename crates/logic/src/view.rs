//! What each screen shows (design handover §5), as data the app draws with Plenty Core's pieces: rings, cards with
//! a bar and buttons, rows, bars through the day or the week, number cards, chips and the month grid. Every figure is
//! worked out here (and tested), so the screens only draw.

use health::model::{Reading, Workout};
use health::units::Energy;
use jiff::civil::Date;
use jiff::tz::TimeZone;

use crate::keep::Settings;
use crate::snap::Snap;
use crate::{fill, w};

/// How an item is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    /// A label over a group.
    #[default]
    Label,
    /// A row: title, line, value; opens `id` when it has one.
    Row,
    /// Quiet words.
    Note,
    /// A card with a big figure: title, value, line.
    Stat,
    /// An outlined button.
    Button,
    /// A red button.
    Danger,
    /// A card: title, value on the right, line, a bar (`fraction` ≥ 0) and buttons (`labels`, `ids`).
    Card,
    /// Up to three rings (`paths`) with a legend line each (`labels`); `title` is what a screen reader hears.
    Rings,
    /// Bars (`heights`, 0 to 1) with labels under them; `fraction` ≥ 0 draws the goal line there.
    Bars,
    /// Two to four number cards (`labels`: the numbers, `ids`: the words under them).
    Numbers,
    /// One choice among chips (`labels`, `ids`, `chosen`).
    Chips,
    /// The month grid (`cells`, Monday or Sunday first as `labels` says).
    Month,
    /// The main (filled) button.
    Main,
    /// A search box (`value` typed, `title` the hint).
    Search,
    /// A row with a round + at its end (`ids[0]`).
    AddRow,
    /// A switch row (`ticked`), with buttons under it (Edit Today's cards).
    Switch,
    /// Chips that each turn on and off (`ticks`).
    Ticks,
}

impl Kind {
    /// The number the Slint screen draws by.
    pub fn code(self) -> i32 {
        self as i32
    }
}

/// A day in the month grid.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Cell {
    /// The day's number ("" for a blank before the 1st).
    pub text: String,
    /// 0 nothing, 1 under half, 2 over half, 3 reached; cycle: 4 period, 5 expected, 6 fertile.
    pub level: i32,
    /// Today, ringed.
    pub today: bool,
    /// What a screen reader hears.
    pub spoken: String,
    /// What a tap opens ("" for nothing).
    pub id: String,
}

/// One ring's drawing: (path in a 100 × 100 box, colour number, the faint track behind it).
pub type RingPath = (String, i32, bool);

/// One thing on a screen.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Item {
    /// How it's drawn.
    pub kind: Kind,
    /// What a tap gives back ("" for nothing).
    pub id: String,
    /// The title.
    pub title: String,
    /// The line under it.
    pub line: String,
    /// The value or big figure.
    pub value: String,
    /// A bar's fill, 0 to 1 (below 0 for none).
    pub fraction: f32,
    /// The colour number (the chart palette's order: steps, move, water, sleep, weight, energy, cycle).
    pub colour: i32,
    /// Labels (buttons, chips, legends, numbers).
    pub labels: Vec<String>,
    /// Ids for the labels.
    pub ids: Vec<String>,
    /// Bars.
    pub heights: Vec<f32>,
    /// The month grid.
    pub cells: Vec<Cell>,
    /// Rings.
    pub paths: Vec<RingPath>,
    /// The chosen chip.
    pub chosen: i32,
    /// On (a switch).
    pub ticked: bool,
    /// Each chip on or off.
    pub ticks: Vec<bool>,
}

impl Item {
    fn new(kind: Kind) -> Item {
        Item {
            kind,
            fraction: -1.0,
            chosen: -1,
            ..Item::default()
        }
    }
    /// A label.
    pub fn label(title: &str) -> Item {
        Item {
            title: title.into(),
            ..Item::new(Kind::Label)
        }
    }
    /// A row.
    pub fn row(title: &str, line: &str, value: &str, id: &str) -> Item {
        Item {
            title: title.into(),
            line: line.into(),
            value: value.into(),
            id: id.into(),
            ..Item::new(Kind::Row)
        }
    }
    /// Quiet words.
    pub fn note(text: &str) -> Item {
        Item {
            title: text.into(),
            ..Item::new(Kind::Note)
        }
    }
    /// A big figure.
    pub fn stat(title: &str, value: &str, line: &str, id: &str) -> Item {
        Item {
            title: title.into(),
            value: value.into(),
            line: line.into(),
            id: id.into(),
            ..Item::new(Kind::Stat)
        }
    }
    /// A button.
    pub fn button(title: &str, id: &str) -> Item {
        Item {
            title: title.into(),
            id: id.into(),
            ..Item::new(Kind::Button)
        }
    }
    /// The main button.
    pub fn main(title: &str, id: &str) -> Item {
        Item {
            title: title.into(),
            id: id.into(),
            ..Item::new(Kind::Main)
        }
    }
    /// A red button.
    pub fn danger(title: &str, id: &str) -> Item {
        Item {
            title: title.into(),
            id: id.into(),
            ..Item::new(Kind::Danger)
        }
    }
    /// A card.
    pub fn card(title: &str, value: &str, line: &str, id: &str) -> Item {
        Item {
            title: title.into(),
            value: value.into(),
            line: line.into(),
            id: id.into(),
            ..Item::new(Kind::Card)
        }
    }
    /// With a bar.
    pub fn bar(mut self, fraction: f32, colour: i32) -> Item {
        self.fraction = fraction.clamp(0.0, 1.0);
        self.colour = colour;
        self
    }
    /// With buttons.
    pub fn buttons(mut self, b: Vec<(String, String)>) -> Item {
        for (label, id) in b {
            self.labels.push(label);
            self.ids.push(id);
        }
        self
    }
    /// Chips.
    pub fn chips(options: Vec<(String, String)>, chosen: usize) -> Item {
        Item {
            chosen: chosen as i32,
            ..Item::new(Kind::Chips)
        }
        .buttons(options)
    }
    /// Bars.
    pub fn bars(
        title: &str,
        line: &str,
        heights: Vec<f32>,
        labels: Vec<String>,
        spoken: &str,
    ) -> Item {
        Item {
            title: title.into(),
            line: line.into(),
            value: spoken.into(),
            heights,
            labels,
            ..Item::new(Kind::Bars)
        }
    }
    /// Number cards: (number, words).
    pub fn numbers(n: Vec<(String, String)>) -> Item {
        let mut i = Item::new(Kind::Numbers);
        for (a, b) in n {
            i.labels.push(a);
            i.ids.push(b);
        }
        i
    }
}

/// A screen.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Screen {
    /// The top bar's title.
    pub title: String,
    /// The line under it.
    pub line: String,
    /// What's on it.
    pub items: Vec<Item>,
    /// The ⋮ menu: (id, words).
    pub menu: Vec<(String, String)>,
    /// What + does ("" for no +).
    pub add: String,
    /// The pinned main button: (words, id), or none.
    pub pinned: Option<(String, String)>,
}

/// What every screen needs.
pub struct Ctx<'a> {
    /// The records.
    pub snap: &'a Snap,
    /// The settings.
    pub s: &'a Settings,
    /// Now (ms).
    pub now: i64,
    /// The phone's zone.
    pub tz: &'a TimeZone,
    /// kJ or Cal (Format).
    pub energy: Energy,
    /// This phone's device id.
    pub device: &'a str,
    /// Marks between thousands (Format).
    pub marks: bool,
}

impl Ctx<'_> {
    /// Today (the Health day, which starts at Day starts at).
    pub fn today(&self) -> Date {
        health::day::day_of(self.now, self.tz, self.s.day_start())
    }
    /// A day's start and end (ms).
    pub fn bounds(&self, d: Date) -> (i64, i64) {
        health::day::bounds(d, self.tz, self.s.day_start())
    }
    /// A whole number with marks.
    pub fn n(&self, v: i64) -> String {
        health::units::thousands(v, self.marks)
    }
    /// Energy in kJ or Cal, with its unit.
    pub fn energy(&self, kj: i64) -> String {
        format!(
            "{} {}",
            health::units::energy_text(kj, self.energy, self.marks),
            self.energy_unit()
        )
    }
    /// Energy's number only.
    pub fn energy_n(&self, kj: i64) -> String {
        match self.energy {
            Energy::Kj => self.n(kj),
            Energy::Cal => self.n(health::units::kj_to_cal(kj)),
        }
    }
    /// The unit's word.
    pub fn energy_unit(&self) -> &'static str {
        match self.energy {
            Energy::Kj => "kJ",
            Energy::Cal => "Cal",
        }
    }
    /// A goal for the day `d` (weekend goals on Saturday and Sunday).
    pub fn goal(&self, key: &str, d: Date) -> i64 {
        let weekend = matches!(
            d.weekday(),
            jiff::civil::Weekday::Saturday | jiff::civil::Weekday::Sunday
        );
        self.s.goal(key, weekend)
    }
}

// ---------------------------------------------------------------- words for times and days

/// "6:40 am".
pub fn clock(ms: i64, tz: &TimeZone) -> String {
    let z = health::day::zoned(ms, tz);
    clock_of(i32::from(z.hour()) * 60 + i32::from(z.minute()))
}

/// "6:40 am" from minutes after midnight.
pub fn clock_of(minute: i32) -> String {
    let m = minute.rem_euclid(24 * 60);
    let (h, mm) = (m / 60, m % 60);
    let h12 = match h {
        0 => 12,
        x if x > 12 => x - 12,
        x => x,
    };
    format!("{h12}:{mm:02} {}", if h < 12 { "am" } else { "pm" })
}

/// "Monday 14 December".
pub fn day_words(d: Date) -> String {
    format!("{} {} {}", weekday_name(d), d.day(), month_name(d.month()))
}

/// "14 Dec".
pub fn short_day(d: Date) -> String {
    let m = month_name(d.month());
    format!("{} {}", d.day(), m.get(..3).unwrap_or(&m))
}

fn weekday_name(d: Date) -> &'static str {
    use jiff::civil::Weekday::*;
    match d.weekday() {
        Monday => "Monday",
        Tuesday => "Tuesday",
        Wednesday => "Wednesday",
        Thursday => "Thursday",
        Friday => "Friday",
        Saturday => "Saturday",
        Sunday => "Sunday",
    }
}

/// A month's name.
pub fn month_name(m: i8) -> String {
    [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ]
    .get((m.max(1) - 1) as usize)
    .copied()
    .unwrap_or("")
    .to_string()
}

/// "7 h 12 min".
pub fn hours_min(minutes: i64) -> String {
    health::units::duration_text(minutes)
}

// ---------------------------------------------------------------- where readings came from

/// A source app's name for people.
pub fn source_name(package: &str) -> String {
    if package == health::steps::PHONE {
        return w("hl_this_phone");
    }
    let known = [
        ("garmin", "Garmin"),
        ("samsung", "Samsung Health"),
        ("fitbit", "Fitbit"),
        ("google.android.apps.fitness", "Google Fit"),
        ("gadgetbridge", "Gadgetbridge"),
        ("casio", "CASIO WATCHES"),
        ("withings", "Withings"),
        ("oura", "Oura"),
        ("polar", "Polar"),
        ("whoop", "WHOOP"),
        ("healthdata", "Health Connect"),
    ];
    let p = package.to_lowercase();
    known
        .iter()
        .find(|(k, _)| p.contains(k))
        .map(|(_, n)| n.to_string())
        .unwrap_or_else(|| package.rsplit('.').next().unwrap_or(package).to_string())
}

/// "from Garmin", or "from Garmin · on Declan's Pixel" when another phone read it (open question 2, suggestion
/// built: yes).
pub fn from_words(r: &Reading, device: &str) -> String {
    let name = if r.source_name.is_empty() {
        source_name(&r.source)
    } else {
        r.source_name.clone()
    };
    if r.device != device && !r.device_name.is_empty() {
        fill("hl_from_source_on", &[&name, &r.device_name])
    } else {
        fill("hl_from_source", &[&name])
    }
}

// ---------------------------------------------------------------- a day's figures

fn rank(source: &str, priority: &[String]) -> usize {
    health::steps::rank(source, priority)
}

/// The readings of one kind for one day, the highest-priority source first.
pub fn readings<'a>(cx: &'a Ctx<'_>, what: &str, d: Date) -> Vec<&'a Reading> {
    let key = health::day::key(d);
    let prio_key = match what {
        "steps" | "distance" | "floors" => "hc.priority.steps",
        "sleep" => "hc.priority.sleep",
        "heart" | "resting_heart" => "hc.priority.heart",
        _ => "hc.priority.weight",
    };
    let prio = cx.s.list(prio_key);
    let mut v: Vec<&Reading> = cx
        .snap
        .readings
        .iter()
        .map(|(_, r)| r)
        .filter(|r| r.what == what && r.day == key)
        .collect();
    v.sort_by_key(|r| rank(&r.source, &prio));
    v
}

/// Steps through a day: (per hour, the day's total, where they came from).
pub fn steps(cx: &Ctx<'_>, d: Date) -> (Vec<i64>, i64, String) {
    let rs = readings(cx, "steps", d);
    let hourly: Vec<health::steps::Hourly> = rs
        .iter()
        .map(|r| health::steps::Hourly {
            source: r.source.clone(),
            hours: r.hours.clone(),
        })
        .collect();
    let prio = cx.s.list("hc.priority.steps");
    let (hours, total) = health::steps::by_priority(&hourly, &prio);
    let from = rs
        .first()
        .map(|r| from_words(r, cx.device))
        .unwrap_or_default();
    (hours, total, from)
}

/// A day's distance (mm) and whether it's an estimate from steps.
pub fn distance(cx: &Ctx<'_>, d: Date) -> (i64, bool) {
    let rs = readings(cx, "distance", d);
    if let Some(r) = rs.first() {
        return (r.hours.iter().flatten().sum(), false);
    }
    let (_, total, _) = steps(cx, d);
    let typed = cx.snap.you.step_length_mm.filter(|v| *v > 0);
    match health::steps::step_length_mm(cx.snap.you.height_mm, typed) {
        Some(len) => (health::steps::distance_mm(total, len), true),
        None => (0, true),
    }
}

/// A day's floors.
pub fn floors(cx: &Ctx<'_>, d: Date) -> i64 {
    readings(cx, "floors", d)
        .first()
        .map(|r| r.hours.iter().flatten().sum::<i64>() / 1000)
        .unwrap_or(0)
}

/// A day's water and caffeine (mL, mg).
pub fn water(cx: &Ctx<'_>, d: Date) -> (i64, i64) {
    let (a, b) = cx.bounds(d);
    let list: Vec<(i64, i64)> = cx
        .snap
        .waters
        .iter()
        .filter(|(_, w)| w.time >= a && w.time < b)
        .map(|(_, w)| (w.ml, w.caffeine_mg))
        .collect();
    health::water::totals(&list)
}

/// A day's food.
pub fn eaten(cx: &Ctx<'_>, d: Date) -> health::model::Nutrients {
    let (a, b) = cx.bounds(d);
    health::food::total(
        cx.snap
            .entries
            .iter()
            .map(|(_, e)| e)
            .filter(|e| e.time >= a && e.time < b),
    )
}

/// A day's move minutes.
pub fn move_minutes(cx: &Ctx<'_>, d: Date) -> i64 {
    let day = cx.bounds(d);
    let mut spans: Vec<health::moving::Span> = cx
        .snap
        .workouts
        .iter()
        .map(|(_, w)| w)
        .filter(|w| health::moving::counts(w.effort))
        .map(|w| health::moving::Span {
            start: w.start,
            end: w.start + w.duration_s * 1000,
        })
        .collect();
    for r in readings(cx, "exercise", d) {
        for s in &r.sessions {
            spans.push(health::moving::Span {
                start: s.start,
                end: s.end,
            });
        }
    }
    let (hours, _, _) = steps(cx, d);
    let stretches: Vec<(i64, i64, i64)> = hours
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let s = day.0 + i as i64 * health::HOUR;
            (s, s + health::HOUR, *n)
        })
        .collect();
    health::moving::move_minutes(&spans, &stretches, day)
}

/// A day's sleep (by source priority: the first source with sleep that day, else what the person logged).
pub fn sleep(cx: &Ctx<'_>, d: Date) -> (health::sleep::Night, String) {
    let day = cx.bounds(d);
    let naps = cx.s.bool("sleep.naps");
    for r in readings(cx, "sleep", d) {
        let sessions: Vec<health::sleep::Slept> = r
            .sessions
            .iter()
            .map(|s| health::sleep::Slept {
                start: s.start,
                end: s.end,
                source: r.source.clone(),
            })
            .collect();
        let night = health::sleep::night(&sessions, day, naps);
        if night.main.is_some() || !night.naps.is_empty() {
            return (night, from_words(r, cx.device));
        }
    }
    let mine: Vec<health::sleep::Slept> = cx
        .snap
        .sleeps
        .iter()
        .map(|(_, s)| health::sleep::Slept {
            start: s.start,
            end: s.end,
            source: "you".into(),
        })
        .collect();
    (health::sleep::night(&mine, day, naps), String::new())
}

/// The sleep stages of the day's main sleep, when its source recorded them.
pub fn stages(cx: &Ctx<'_>, d: Date) -> Option<[(String, i64); 4]> {
    let (night, _) = sleep(cx, d);
    let main = night.main?;
    let seg: Vec<(i64, i64, String)> = readings(cx, "sleep", d)
        .iter()
        .flat_map(|r| r.sessions.iter())
        .filter(|s| s.start < main.end && main.start < s.end)
        .flat_map(|s| s.stages.iter().cloned())
        .collect();
    if seg.is_empty() {
        return None;
    }
    Some(health::sleep::stages(&seg))
}

/// The latest value of a kind read (resting heart rate, heart rate, blood oxygen…): (value, second value, words).
pub fn latest(cx: &Ctx<'_>, what: &str) -> Option<(i64, Option<i64>, String, i64)> {
    cx.snap
        .readings
        .iter()
        .map(|(_, r)| r)
        .filter(|r| r.what == what)
        .flat_map(|r| {
            r.sessions.iter().filter_map(move |s| {
                s.value
                    .map(|v| (v, s.value2, from_words(r, cx.device), s.start))
            })
        })
        .max_by_key(|x| x.3)
}

/// Energy burned in the day's workouts (kJ), estimated where blank.
pub fn active_kj(cx: &Ctx<'_>, d: Date) -> i64 {
    let (a, b) = cx.bounds(d);
    let weight = cx.snap.last_weight_g();
    cx.snap
        .workouts
        .iter()
        .map(|(_, w)| w)
        .filter(|w| w.start >= a && w.start < b)
        .map(|w| {
            w.energy_kj
                .or_else(|| health::energy::estimate_kj(&w.kind, w.effort, w.duration_s, weight))
                .unwrap_or(0)
        })
        .sum()
}

/// A workout's name ("Walk", or the person's own words for Other).
pub fn workout_name(wk: &Workout) -> String {
    if wk.kind == "other" && !wk.own_name.is_empty() {
        return wk.own_name.clone();
    }
    w(&format!("hl_w_{}", wk.kind))
}

/// How many days in a row up to `d` reached a goal (today counts once reached).
pub fn run_of(_cx: &Ctx<'_>, d: Date, f: &dyn Fn(Date) -> (i64, i64)) -> i64 {
    let days: Vec<(i64, i64)> = (0..60)
        .rev()
        .map(|i| f(health::day::add_days(d, -i)))
        .collect();
    let n = health::streak::run(&days);
    if n == 0 {
        // today not reached yet: the run up to yesterday still stands
        let before: Vec<(i64, i64)> = days
            .get(..days.len().saturating_sub(1))
            .unwrap_or(&[])
            .to_vec();
        return health::streak::run(&before);
    }
    n
}

// ---------------------------------------------------------------- rings

fn at(turn: f64, r: f64) -> (f64, f64) {
    let a = turn * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
    (50.0 + r * a.cos(), 50.0 + r * a.sin())
}

/// A filled arc between radius `outer` and `inner`, from `from` to `to` turns (clockwise from the top).
pub fn arc(from: f64, to: f64, outer: f64, inner: f64) -> String {
    if to - from >= 0.9999 {
        return format!(
            "{} {}",
            arc(0.0, 0.5, outer, inner),
            arc(0.5, 1.0, outer, inner)
        );
    }
    if to <= from {
        return String::new();
    }
    let large = i32::from(to - from > 0.5);
    let (x0, y0) = at(from, outer);
    let (x1, y1) = at(to, outer);
    let (x2, y2) = at(to, inner);
    let (x3, y3) = at(from, inner);
    format!(
        "M {x0:.2} {y0:.2} A {outer} {outer} 0 {large} 1 {x1:.2} {y1:.2} L {x2:.2} {y2:.2} A {inner} {inner} 0 {large} 0 {x3:.2} {y3:.2} Z"
    )
}

/// Rings, outermost first: each (fraction of its goal, colour number). A goal passed shows a full ring.
pub fn rings(list: &[(f64, i32)]) -> Vec<RingPath> {
    let mut out = Vec::new();
    for (i, (f, colour)) in list.iter().take(3).enumerate() {
        let outer = 50.0 - i as f64 * 15.0;
        let inner = outer - 11.0;
        out.push((arc(0.0, 1.0, outer, inner), *colour, true));
        let f = f.clamp(0.0, 1.0);
        if f > 0.0 {
            out.push((arc(0.0, f.min(0.9999), outer, inner), *colour, false));
        }
    }
    out
}

fn frac(v: i64, goal: i64) -> f64 {
    if goal <= 0 {
        0.0
    } else {
        v as f64 / goal as f64
    }
}

/// A ring's figures for the day: (fraction, colour, legend).
pub fn ring_for(cx: &Ctx<'_>, which: &str, d: Date) -> Option<(f64, i32, String)> {
    Some(match which {
        "steps" => {
            let (_, total, _) = steps(cx, d);
            let goal = cx.goal("goal.steps", d);
            (
                frac(total, goal),
                0,
                fill("hl_ring_steps", &[&cx.n(total), &cx.n(goal)]),
            )
        }
        "move" => {
            let m = move_minutes(cx, d);
            let goal = cx.goal("goal.move_min", d);
            (
                frac(m, goal),
                1,
                fill("hl_ring_move", &[&m.to_string(), &goal.to_string()]),
            )
        }
        "water" => {
            let (ml, _) = water(cx, d);
            let goal = cx.goal("goal.water_ml", d);
            (
                frac(ml, goal),
                2,
                fill(
                    "hl_ring_water",
                    &[
                        &health::units::litres_exact(ml),
                        &health::units::litres_text(goal),
                    ],
                ),
            )
        }
        "sleep" => {
            let (night, _) = sleep(cx, d);
            let goal = cx.goal("goal.sleep_min", d);
            (
                frac(night.total_min, goal),
                3,
                fill(
                    "hl_ring_sleep",
                    &[&hours_min(night.total_min), &hours_min(goal)],
                ),
            )
        }
        "energy" => {
            let kj = eaten(cx, d).energy_kj.unwrap_or(0);
            let goal = cx.goal("goal.energy_kj", d);
            (
                frac(kj, goal),
                5,
                fill(
                    "hl_ring_energy",
                    &[&cx.energy_n(kj), &cx.energy_n(goal), cx.energy_unit()],
                ),
            )
        }
        "active" => {
            let kj = active_kj(cx, d);
            (
                0.0_f64.max(frac(kj, 2000)),
                4,
                format!("{} {}", w("hl_active_energy"), cx.energy(kj)),
            )
        }
        _ => return None,
    })
}

// ---------------------------------------------------------------- the screens

/// The cards Edit Today keeps: (card, large, on).
pub fn today_cards(s: &Settings) -> Vec<(String, bool, bool)> {
    s.get("today.cards")
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|c| {
                    Some((
                        c.get("card")?.as_str()?.to_string(),
                        c.get("large")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(false),
                        c.get("on")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or(false),
                    ))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// A card's name.
pub fn card_name(card: &str) -> String {
    w(match card {
        "water" => "hl_water",
        "food" => "hl_food",
        "sleep" => "hl_sleep",
        "weight" => "hl_weight",
        "resting_heart" => "hl_resting_heart",
        "workouts" => "hl_workouts",
        "caffeine" => "hl_caffeine",
        "oxygen" => "hl_oxygen",
        "pressure" => "hl_pressure",
        "cycle" => "hl_cycle",
        "fasting" => "hl_fasting",
        other => other,
    })
}

/// A ring's name.
pub fn ring_name(ring: &str) -> String {
    w(match ring {
        "steps" => "hl_steps",
        "move" => "hl_move_minutes",
        "water" => "hl_water",
        "energy" => "hl_energy",
        "sleep" => "hl_sleep",
        "active" => "hl_active_energy",
        other => other,
    })
}

/// The rings Today can show.
pub const RINGS: [&str; 6] = ["steps", "move", "water", "energy", "sleep", "active"];

fn rings_item(cx: &Ctx<'_>, which: &[String], d: Date) -> Item {
    let figures: Vec<(f64, i32, String)> = which
        .iter()
        .take(3)
        .filter_map(|r| ring_for(cx, r, d))
        .collect();
    let list: Vec<(f64, i32)> = figures.iter().map(|(f, c, _)| (*f, *c)).collect();
    Item {
        kind: Kind::Rings,
        title: figures
            .iter()
            .map(|f| f.2.clone())
            .collect::<Vec<_>>()
            .join(". "),
        labels: figures.iter().map(|f| f.2.clone()).collect(),
        heights: figures.iter().map(|f| f.1 as f32).collect(),
        paths: rings(&list),
        fraction: -1.0,
        chosen: -1,
        ..Item::default()
    }
}

fn weight_text(g: i64) -> String {
    fill("hl_weight_card", &[&health::units::kg_text(g)])
}

fn weight_trend(cx: &Ctx<'_>) -> String {
    let now_g = cx.snap.last_weight_g();
    let week_ago = cx.now - 7 * health::DAY;
    let then = cx
        .snap
        .weights
        .iter()
        .rev()
        .find(|(_, w)| w.time <= week_ago && w.weight_g.is_some())
        .and_then(|(_, w)| w.weight_g);
    match (now_g, then) {
        (Some(a), Some(b)) if a < b => fill("hl_down_week", &[&health::units::kg_text(b - a)]),
        (Some(a), Some(b)) if a > b => fill("hl_up_week", &[&health::units::kg_text(a - b)]),
        _ => String::new(),
    }
}

/// The cycle's figures today, when Cycle is on and there's enough logged.
pub fn cycle_estimate(cx: &Ctx<'_>) -> Option<health::cycle::Estimate> {
    let logged: Vec<health::cycle::Logged> = cx
        .snap
        .cycle
        .iter()
        .filter_map(|(_, c)| {
            Some(health::cycle::Logged {
                date: health::day::parse_key(&c.date)?,
                flow: c.flow.clone().unwrap_or_else(|| "none".into()),
                test: c.ovulation_test.clone().unwrap_or_default(),
            })
        })
        .collect();
    let usual = health::cycle::Usual {
        period: cx.s.int("cycle.period_len").unwrap_or(5),
        cycle: cx.s.int("cycle.cycle_len").unwrap_or(28),
        paused: cx.s.text("cycle.pause") != "off",
    };
    health::cycle::estimate(&logged, usual, cx.today())
}

/// Today (handover §5.4).
pub fn today(cx: &Ctx<'_>) -> Screen {
    let d = cx.today();
    let mut items = vec![rings_item(cx, &cx.s.list("today.rings"), d)];
    for (card, large, on) in today_cards(cx.s) {
        if !on {
            continue;
        }
        if let Some(i) = today_card(cx, &card, large, d) {
            items.push(i);
        }
    }
    items.push(Item::button(&w("hl_edit_today"), "page:edit_today"));
    let mut menu = vec![
        ("form:food".to_string(), w("hl_menu_food")),
        ("form:water_other".to_string(), w("hl_menu_water")),
        ("form:workout".to_string(), w("hl_menu_workout")),
        ("form:weight".to_string(), w("hl_menu_weight")),
        ("form:sleep".to_string(), w("hl_menu_sleep")),
    ];
    if cx.s.bool("cycle.on") {
        menu.push(("form:cycle_day".into(), w("hl_menu_cycle")));
    }
    if cx.s.bool("fast.on") && cx.snap.running_fast().is_none() {
        menu.push(("fast:start".into(), w("hl_menu_fast")));
    }
    Screen {
        title: w("hl_today"),
        line: day_words(d),
        items,
        menu,
        add: "menu".into(),
        pinned: None,
    }
}

fn today_card(cx: &Ctx<'_>, card: &str, large: bool, d: Date) -> Option<Item> {
    let small = |title: String, line: String, id: &str| Some(Item::row(&title, &line, "", id));
    match card {
        "water" => {
            let (ml, _) = water(cx, d);
            let goal = cx.goal("goal.water_ml", d);
            let title = fill("hl_water_card", &[&cx.n(ml), &cx.n(goal)]);
            if !large {
                return small(title, String::new(), "open:water");
            }
            let mut b: Vec<(String, String)> = cx
                .snap
                .drinks
                .iter()
                .take(2)
                .enumerate()
                .map(|(i, (_, dr))| {
                    (
                        fill("hl_add_ml", &[&cx.n(dr.default_ml)]),
                        format!("drink:{i}"),
                    )
                })
                .collect();
            b.push((w("hl_add_other"), "form:water_other".into()));
            Some(
                Item::card(&title, "", "", "open:water")
                    .bar(frac(ml, goal) as f32, 2)
                    .buttons(b),
            )
        }
        "food" => {
            let n = eaten(cx, d);
            let kj = n.energy_kj.unwrap_or(0);
            let goal = cx.goal("goal.energy_kj", d);
            let title = fill(
                "hl_food_card",
                &[&cx.energy_n(kj), &cx.energy_n(goal), cx.energy_unit()],
            );
            let g = |mg: Option<i64>| ((mg.unwrap_or(0) + 500) / 1000).to_string();
            let line = format!(
                "{} · {}",
                fill(
                    "hl_food_left",
                    &[&cx.energy_n((goal - kj).max(0)), cx.energy_unit()]
                ),
                fill(
                    "hl_macros",
                    &[&g(n.protein_mg), &g(n.carb_mg), &g(n.fat_mg)]
                )
            );
            if !large {
                return small(title, line, "tab:1");
            }
            Some(Item::card(&title, "", &line, "tab:1").bar(frac(kj, goal) as f32, 5))
        }
        "sleep" => {
            let (night, from) = sleep(cx, d);
            let main = night.main.as_ref();
            let title = fill("hl_last_night", &[&hours_min(night.total_min)]);
            let mut line = main
                .map(|m| {
                    fill(
                        "hl_sleep_times",
                        &[&clock(m.start, cx.tz), &clock(m.end, cx.tz)],
                    )
                })
                .unwrap_or_default();
            if !from.is_empty() {
                line = format!("{line} · {from}");
            }
            if large {
                Some(Item::card(&title, "", &line, "tab:3"))
            } else {
                small(title, line, "tab:3")
            }
        }
        "weight" => {
            let g = cx.snap.last_weight_g();
            let title = g.map(weight_text).unwrap_or_else(|| w("hl_weight"));
            let line = weight_trend(cx);
            Some(
                Item::card(&title, "", &line, "open:weight")
                    .buttons(vec![(w("hl_add"), "form:weight".into())]),
            )
        }
        "resting_heart" => {
            let (v, _, from, _) = latest(cx, "resting_heart")?;
            small(fill("hl_resting_line", &[&v.to_string()]), from, "tab:2")
        }
        "workouts" => {
            let (a, b) = cx.bounds(d);
            let list: Vec<&Workout> = cx
                .snap
                .workouts
                .iter()
                .map(|(_, w)| w)
                .filter(|w| w.start >= a && w.start < b)
                .collect();
            let minutes: i64 = list.iter().map(|w| w.duration_s / 60).sum();
            small(
                w("hl_workouts"),
                format!("{} · {}", list.len(), hours_min(minutes)),
                "tab:2",
            )
        }
        "caffeine" => {
            let (_, mg) = water(cx, d);
            small(
                fill("hl_caffeine_today", &[&mg.to_string()]),
                String::new(),
                "open:water",
            )
        }
        "oxygen" => {
            let (v, _, from, _) = latest(cx, "oxygen")?;
            small(format!("{} {}%", w("hl_oxygen"), (v + 5) / 10), from, "")
        }
        "pressure" => {
            let (top, bottom, from, _) = latest(cx, "pressure")?;
            small(
                format!("{} {}/{}", w("hl_pressure"), top, bottom.unwrap_or(0)),
                from,
                "",
            )
        }
        "cycle" => {
            if !cx.s.bool("cycle.on") || !cx.s.bool("cycle.on_today") {
                return None;
            }
            let e = cycle_estimate(cx);
            let (title, line) = match &e {
                Some(e) => (
                    fill("hl_cycle_card", &[&e.cycle_day.to_string()]),
                    fill(
                        "hl_cycle_next",
                        &[&health::cycle::days_to_next(e, cx.today()).to_string()],
                    ),
                ),
                None => (w("hl_cycle"), w("hl_log_last_period")),
            };
            Some(
                Item::card(&title, "", &line, "open:cycle")
                    .buttons(vec![(w("hl_log"), "form:cycle_day".into())]),
            )
        }
        "fasting" => {
            if !cx.s.bool("fast.on") {
                return None;
            }
            match cx.snap.running_fast() {
                Some((_, f)) => {
                    let len = health::fast::length_ms(f.start, f.end, cx.now);
                    let left = health::fast::left_ms(f.start, cx.now, f.plan_h);
                    Some(
                        Item::card(
                            &fill("hl_fasting_card", &[&health::fast::clock_text(len)]),
                            "",
                            &format!(
                                "{} · {}",
                                fill("hl_to_go", &[&hours_min(left / 60_000)]),
                                cx.s.text("fast.plan")
                            ),
                            "open:fasting",
                        )
                        .bar(frac(len, f.plan_h * health::HOUR) as f32, 1),
                    )
                }
                None => Some(
                    Item::card(
                        &w("hl_fasting"),
                        "",
                        &fill("hl_plan_line", &[&cx.s.text("fast.plan")]),
                        "open:fasting",
                    )
                    .buttons(vec![(w("hl_start_fast"), "fast:start".into())]),
                ),
            }
        }
        _ => None,
    }
}

/// Edit Today (handover §5.5), from the draft being edited: (rings, cards).
pub fn edit_today(cx: &Ctx<'_>, rings_on: &[String], cards: &[(String, bool, bool)]) -> Screen {
    let mut items = vec![Item::label(&w("hl_rings_label"))];
    items.push(Item {
        kind: Kind::Ticks,
        labels: RINGS.iter().map(|r| ring_name(r)).collect(),
        ids: RINGS.iter().map(|r| format!("ring:{r}")).collect(),
        ticks: RINGS
            .iter()
            .map(|r| rings_on.iter().any(|x| x == r))
            .collect(),
        fraction: -1.0,
        chosen: -1,
        ..Item::default()
    });
    items.push(Item::label(&w("hl_cards_label")));
    for (i, (card, large, on)) in cards.iter().enumerate() {
        let line = match card.as_str() {
            "cycle" if !cx.s.bool("cycle.on") => w("hl_only_cycle_on"),
            "fasting" if !cx.s.bool("fast.on") => w("hl_only_fasting_on"),
            "resting_heart" | "oxygen" | "pressure" if latest(cx, card).is_none() => {
                w("hl_no_data_yet")
            }
            _ => String::new(),
        };
        items.push(
            Item {
                kind: Kind::Switch,
                title: card_name(card),
                line,
                id: format!("card_on:{i}"),
                ticked: *on,
                fraction: -1.0,
                chosen: -1,
                ..Item::default()
            }
            .buttons(vec![
                (
                    w(if *large { "hl_large" } else { "hl_small" }),
                    format!("card_size:{i}"),
                ),
                (w("hl_move_earlier"), format!("card_up:{i}")),
                (w("hl_move_later"), format!("card_down:{i}")),
            ]),
        );
    }
    items.push(Item::note(&w("hl_edit_today_line")));
    Screen {
        title: w("hl_edit_today"),
        items,
        pinned: Some((w("save"), "edit_today:save".into())),
        ..Screen::default()
    }
}

/// Water (handover §5.6).
pub fn water_screen(cx: &Ctx<'_>) -> Screen {
    let d = cx.today();
    let (ml, mg) = water(cx, d);
    let goal = cx.goal("goal.water_ml", d);
    let ring = fill("hl_water_card", &[&cx.n(ml), &cx.n(goal)]);
    let mut items = vec![Item {
        kind: Kind::Rings,
        title: ring.clone(),
        labels: vec![ring],
        paths: rings(&[(frac(ml, goal), 2)]),
        fraction: -1.0,
        chosen: -1,
        ..Item::default()
    }];
    let run = run_of(cx, d, &|x| (water(cx, x).0, cx.goal("goal.water_ml", x)));
    let mut lines = vec![fill("hl_ml_to_go", &[&cx.n((goal - ml).max(0))])];
    if cx.s.bool("food.n.caffeine") {
        lines.push(fill("hl_caffeine_today", &[&mg.to_string()]));
    }
    if run > 1 {
        lines.push(fill("hl_days_in_row", &[&run.to_string()]));
    }
    // nothing drunk yet today: say how to add some (the page was blank)
    if ml == 0 {
        lines.push(w("hl_water_none"));
    }
    items.push(Item::note(&lines.join(" · ")));
    items.push(Item::label(&w("hl_your_drinks")));
    let mut b: Vec<(String, String)> = cx
        .snap
        .drinks
        .iter()
        .take(4)
        .enumerate()
        .map(|(i, (_, dr))| {
            (
                format!("{} {} mL", dr.name, cx.n(dr.default_ml)),
                format!("drink:{i}"),
            )
        })
        .collect();
    b.push((w("hl_add_other"), "form:water_other".into()));
    items.push(Item::chips(b, usize::MAX));
    items.push(Item::label(&w("hl_today")));
    let (a, z) = cx.bounds(d);
    for (id, x) in cx
        .snap
        .waters
        .iter()
        .filter(|(_, x)| x.time >= a && x.time < z)
        .rev()
    {
        let caf = if x.caffeine_mg > 0 {
            format!("{} mg {}", x.caffeine_mg, w("hl_caffeine").to_lowercase())
        } else {
            String::new()
        };
        items.push(Item::row(
            &format!("{} · {}", clock(x.time, cx.tz), x.drink),
            &caf,
            &format!("{} mL", cx.n(x.ml)),
            &format!("item:{id}"),
        ));
    }
    let every = cx.s.int("water.remind_every").unwrap_or(120);
    let remind = if cx.s.bool("water.remind_on") {
        fill(
            "hl_water_remind_line",
            &[
                &hours_min(every),
                &clock_of(cx.s.int("water.remind_from").unwrap_or(480) as i32),
                &clock_of(cx.s.int("water.remind_until").unwrap_or(1200) as i32),
            ],
        )
    } else {
        w("hl_off")
    };
    items.push(Item::row(&w("hl_reminders"), &remind, "", "settings:water"));
    Screen {
        title: w("hl_water"),
        items,
        menu: vec![
            ("page:drinks".into(), w("hl_edit_drinks")),
            ("settings:water".into(), w("hl_reminders")),
        ],
        add: "form:water_other".into(),
        ..Screen::default()
    }
}

/// The drinks (Edit drinks).
pub fn drinks(cx: &Ctx<'_>) -> Screen {
    let mut items: Vec<Item> = cx
        .snap
        .drinks
        .iter()
        .enumerate()
        .map(|(i, (_, d))| {
            let caf = if d.caffeine_mg > 0 {
                format!("{} mg", d.caffeine_mg)
            } else {
                String::new()
            };
            Item::row(
                &d.name,
                &caf,
                &format!("{} mL", cx.n(d.default_ml)),
                &format!("form:drink:{i}"),
            )
        })
        .collect();
    if cx.snap.drinks.len() < health::water::MOST_DRINKS {
        items.push(Item::button(&w("hl_add"), "form:drink"));
    }
    Screen {
        title: w("hl_edit_drinks"),
        items,
        ..Screen::default()
    }
}

fn g_text(mg: Option<i64>) -> String {
    health::units::grams_text(mg)
}

/// A nutrient row: its word, how to read it, its unit.
pub type NutrientRow = (
    &'static str,
    fn(&health::model::Nutrients) -> Option<i64>,
    &'static str,
);

/// The nutrients turned on, in Australian label order: (word, field reader, unit is mg).
pub fn nutrient_rows(s: &Settings) -> Vec<NutrientRow> {
    let mut v: Vec<NutrientRow> = Vec::new();
    if s.bool("food.n.label") {
        v.push(("hl_n_protein", |n| n.protein_mg, "g"));
        v.push(("hl_n_fat", |n| n.fat_mg, "g"));
    }
    if s.bool("food.n.satfat") {
        v.push(("hl_n_satfat", |n| n.satfat_mg, "g"));
    }
    if s.bool("food.n.label") {
        v.push(("hl_n_carb", |n| n.carb_mg, "g"));
        v.push(("hl_n_sugars", |n| n.sugars_mg, "g"));
        v.push(("hl_n_fibre", |n| n.fibre_mg, "g"));
        v.push(("hl_n_sodium", |n| n.sodium_mg, "mg"));
    }
    if s.bool("food.n.calcium") {
        v.push(("hl_n_calcium", |n| n.calcium_mg, "mg"));
    }
    if s.bool("food.n.iron") {
        v.push(("hl_n_iron", |n| n.iron_mg, "mg"));
    }
    if s.bool("food.n.potassium") {
        v.push(("hl_n_potassium", |n| n.potassium_mg, "mg"));
    }
    if s.bool("food.n.magnesium") {
        v.push(("hl_n_magnesium", |n| n.magnesium_mg, "mg"));
    }
    if s.bool("food.n.vitd") {
        v.push(("hl_n_vitd", |n| n.vitd_ug, "µg"));
    }
    if s.bool("food.n.b12") {
        v.push(("hl_n_b12", |n| n.b12_ug, "µg"));
    }
    if s.bool("food.n.caffeine") {
        v.push(("hl_n_caffeine", |n| n.caffeine_mg, "mg"));
    }
    v
}

/// A nutrient's amount in words.
pub fn amount_text(v: Option<i64>, unit: &str) -> String {
    // with its unit ("Protein, 19. 19" said nothing of grams or milligrams)
    match (unit, v) {
        (_, None) => "–".into(),
        ("g", v) => format!("{} g", g_text(v)),
        ("mg", v) => format!("{} mg", health::units::mg_text(v)),
        (_, Some(x)) => format!("{x} µg"),
    }
}

/// Food (handover §5.7) for the day `d`.
pub fn food(cx: &Ctx<'_>, d: Date) -> Screen {
    let n = eaten(cx, d);
    let kj = n.energy_kj.unwrap_or(0);
    let goal = cx.goal("goal.energy_kj", d);
    let today = cx.today();
    let mut items = vec![Item::chips(
        vec![
            ("‹".into(), "day:-1".into()),
            (
                if d == today {
                    w("hl_today")
                } else {
                    short_day(d)
                },
                "day:0".into(),
            ),
            ("›".into(), "day:1".into()),
        ],
        1,
    )];
    items.push(Item {
        kind: Kind::Search,
        title: w("hl_search_foods"),
        id: format!(
            "add_food:{}",
            health::food::meal_for(minute_now(cx), cx.s.meals().len())
        ),
        fraction: -1.0,
        chosen: -1,
        ..Item::default()
    });
    items.push(
        Item::stat(
            "",
            &fill(
                "hl_food_left",
                &[&cx.energy_n((goal - kj).max(0)), cx.energy_unit()],
            ),
            &fill("hl_eaten_goal", &[&cx.energy_n(kj), &cx.energy_n(goal)]),
            "",
        )
        .bar(frac(kj, goal) as f32, 5),
    );
    // what was eaten first, meal by meal (each opens to change or delete), then the day's nutrients (the meals were
    // below every nutrient, under the + and the bottom bar on a phone, and looked missing)
    let (a, b) = cx.bounds(d);
    for (i, meal) in cx.s.meals().iter().enumerate() {
        let list: Vec<&(String, health::model::Entry)> = cx
            .snap
            .entries
            .iter()
            .filter(|(_, e)| e.time >= a && e.time < b && usize::from(e.meal) == i)
            .collect();
        let total: i64 = list.iter().filter_map(|(_, e)| e.nutrients.energy_kj).sum();
        items.push(Item {
            value: if list.is_empty() {
                String::new()
            } else {
                cx.energy_n(total)
            },
            ..Item::label(meal)
        });
        if list.is_empty() {
            items.push(Item::button(
                &fill("hl_add_meal", &[&meal.to_lowercase()]),
                &format!("add_food:{i}"),
            ));
        }
        for (id, e) in list {
            items.push(Item::row(
                &e.name,
                &entry_amount(e),
                &cx.energy_n(e.nutrients.energy_kj.unwrap_or(0)),
                &format!("item:{id}"),
            ));
        }
    }
    items.push(Item::label(&w("hl_nutrients")));
    for (word, key, f) in [
        ("hl_protein", "goal.protein_g", n.protein_mg),
        ("hl_carbs", "goal.carb_g", n.carb_mg),
        ("hl_fat", "goal.fat_g", n.fat_mg),
    ] {
        let g = (f.unwrap_or(0) + 500) / 1000;
        let gg = cx.goal(key, d);
        items.push(
            Item::card(&w(word), &format!("{g} / {gg} g"), "", "").bar(frac(g, gg) as f32, 5),
        );
    }
    for (word, read, unit) in nutrient_rows(cx.s)
        .into_iter()
        .skip_while(|(k, _, _)| matches!(*k, "hl_n_protein" | "hl_n_fat"))
    {
        if matches!(word, "hl_n_carb") {
            continue;
        }
        items.push(Item::row(&w(word), "", &amount_text(read(&n), unit), ""));
    }
    let mut menu = vec![
        ("copy_yesterday".to_string(), w("hl_copy_yesterday")),
        ("form:quick".to_string(), w("hl_quick_add")),
        ("page:my_foods".to_string(), w("hl_my_foods_meals")),
    ];
    if cx.s.bool("fast.on") {
        menu.push(("open:fasting".into(), w("hl_fasting")));
    }
    Screen {
        title: w("hl_food"),
        line: day_words(d),
        items,
        menu,
        add: format!(
            "add_food:{}",
            health::food::meal_for(minute_now(cx), cx.s.meals().len())
        ),
        pinned: None,
    }
}

fn minute_now(cx: &Ctx<'_>) -> i32 {
    let z = health::day::zoned(cx.now, cx.tz);
    i32::from(z.hour()) * 60 + i32::from(z.minute())
}

/// An entry's amount in words ("2 biscuits · 30 g").
pub fn entry_amount(e: &health::model::Entry) -> String {
    if e.unit == "g" || e.unit == "mL" || e.unit.is_empty() {
        if e.grams > 0 {
            return format!(
                "{} {}",
                e.grams,
                if e.unit.is_empty() { "g" } else { &e.unit }
            );
        }
        return String::new();
    }
    let whole = if e.amount % 1000 == 0 {
        (e.amount / 1000).to_string()
    } else {
        format!("{:.1}", e.amount as f64 / 1000.0)
    };
    format!("{whole} {} · {} g", e.unit, e.grams)
}

/// A food found: (key, food, group).
pub type FoundFood = health::food::Found;

/// Add food (handover §5.8): what's found for `typed` under the chosen chip (0 Recent, 1 Favourites, 2 My foods,
/// 3 Meals), with the lists' results handed in.
pub fn add_food(
    cx: &Ctx<'_>,
    meal: usize,
    typed: &str,
    chip: usize,
    found: &[FoundFood],
    online_on: bool,
) -> Screen {
    let meals = cx.s.meals();
    let meal_name = meals.get(meal).cloned().unwrap_or_default();
    let mut items = vec![
        Item {
            kind: Kind::Search,
            title: w("hl_search_foods"),
            value: typed.into(),
            id: "search".into(),
            fraction: -1.0,
            chosen: -1,
            ..Item::default()
        },
        Item::chips(
            vec![
                (w("hl_recent"), "chip:0".into()),
                (w("hl_favourites"), "chip:1".into()),
                (w("hl_my_foods"), "chip:2".into()),
                (w("hl_meals"), "chip:3".into()),
            ],
            chip,
        ),
    ];
    let mut last_group = None;
    for f in found {
        if last_group != Some(f.group) {
            last_group = Some(f.group);
            let label = match f.group {
                health::food::Group::Recent => w("hl_recent"),
                health::food::Group::Mine => w("hl_my_foods"),
                health::food::Group::Australian => w("hl_australian_list"),
                health::food::Group::Online => w("hl_off_online"),
            };
            items.push(Item::label(&label));
        }
        let star = if cx.snap.favourites.iter().any(|(_, x)| x.key == f.key) {
            "★ "
        } else {
            ""
        };
        let serving = f
            .food
            .servings
            .first()
            .map(|s| format!("{} · {} g", s.name, s.amount))
            .unwrap_or_else(|| format!("100 {}", f.food.per));
        let per_serving = f
            .food
            .servings
            .first()
            .map(|s| health::food::for_grams(&f.food.per100, s.amount).energy_kj)
            .unwrap_or(f.food.per100.energy_kj);
        items.push(Item {
            kind: Kind::AddRow,
            title: format!("{star}{}", f.food.name),
            line: serving,
            value: cx.energy(per_serving.unwrap_or(0)),
            id: format!("food:{}", f.key),
            ids: vec![format!("eat:{}", f.key)],
            fraction: -1.0,
            chosen: -1,
            ..Item::default()
        });
    }
    if found.is_empty() && !typed.trim().is_empty() {
        items.push(Item::note(&fill("hl_nothing_found", &[typed.trim()])));
        items.push(Item::button(&w("hl_make_food"), "form:make_food"));
    }
    if !online_on && !typed.trim().is_empty() {
        items.push(Item::note(&w("hl_what_leaves")));
    }
    Screen {
        title: fill("hl_add_to", &[&meal_name.to_lowercase()]),
        items,
        menu: vec![
            ("scan".into(), w("hl_sc_scan")),
            ("scan_photo".into(), w("hl_barcode_photo")),
            ("form:make_food".into(), w("hl_make_food")),
        ],
        pinned: Some((w("hl_quick_add"), "form:quick".into())),
        ..Screen::default()
    }
}

/// What Add food finds on the phone (Recent, Favourites, My foods, Meals) for `typed` under `chip`.
pub fn found_here(cx: &Ctx<'_>, typed: &str, chip: usize) -> Vec<FoundFood> {
    use health::food::{matches, Found, Group};
    let mut v = Vec::new();
    match chip {
        1 => {
            for (_, f) in &cx.snap.favourites {
                if matches(&f.food, typed) {
                    v.push(Found {
                        group: Group::Mine,
                        key: f.key.clone(),
                        food: f.food.clone(),
                    });
                }
            }
        }
        2 => {
            for (id, f) in &cx.snap.foods {
                if matches(f, typed) {
                    v.push(Found {
                        group: Group::Mine,
                        key: format!("own:{id}"),
                        food: f.clone(),
                    });
                }
            }
        }
        3 => {
            for (id, m) in &cx.snap.meals {
                let food = health::model::Food {
                    name: m.name.clone(),
                    source: "meal".into(),
                    ..health::model::Food::default()
                };
                if matches(&food, typed) {
                    v.push(Found {
                        group: Group::Mine,
                        key: format!("meal:{id}"),
                        food,
                    });
                }
            }
        }
        _ => {
            let mut seen = std::collections::HashSet::new();
            for (id, e) in cx.snap.entries.iter().rev() {
                let key = if e.food.is_empty() {
                    format!("entry:{id}")
                } else {
                    e.food.clone()
                };
                if !seen.insert(key.clone()) || v.len() >= 30 {
                    continue;
                }
                let food = entry_food(e);
                if matches(&food, typed) {
                    v.push(Found {
                        group: Group::Recent,
                        key,
                        food,
                    });
                }
            }
            for (id, f) in &cx.snap.foods {
                if !typed.trim().is_empty() && matches(f, typed) {
                    v.push(Found {
                        group: Group::Mine,
                        key: format!("own:{id}"),
                        food: f.clone(),
                    });
                }
            }
        }
    }
    v
}

/// A food made back from something eaten (its copy: per 100 g from what was eaten).
pub fn entry_food(e: &health::model::Entry) -> health::model::Food {
    let g = e.grams.max(1);
    let scale = |v: Option<i64>| v.map(|x| (x * 100 + g / 2) / g);
    let n = &e.nutrients;
    health::model::Food {
        name: e.name.clone(),
        brand: e.brand.clone(),
        source: e.source.clone(),
        per100: health::model::Nutrients {
            energy_kj: scale(n.energy_kj),
            protein_mg: scale(n.protein_mg),
            fat_mg: scale(n.fat_mg),
            satfat_mg: scale(n.satfat_mg),
            carb_mg: scale(n.carb_mg),
            sugars_mg: scale(n.sugars_mg),
            fibre_mg: scale(n.fibre_mg),
            sodium_mg: scale(n.sodium_mg),
            ..health::model::Nutrients::default()
        },
        servings: vec![health::model::Serving {
            name: "serve".into(),
            amount: g,
        }],
        ..health::model::Food::default()
    }
}

/// Food detail (handover §5.9): the food, the amount chosen (thousandths of a serving, or grams when `unit` is the
/// last), the meal.
pub fn food_detail(
    cx: &Ctx<'_>,
    f: &health::model::Food,
    key: &str,
    unit: usize,
    amount: i64,
    meal: usize,
    editing: bool,
) -> Screen {
    let grams_unit = unit >= f.servings.len();
    let am = if grams_unit {
        health::food::Amount::Grams(amount)
    } else {
        health::food::Amount::Serving(
            f.servings
                .get(unit)
                .map(|s| s.name.clone())
                .unwrap_or_default(),
            amount,
        )
    };
    let grams = health::food::grams_of(f, &am);
    let n = health::food::for_grams(&f.per100, grams);
    let from = match f.source.as_str() {
        "afcd" => w("hl_from_afcd"),
        "off" => w("hl_from_off"),
        _ => w("hl_your_food"),
    };
    let amount_words = if grams_unit {
        format!("{grams} {}", f.per)
    } else {
        let whole = if amount % 1000 == 0 {
            (amount / 1000).to_string()
        } else {
            format!("{:.1}", amount as f64 / 1000.0)
        };
        format!(
            "{whole} / {} · {grams} {}",
            f.servings.get(unit).map(|s| s.name.as_str()).unwrap_or(""),
            f.per
        )
    };
    let mut units: Vec<(String, String)> = f
        .servings
        .iter()
        .enumerate()
        .map(|(i, s)| (s.name.clone(), format!("unit:{i}")))
        .collect();
    units.push((
        if f.per == "mL" {
            "mL".into()
        } else {
            "grams".into()
        },
        format!("unit:{}", f.servings.len()),
    ));
    let meals: Vec<(String, String)> =
        cx.s.meals()
            .into_iter()
            .enumerate()
            .map(|(i, m)| (m, format!("meal:{i}")))
            .collect();
    let mut items = vec![
        Item::card(&amount_words, "", "", "").buttons(vec![
            ("−".into(), "amt:-".into()),
            ("+".into(), "amt:+".into()),
        ]),
        Item::chips(units, unit),
        Item::label(&w("hl_meal")),
        Item::chips(meals, meal),
        Item::label(&w("hl_nutrition_info")),
        Item::row(
            &w("hl_n_energy"),
            &cx.energy(f.per100.energy_kj.unwrap_or(0)),
            &cx.energy(n.energy_kj.unwrap_or(0)),
            "",
        ),
    ];
    // the amount eaten on the right, and what 100 g has under the name, said as that
    for (word, read, u) in nutrient_rows(cx.s) {
        items.push(Item::row(
            &w(word),
            &fill("hl_in_100", &[&amount_text(read(&f.per100), u)]),
            &amount_text(read(&n), u),
            "",
        ));
    }
    items.push(Item::note(&format!(
        "{} · {}",
        w("hl_per_100"),
        if f.source == "off" {
            w("hl_label_order")
        } else {
            String::new()
        }
    )));
    let meal_name =
        cx.s.meals()
            .get(meal)
            .cloned()
            .unwrap_or_default()
            .to_lowercase();
    let mut menu = vec![(format!("fav:{key}"), w("hl_favourites"))];
    if f.source == "off" {
        menu.push((format!("report:{}", f.barcode), w("hl_report_off")));
    }
    Screen {
        title: f.name.clone(),
        line: if f.brand.is_empty() {
            from
        } else {
            format!("{} · {from}", f.brand)
        },
        items,
        menu,
        pinned: Some((
            if editing {
                w("save")
            } else {
                fill("hl_add_to", &[&meal_name])
            },
            "eat_now".into(),
        )),
        ..Screen::default()
    }
}

/// Move (handover §5.11).
pub fn move_screen(cx: &Ctx<'_>, d: Date) -> Screen {
    let (hours, total, from) = steps(cx, d);
    let goal = cx.goal("goal.steps", d);
    let run = run_of(cx, d, &|x| (steps(cx, x).1, cx.goal("goal.steps", x)));
    let ring = fill("hl_ring_steps", &[&cx.n(total), &cx.n(goal)]);
    let mut items = vec![Item {
        kind: Kind::Rings,
        title: ring.clone(),
        labels: vec![
            ring,
            if run > 1 {
                fill("hl_days_in_row", &[&run.to_string()])
            } else {
                from.clone()
            },
        ],
        paths: rings(&[(frac(total, goal), 0)]),
        fraction: -1.0,
        chosen: -1,
        ..Item::default()
    }];
    // no steps at all yet: where they come from (it showed zeros and nothing else)
    if total == 0 {
        items.push(Item::note(&w("hl_move_none")));
    }
    let (mm, estimate) = distance(cx, d);
    let km = format!("{:.1} km", mm as f64 / 1_000_000.0);
    items.push(Item::numbers(vec![
        (
            km,
            if estimate {
                format!("{} ({})", w("hl_distance"), w("hl_estimate"))
            } else {
                w("hl_distance")
            },
        ),
        (format!("{} min", move_minutes(cx, d)), w("hl_move_minutes")),
        (floors(cx, d).to_string(), w("hl_floors")),
    ]));
    let most = hours.iter().copied().max().unwrap_or(0).max(1);
    let heights: Vec<f32> = (0..24)
        .map(|i| *hours.get(i).unwrap_or(&0) as f32 / most as f32)
        .collect();
    let start = cx.s.day_start();
    let labels = vec![
        clock_of(start).replace(":00", ""),
        clock_of(start + 6 * 60).replace(":00", ""),
        clock_of(start + 12 * 60).replace(":00", ""),
        clock_of(start + 18 * 60).replace(":00", ""),
    ];
    let spoken = format!(
        "{}. {}",
        w("hl_steps_through_day"),
        fill("hl_ring_steps", &[&cx.n(total), &cx.n(goal)])
    );
    items.push(Item::bars(
        &w("hl_steps_through_day"),
        "",
        heights,
        labels,
        &spoken,
    ));
    items.push(Item::label(&w("hl_workouts")));
    let (a, b) = cx.bounds(d);
    for (id, wk) in cx
        .snap
        .workouts
        .iter()
        .filter(|(_, x)| x.start >= a && x.start < b)
    {
        let mut line = vec![clock(wk.start, cx.tz), hours_min(wk.duration_s / 60)];
        if let Some(mm) = wk.distance_mm {
            line.push(format!("{:.1} km", mm as f64 / 1_000_000.0));
        }
        line.push(w("hl_you"));
        items.push(Item::row(
            &workout_name(wk),
            &line.join(" · "),
            "",
            &format!("item:{id}"),
        ));
    }
    for r in readings(cx, "exercise", d) {
        for (i, s) in r.sessions.iter().enumerate() {
            let name = w(&format!(
                "hl_w_{}",
                if s.what.is_empty() { "other" } else { &s.what }
            ));
            let line = format!(
                "{} · {} · {}",
                clock(s.start, cx.tz),
                hours_min((s.end - s.start) / 60_000),
                from_words(r, cx.device)
            );
            items.push(Item::row(
                &name,
                &line,
                "",
                &format!("session:{}:{}:{i}", r.what, r.source),
            ));
        }
    }
    if let Some((v, _, from, _)) = latest(cx, "heart") {
        let rest = latest(cx, "resting_heart")
            .map(|x| format!(" · {} {}", w("hl_resting_heart"), x.0))
            .unwrap_or_default();
        items.push(Item::row(&format!("Heart rate {v}{rest}"), &from, "", ""));
    }
    Screen {
        title: w("hl_move"),
        line: day_words(d),
        items,
        menu: vec![
            ("form:workout".into(), w("hl_log_workout")),
            ("page:workouts".into(), w("hl_workouts_history")),
        ],
        add: "form:workout".into(),
        pinned: None,
    }
}

/// Sleep (handover §5.13).
pub fn sleep_screen(cx: &Ctx<'_>) -> Screen {
    let d = cx.today();
    let (night, from) = sleep(cx, d);
    let goal = cx.goal("goal.sleep_min", d);
    let mut line = night
        .main
        .as_ref()
        .map(|m| {
            fill(
                "hl_asleep_line",
                &[
                    &clock(m.start, cx.tz),
                    &clock(m.end, cx.tz),
                    &hours_min(goal),
                ],
            )
        })
        .unwrap_or_default();
    if !from.is_empty() {
        line = format!("{line} · {from}");
    }
    let mut items = vec![Item::stat(
        &w("hl_last_night").replace(" %1$s", ""),
        &hours_min(night.total_min),
        &line,
        "",
    )];
    if cx.s.bool("sleep.stages") {
        if let Some(st) = stages(cx, d) {
            items.push(Item::numbers(
                st.iter()
                    .map(|(name, min)| (hours_min(*min), w(&format!("hl_{name}"))))
                    .collect(),
            ));
        }
    }
    for n in &night.naps {
        items.push(Item::row(
            &fill(
                "hl_nap_row",
                &[
                    &clock(n.start, cx.tz),
                    &hours_min((n.end - n.start) / 60_000),
                ],
            ),
            "",
            "",
            "",
        ));
    }
    let week: Vec<(Date, i64)> = (0..7)
        .rev()
        .map(|i| {
            let x = health::day::add_days(d, -i);
            (x, sleep(cx, x).0.total_min)
        })
        .collect();
    let with: Vec<i64> = week.iter().map(|(_, m)| *m).filter(|m| *m > 0).collect();
    let avg = if with.is_empty() {
        0
    } else {
        with.iter().sum::<i64>() / with.len() as i64
    };
    let most = week
        .iter()
        .map(|(_, m)| *m)
        .max()
        .unwrap_or(0)
        .max(goal)
        .max(1);
    let mut bars = Item::bars(
        &fill("hl_this_week_avg", &[&hours_min(avg)]),
        "",
        week.iter().map(|(_, m)| *m as f32 / most as f32).collect(),
        week.iter()
            .map(|(x, _)| weekday_name(*x).get(..1).unwrap_or("").to_string())
            .collect(),
        &week
            .iter()
            .map(|(x, m)| format!("{} {}", weekday_name(*x), hours_min(*m)))
            .collect::<Vec<_>>()
            .join(", "),
    );
    bars.fraction = goal as f32 / most as f32;
    items.push(bars);
    let bed = cx.s.int("sleep.bed_time").unwrap_or(1335) as i32;
    items.push(Item::row(
        &w("hl_bedtime_reminder"),
        &if cx.s.bool("sleep.bed_remind") {
            clock_of(bed)
        } else {
            w("hl_off")
        },
        "",
        "settings:sleep",
    ));
    let any_sleep =
        !cx.snap.sleeps.is_empty() || cx.snap.readings.iter().any(|(_, r)| r.what == "sleep");
    if !any_sleep {
        items.push(Item::note(&w("hl_no_watch")));
    }
    Screen {
        title: w("hl_sleep"),
        line: w("hl_last_night").replace(" %1$s", ""),
        items,
        menu: vec![
            ("form:sleep".into(), w("hl_log_sleep")),
            ("page:sleeps".into(), w("hl_sleep_history")),
        ],
        add: "form:sleep".into(),
        pinned: None,
    }
}

/// A goal's day figure for Trends' month grid: (total, goal).
pub fn goal_day(cx: &Ctx<'_>, which: usize, d: Date) -> (i64, i64) {
    match which {
        1 => (move_minutes(cx, d), cx.goal("goal.move_min", d)),
        2 => (water(cx, d).0, cx.goal("goal.water_ml", d)),
        3 => (sleep(cx, d).0.total_min, cx.goal("goal.sleep_min", d)),
        4 => (
            eaten(cx, d).energy_kj.unwrap_or(0),
            cx.goal("goal.energy_kj", d),
        ),
        _ => (steps(cx, d).1, cx.goal("goal.steps", d)),
    }
}

/// A goal's amount in words, by its place in [`goal_names`].
fn goal_text(cx: &Ctx<'_>, which: usize, v: i64) -> String {
    match which {
        1 => format!("{v} min"),
        2 => format!("{} mL", cx.n(v)),
        3 => hours_min(v),
        4 => cx.energy(v),
        _ => cx.n(v),
    }
}

/// The goals Trends' month grid can show.
pub fn goal_names() -> Vec<String> {
    vec![
        w("hl_steps"),
        w("hl_move_minutes"),
        w("hl_water"),
        w("hl_sleep"),
        w("hl_energy"),
    ]
}

fn week_bars(
    cx: &Ctx<'_>,
    title: &str,
    days: &[Date],
    f: &dyn Fn(Date) -> i64,
    words: &dyn Fn(i64) -> String,
    goal: Option<i64>,
) -> Item {
    let vals: Vec<i64> = days.iter().map(|d| f(*d)).collect();
    let most = vals
        .iter()
        .copied()
        .max()
        .unwrap_or(0)
        .max(goal.unwrap_or(0))
        .max(1);
    let with: Vec<i64> = vals.iter().copied().filter(|v| *v > 0).collect();
    let avg = if with.is_empty() {
        0
    } else {
        with.iter().sum::<i64>() / with.len() as i64
    };
    let mut i = Item::bars(
        title,
        &fill("hl_average_day", &[&words(avg)]),
        vals.iter().map(|v| *v as f32 / most as f32).collect(),
        days.iter()
            .map(|d| weekday_name(*d).get(..1).unwrap_or("").to_string())
            .collect(),
        &format!(
            "{title}. {}",
            days.iter()
                .zip(&vals)
                .map(|(d, v)| format!("{} {}", weekday_name(*d), words(*v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    );
    if let Some(g) = goal {
        i.fraction = g as f32 / most as f32;
    }
    let _ = cx;
    i
}

/// Trends (handover §5.14): 0 Week, 1 Month (with the goal picked and the month shown), 2 Year.
pub fn trends(cx: &Ctx<'_>, range: usize, pick: usize, month: Date) -> Screen {
    let today = cx.today();
    let mut items = vec![Item::chips(
        vec![
            (w("hl_week"), "range:0".into()),
            (w("hl_month"), "range:1".into()),
            (w("hl_year"), "range:2".into()),
        ],
        range,
    )];
    let line;
    match range {
        1 => {
            line = format!("{} {}", month_name(month.month()), month.year());
            items.push(Item::chips(
                goal_names()
                    .into_iter()
                    .enumerate()
                    .map(|(i, n)| (n, format!("pick:{i}")))
                    .collect(),
                pick,
            ));
            items.push(Item::chips(
                vec![
                    ("‹".into(), "month:-1".into()),
                    ("›".into(), "month:1".into()),
                ],
                usize::MAX,
            ));
            let first = month.first_of_month();
            let days_in = i64::from(month.days_in_month());
            let lead = i64::from(first.weekday().to_monday_zero_offset());
            let mut cells: Vec<Cell> = (0..lead).map(|_| Cell::default()).collect();
            let mut list = Vec::new();
            for n in 0..days_in {
                let d = health::day::add_days(first, n);
                let (v, g) = if d > today {
                    (0, 0)
                } else {
                    goal_day(cx, pick, d)
                };
                list.push((v, g));
                let level = match health::streak::level(v, g) {
                    health::streak::Level::Reached => 3,
                    health::streak::Level::OverHalf => 2,
                    health::streak::Level::UnderHalf => 1,
                    _ => 0,
                };
                cells.push(Cell {
                    text: d.day().to_string(),
                    level: if d > today { 0 } else { level },
                    today: d == today,
                    spoken: fill(
                        "hl_day_spoken",
                        &[
                            &day_words(d),
                            &v.to_string(),
                            &health::streak::percent(v, g).to_string(),
                        ],
                    ),
                    // a day opens what was picked: its food for energy (it opened Food for every goal,
                    // Sleep's days too), else that goal's own screen
                    id: match pick {
                        4 => format!("day:{}", health::day::key(d)),
                        2 => "open:water".into(),
                        3 => "tab:3".into(),
                        _ => "tab:2".into(),
                    },
                });
            }
            items.push(Item {
                kind: Kind::Month,
                labels: ["M", "T", "W", "T", "F", "S", "S"]
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
                cells,
                fraction: -1.0,
                chosen: -1,
                ..Item::default()
            });
            items.push(Item::note(&format!(
                "{} · {} · {}",
                w("hl_reached"),
                w("hl_over_half"),
                w("hl_under_half")
            )));
            let past: Vec<(i64, i64)> = list
                .iter()
                .take(
                    if month.year() == today.year() && month.month() == today.month() {
                        today.day() as usize
                    } else {
                        list.len()
                    },
                )
                .copied()
                .collect();
            items.push(Item::numbers(vec![
                (
                    fill(
                        "hl_days_reached",
                        &[
                            &health::streak::reached_count(&past).to_string(),
                            &past.len().to_string(),
                        ],
                    ),
                    String::new(),
                ),
                (
                    fill(
                        // "1 day", not "1 days"
                        if health::streak::run(&past) == 1 {
                            "hl_longest_run_one"
                        } else {
                            "hl_longest_run"
                        },
                        &[
                            &health::streak::run(&past).to_string(),
                            &health::streak::best(&past).to_string(),
                        ],
                    ),
                    String::new(),
                ),
            ]));
        }
        2 => {
            line = today.year().to_string();
            // any of the goals, as the month has (the year had steps only)
            items.push(Item::chips(
                goal_names()
                    .into_iter()
                    .enumerate()
                    .map(|(i, n)| (n, format!("pick:{i}")))
                    .collect(),
                pick,
            ));
            let mut vals = Vec::new();
            let mut labels = Vec::new();
            for m in 1..=12i8 {
                let Ok(first) = Date::new(today.year(), m, 1) else {
                    continue;
                };
                let mut sum = 0i64;
                let mut n = 0i64;
                for k in 0..i64::from(first.days_in_month()) {
                    let d = health::day::add_days(first, k);
                    if d > today {
                        break;
                    }
                    let s = goal_day(cx, pick, d).0;
                    if s > 0 {
                        sum += s;
                        n += 1;
                    }
                }
                vals.push(if n > 0 { sum / n } else { 0 });
                labels.push(month_name(m).get(..1).unwrap_or("").to_string());
            }
            let most = vals.iter().copied().max().unwrap_or(0).max(1);
            items.push(Item::bars(
                goal_names().get(pick).map(String::as_str).unwrap_or(""),
                &w("hl_year"),
                vals.iter().map(|v| *v as f32 / most as f32).collect(),
                labels,
                &vals
                    .iter()
                    .map(|v| goal_text(cx, pick, *v))
                    .collect::<Vec<_>>()
                    .join(", "),
            ));
        }
        _ => {
            let days: Vec<Date> = (0..7)
                .rev()
                .map(|i| health::day::add_days(today, -i))
                .collect();
            line = format!(
                "{} – {}",
                short_day(*days.first().unwrap_or(&today)),
                short_day(today)
            );
            items.push(week_bars(
                cx,
                &w("hl_steps"),
                &days,
                &|d| steps(cx, d).1,
                &|v| cx.n(v),
                Some(cx.goal("goal.steps", today)),
            ));
            let weights: Vec<i64> = days
                .iter()
                .map(|d| {
                    let (_, b) = cx.bounds(*d);
                    cx.snap
                        .weights
                        .iter()
                        .rev()
                        .find(|(_, x)| x.time < b && x.weight_g.is_some())
                        .and_then(|(_, x)| x.weight_g)
                        .unwrap_or(0)
                })
                .collect();
            if weights.iter().any(|g| *g > 0) {
                let low = weights
                    .iter()
                    .copied()
                    .filter(|g| *g > 0)
                    .min()
                    .unwrap_or(0)
                    - 1000;
                let high = weights.iter().copied().max().unwrap_or(0).max(low + 1);
                items.push(Item::bars(
                    &w("hl_weight"),
                    &weight_trend(cx),
                    weights
                        .iter()
                        .map(|g| {
                            if *g > 0 {
                                (*g - low) as f32 / (high - low) as f32
                            } else {
                                0.0
                            }
                        })
                        .collect(),
                    days.iter()
                        .map(|d| weekday_name(*d).get(..1).unwrap_or("").to_string())
                        .collect(),
                    &weights
                        .iter()
                        .map(|g| health::units::kg_text(*g))
                        .collect::<Vec<_>>()
                        .join(", "),
                ));
            }
            items.push(week_bars(
                cx,
                &w("hl_water"),
                &days,
                &|d| water(cx, d).0,
                &|v| format!("{} mL", cx.n(v)),
                Some(cx.goal("goal.water_ml", today)),
            ));
            items.push(week_bars(
                cx,
                &w("hl_sleep"),
                &days,
                &|d| sleep(cx, d).0.total_min,
                &hours_min,
                Some(cx.goal("goal.sleep_min", today)),
            ));
            // energy and move minutes always (they only showed once there was something, so a new week had none)
            items.push(week_bars(
                cx,
                &w("hl_energy"),
                &days,
                &|d| eaten(cx, d).energy_kj.unwrap_or(0),
                &|v| cx.energy(v),
                Some(cx.goal("goal.energy_kj", today)),
            ));
            items.push(week_bars(
                cx,
                &w("hl_move_minutes"),
                &days,
                &|d| move_minutes(cx, d),
                &|v| format!("{v} min"),
                Some(cx.goal("goal.move_min", today)),
            ));
        }
    }
    Screen {
        title: w("hl_trends"),
        line,
        items,
        ..Screen::default()
    }
}

/// You (handover §5.15).
pub fn you(cx: &Ctx<'_>, joined_as: Option<&str>) -> Screen {
    let y = &cx.snap.you;
    let unset = || "–".to_string();
    let mut items = vec![Item::stat(
        &y.name,
        "",
        joined_as
            .map(|n| format!("Plenty Family · as {n}"))
            .unwrap_or_default()
            .as_str(),
        "",
    )];
    items.push(Item::label(&w("hl_details")));
    items.push(Item::row(
        &w("hl_your_name"),
        if joined_as.is_some() {
            "From Plenty Connect"
        } else {
            ""
        },
        &y.name,
        "form:you",
    ));
    items.push(Item::row(
        &w("hl_birthday"),
        "",
        &y.birthday.clone().unwrap_or_else(unset),
        "form:you",
    ));
    items.push(Item::row(
        &w("hl_sex"),
        "",
        &y.sex.clone().map(|s| words_of(&s)).unwrap_or_else(unset),
        "form:you",
    ));
    items.push(Item::row(
        &w("hl_gender"),
        "",
        &y.gender.clone().map(|s| words_of(&s)).unwrap_or_else(unset),
        "form:you",
    ));
    items.push(Item::row(
        &w("hl_height"),
        "",
        &y.height_mm
            .map(|h| format!("{} cm", (h + 5) / 10))
            .unwrap_or_else(unset),
        "form:you",
    ));
    items.push(Item::label(&w("hl_body")));
    items.push(Item::row(
        &w("hl_weight"),
        &weight_trend(cx),
        &cx.snap
            .last_weight_g()
            .map(health::units::kg_text)
            .map(|t| format!("{t} kg"))
            .unwrap_or_else(unset),
        "open:weight",
    ));
    let fat = latest(cx, "body_fat")
        .map(|(v, _, from, _)| (format!("{:.1}%", v as f64 / 10.0), from))
        .or_else(|| {
            cx.snap.weights.iter().rev().find_map(|(_, x)| {
                x.body_fat_pm
                    .map(|v| (format!("{:.1}%", v as f64 / 10.0), String::new()))
            })
        });
    items.push(Item::row(
        &w("hl_body_fat"),
        &fat.clone().map(|f| f.1).unwrap_or_default(),
        &fat.map(|f| f.0).unwrap_or_else(unset),
        "form:weight",
    ));
    let waist = cx.snap.weights.iter().rev().find_map(|(_, x)| x.waist_mm);
    items.push(Item::row(
        &w("hl_waist"),
        "",
        &waist
            .map(|m| format!("{} cm", (m + 5) / 10))
            .unwrap_or_else(unset),
        "form:weight",
    ));
    items.push(Item::label(&w("hl_worked_out")));
    let typed = y.step_length_mm.filter(|v| *v > 0);
    let len = health::steps::step_length_mm(y.height_mm, typed);
    items.push(Item::row(
        &w("hl_step_length"),
        &if typed.is_some() {
            String::new()
        } else {
            w("hl_from_height")
        },
        &len.map(|l| format!("{} cm", (l + 5) / 10))
            .unwrap_or_else(unset),
        "form:you",
    ));
    if let Some((v, _, from, _)) = latest(cx, "resting_heart") {
        items.push(Item::row(&w("hl_resting_heart"), &from, &v.to_string(), ""));
    }
    items.push(Item::note(&w("hl_privacy_card")));
    Screen {
        title: w("hl_you"),
        items,
        menu: vec![("form:you".into(), w("hl_change"))],
        ..Screen::default()
    }
}

/// Sex and gender's words for a kept value (`female`… or the person's own words).
pub fn words_of(v: &str) -> String {
    match v {
        "female" => w("hl_female"),
        "male" => w("hl_male"),
        "intersex" => w("hl_intersex"),
        "woman" => w("hl_woman"),
        "man" => w("hl_man"),
        "nonbinary" => w("hl_nonbinary"),
        other => other.to_string(),
    }
}

/// Weight history.
pub fn weights(cx: &Ctx<'_>) -> Screen {
    let list: Vec<&(String, health::model::Weight)> = cx
        .snap
        .weights
        .iter()
        .filter(|(_, x)| x.weight_g.is_some())
        .collect();
    let last: Vec<i64> = list
        .iter()
        .rev()
        .take(12)
        .rev()
        .filter_map(|(_, x)| x.weight_g)
        .collect();
    let mut items = Vec::new();
    if !last.is_empty() {
        let low = last.iter().copied().min().unwrap_or(0) - 1000;
        let high = last.iter().copied().max().unwrap_or(0).max(low + 1);
        items.push(Item::bars(
            &w("hl_weight"),
            &weight_trend(cx),
            last.iter()
                .map(|g| (*g - low) as f32 / (high - low) as f32)
                .collect(),
            Vec::new(),
            &last
                .iter()
                .map(|g| health::units::kg_text(*g))
                .collect::<Vec<_>>()
                .join(", "),
        ));
    }
    if list.is_empty() {
        items.push(Item::note(&w("hl_weights_none")));
    }
    for (id, x) in list.iter().rev() {
        let d = health::day::day_of(x.time, cx.tz, cx.s.day_start());
        items.push(Item::row(
            &format!("{} kg", health::units::kg_text(x.weight_g.unwrap_or(0))),
            &format!("{} · {}", short_day(d), clock(x.time, cx.tz)),
            "",
            &format!("item:{id}"),
        ));
    }
    Screen {
        title: w("hl_weight_history"),
        items,
        add: "form:weight".into(),
        ..Screen::default()
    }
}

/// Cycle (handover §5.16), with the month `month` shown.
pub fn cycle(cx: &Ctx<'_>, month: Date) -> Screen {
    let today = cx.today();
    let e = cycle_estimate(cx);
    let mut items = Vec::new();
    let paused = cx.s.text("cycle.pause") != "off";
    if paused {
        items.push(Item::note(&w("hl_paused")));
    } else if let Some(e) = &e {
        let ring = fill(
            "hl_day_of",
            &[&e.cycle_day.to_string(), &e.cycle_len.to_string()],
        );
        items.push(Item {
            kind: Kind::Rings,
            title: ring.clone(),
            labels: vec![ring],
            paths: rings(&[(frac(e.cycle_day, e.cycle_len), 6)]),
            fraction: -1.0,
            chosen: -1,
            ..Item::default()
        });
        let days = health::cycle::days_to_next(e, today);
        let around = if e.next.0 == e.next.1 {
            fill("hl_around", &[&short_day(e.next.0)])
        } else {
            fill(
                "hl_around_range",
                &[&short_day(e.next.0), &short_day(e.next.1)],
            )
        };
        items.push(Item::stat(
            &w("hl_next_period"),
            &fill("hl_in_about", &[&days.to_string()]),
            &around,
            "",
        ));
        if cx.s.bool("cycle.fertile") || cx.s.text("cycle.purpose") == "baby" {
            items.push(Item::stat(
                &w("hl_fertile_days"),
                &fill(
                    "hl_about_range",
                    &[&short_day(e.fertile.0), &short_day(e.fertile.1)],
                ),
                "",
                "",
            ));
        }
    } else {
        items.push(Item::note(&w("hl_log_last_period")));
        items.push(Item::button(&w("hl_log_period"), "form:cycle_day"));
    }
    items.push(Item::chips(
        vec![
            ("‹".into(), "month:-1".into()),
            (
                format!("{} {}", month_name(month.month()), month.year()),
                "month:0".into(),
            ),
            ("›".into(), "month:1".into()),
        ],
        1,
    ));
    let first = month.first_of_month();
    let lead = i64::from(first.weekday().to_monday_zero_offset());
    let mut cells: Vec<Cell> = (0..lead).map(|_| Cell::default()).collect();
    for n in 0..i64::from(month.days_in_month()) {
        let d = health::day::add_days(first, n);
        let key = health::day::key(d);
        let logged = cx
            .snap
            .cycle
            .iter()
            .find(|(_, c)| c.date == key)
            .map(|(_, c)| c);
        let period = logged
            .and_then(|c| c.flow.as_deref())
            .is_some_and(|f| matches!(f, "light" | "medium" | "heavy" | "spotting"));
        let (expected, fertile) = match (&e, paused) {
            (Some(e), false) => (
                health::cycle::expected(e, d),
                d >= e.fertile.0
                    && d <= e.fertile.1
                    && (cx.s.bool("cycle.fertile") || cx.s.text("cycle.purpose") == "baby"),
            ),
            _ => (false, false),
        };
        let level = if period {
            4
        } else if expected {
            5
        } else if fertile {
            6
        } else {
            0
        };
        let what = match level {
            4 => w("hl_period"),
            5 => w("hl_expected"),
            6 => w("hl_fertile_est"),
            _ => String::new(),
        };
        cells.push(Cell {
            text: d.day().to_string(),
            level,
            today: d == today,
            spoken: if what.is_empty() {
                day_words(d)
            } else {
                format!("{}, {what}", day_words(d))
            },
            id: format!("cycle_day:{key}"),
        });
    }
    items.push(Item {
        kind: Kind::Month,
        labels: ["M", "T", "W", "T", "F", "S", "S"]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        cells,
        fraction: -1.0,
        chosen: -1,
        ..Item::default()
    });
    items.push(Item::note(&format!(
        "{} · {} · {}",
        w("hl_period"),
        w("hl_expected"),
        w("hl_fertile_est")
    )));
    let logged: Vec<health::cycle::Logged> = cx
        .snap
        .cycle
        .iter()
        .filter_map(|(_, c)| {
            Some(health::cycle::Logged {
                date: health::day::parse_key(&c.date)?,
                flow: c.flow.clone().unwrap_or_else(|| "none".into()),
                test: c.ovulation_test.clone().unwrap_or_default(),
            })
        })
        .collect();
    let starts = health::cycle::starts(&logged);
    let lens: Vec<i64> = starts
        .windows(2)
        .filter_map(|p| Some(health::day::days_between(*p.first()?, *p.get(1)?)))
        .collect();
    let last6: Vec<i64> = lens.iter().rev().take(6).rev().copied().collect();
    if !last6.is_empty() {
        let avg = last6.iter().sum::<i64>() / last6.len() as i64;
        let most = last6.iter().copied().max().unwrap_or(1).max(1);
        items.push(Item::bars(
            &fill("hl_last_cycles", &[&last6.len().to_string()]),
            &fill(
                "hl_cycles_avg",
                &[
                    &avg.to_string(),
                    &cx.s.int("cycle.period_len").unwrap_or(5).to_string(),
                ],
            ),
            last6.iter().map(|v| *v as f32 / most as f32).collect(),
            last6.iter().map(|v| v.to_string()).collect(),
            &last6
                .iter()
                .map(|v| format!("{v} days"))
                .collect::<Vec<_>>()
                .join(", "),
        ));
    }
    items.push(Item::note(&w("hl_cycle_info")));
    Screen {
        title: w("hl_cycle"),
        line: day_words(today),
        items,
        menu: vec![
            ("settings:cycle".into(), w("settings")),
            ("cycle_report".into(), w("hl_cycle_report")),
        ],
        add: "form:cycle_day".into(),
        pinned: None,
    }
}

/// Fasting (handover §5.18).
pub fn fasting(cx: &Ctx<'_>) -> Screen {
    let plan = cx.s.text("fast.plan");
    let mut items = Vec::new();
    match cx.snap.running_fast() {
        Some((_, f)) => {
            let len = health::fast::length_ms(f.start, f.end, cx.now);
            let left = health::fast::left_ms(f.start, cx.now, f.plan_h);
            let ring = fill("hl_fasting_for", &[&health::fast::clock_text(len)]);
            items.push(Item {
                kind: Kind::Rings,
                title: ring.clone(),
                labels: vec![ring, fill("hl_to_go", &[&hours_min(left / 60_000)])],
                paths: rings(&[(frac(len, f.plan_h * health::HOUR), 1)]),
                fraction: -1.0,
                chosen: -1,
                ..Item::default()
            });
            items.push(Item::note(&format!(
                "{} · {}",
                fill("hl_started_at", &[&clock(f.start, cx.tz)]),
                fill(
                    "hl_ends_at",
                    &[&clock(f.start + f.plan_h * health::HOUR, cx.tz)]
                )
            )));
            items.push(Item::button(&w("hl_end_fast"), "fast:end"));
        }
        None => items.push(Item::main(&w("hl_start_fast"), "fast:start")),
    }
    let today = cx.today();
    let plan_h = health::fast::plan_hours(&plan).unwrap_or(16);
    let days: Vec<Date> = (0..7)
        .rev()
        .map(|i| health::day::add_days(today, -i))
        .collect();
    let mut hours = Vec::new();
    let mut reached = 0;
    for d in &days {
        let (a, b) = cx.bounds(*d);
        let best = cx
            .snap
            .fasts
            .iter()
            .filter(|(_, f)| f.start >= a && f.start < b)
            .map(|(_, f)| health::fast::length_ms(f.start, f.end, cx.now))
            .max()
            .unwrap_or(0);
        if best >= plan_h * health::HOUR {
            reached += 1;
        }
        hours.push(best);
    }
    let most = hours
        .iter()
        .copied()
        .max()
        .unwrap_or(0)
        .max(plan_h * health::HOUR)
        .max(1);
    let mut bars = Item::bars(
        &fill(
            "hl_week_reached",
            &[&reached.to_string(), &plan_h.to_string()],
        ),
        "",
        hours.iter().map(|h| *h as f32 / most as f32).collect(),
        days.iter()
            .map(|d| weekday_name(*d).get(..1).unwrap_or("").to_string())
            .collect(),
        &days
            .iter()
            .zip(&hours)
            .map(|(d, h)| format!("{} {}", weekday_name(*d), hours_min(h / 60_000)))
            .collect::<Vec<_>>()
            .join(", "),
    );
    bars.fraction = (plan_h * health::HOUR) as f32 / most as f32;
    items.push(bars);
    items.push(Item::row(&w("hl_plan"), "", &plan, "settings:food"));
    items.push(Item::row(
        &w("hl_tell_done"),
        "",
        &if cx.s.bool("fast.tell_done") {
            w("hl_on")
        } else {
            w("hl_off")
        },
        "fast:tell",
    ));
    Screen {
        title: w("hl_fasting"),
        line: fill("hl_plan_line", &[&plan]),
        items,
        menu: vec![("settings:food".into(), w("settings"))],
        ..Screen::default()
    }
}

/// History pages: `workouts`, `sleeps`, `my_foods`.
pub fn history(cx: &Ctx<'_>, which: &str) -> Screen {
    let mut items = Vec::new();
    let title = match which {
        "workouts" => {
            for (id, wk) in cx.snap.workouts.iter().rev().take(100) {
                let d = health::day::day_of(wk.start, cx.tz, cx.s.day_start());
                items.push(Item::row(
                    &workout_name(wk),
                    &format!("{} · {}", short_day(d), hours_min(wk.duration_s / 60)),
                    "",
                    &format!("item:{id}"),
                ));
            }
            w("hl_workouts_history")
        }
        "sleeps" => {
            for (id, s) in cx.snap.sleeps.iter().rev().take(100) {
                let d = health::day::day_of(s.end, cx.tz, cx.s.day_start());
                items.push(Item::row(
                    &hours_min((s.end - s.start) / 60_000),
                    &format!(
                        "{} · {} – {}",
                        short_day(d),
                        clock(s.start, cx.tz),
                        clock(s.end, cx.tz)
                    ),
                    "",
                    &format!("item:{id}"),
                ));
            }
            w("hl_sleep_history")
        }
        _ => {
            items.push(Item::label(&w("hl_my_foods")));
            for (id, f) in &cx.snap.foods {
                items.push(Item::row(
                    &f.name,
                    &f.brand,
                    &cx.energy(f.per100.energy_kj.unwrap_or(0)),
                    &format!("item:{id}"),
                ));
            }
            items.push(Item::button(&w("hl_make_food"), "form:make_food"));
            items.push(Item::label(&w("hl_meals")));
            for (id, m) in &cx.snap.meals {
                items.push(Item::row(
                    &m.name,
                    &m.items.len().to_string(),
                    "",
                    &format!("item:{id}"),
                ));
            }
            w("hl_my_foods_meals")
        }
    };
    if items.is_empty() {
        items.push(Item::note(&w("plenty_bin_nothing")));
    }
    Screen {
        title,
        items,
        ..Screen::default()
    }
}

/// One record's own page: what it holds, Change (Health's own records) and Delete.
pub fn record(cx: &Ctx<'_>, id: &str, r: &health::model::Record) -> Screen {
    use health::model::Record;
    let mut items = Vec::new();
    let title = match r {
        Record::Water(x) => {
            items.push(Item::row(
                &x.drink,
                &clock(x.time, cx.tz),
                &format!("{} mL", cx.n(x.ml)),
                "",
            ));
            if x.caffeine_mg > 0 {
                items.push(Item::row(
                    &w("hl_caffeine"),
                    "",
                    &format!("{} mg", x.caffeine_mg),
                    "",
                ));
            }
            w("hl_water")
        }
        Record::Entry(e) => {
            items.push(Item::row(
                &e.name,
                &entry_amount(e),
                &cx.energy(e.nutrients.energy_kj.unwrap_or(0)),
                "",
            ));
            items.push(Item::row(
                &w("hl_meal"),
                "",
                &cx.s
                    .meals()
                    .get(usize::from(e.meal))
                    .cloned()
                    .unwrap_or_default(),
                "",
            ));
            items.push(Item::row(&w("hl_time"), "", &clock(e.time, cx.tz), ""));
            for (word, read, u) in nutrient_rows(cx.s) {
                items.push(Item::row(
                    &w(word),
                    "",
                    &amount_text(read(&e.nutrients), u),
                    "",
                ));
            }
            e.name.clone()
        }
        Record::Workout(x) => {
            items.push(Item::row(&w("hl_started"), "", &clock(x.start, cx.tz), ""));
            items.push(Item::row(
                &w("hl_how_long"),
                "",
                &hours_min(x.duration_s / 60),
                "",
            ));
            if let Some(mm) = x.distance_mm {
                items.push(Item::row(
                    &w("hl_distance"),
                    "",
                    &format!("{:.1} km", mm as f64 / 1_000_000.0),
                    "",
                ));
            }
            let est = health::energy::estimate_kj(
                &x.kind,
                x.effort,
                x.duration_s,
                cx.snap.last_weight_g(),
            );
            let (kj, is_est) = match x.energy_kj {
                Some(k) => (Some(k), false),
                None => (est, true),
            };
            if let Some(k) = kj {
                items.push(Item::row(
                    &w("hl_energy_used"),
                    if is_est { "estimate" } else { "" },
                    &cx.energy(k),
                    "",
                ));
            }
            items.push(Item::row(
                &w("hl_how_hard"),
                "",
                &w(match x.effort {
                    health::model::Effort::Easy => "hl_easy",
                    health::model::Effort::Moderate => "hl_moderate",
                    health::model::Effort::Hard => "hl_hard",
                }),
                "",
            ));
            if !x.notes.is_empty() {
                items.push(Item::note(&x.notes));
            }
            workout_name(x)
        }
        Record::Weight(x) => {
            if let Some(g) = x.weight_g {
                items.push(Item::row(
                    &w("hl_weight"),
                    "",
                    &format!("{} kg", health::units::kg_text(g)),
                    "",
                ));
            }
            if let Some(f) = x.body_fat_pm {
                items.push(Item::row(
                    &w("hl_body_fat"),
                    "",
                    &format!("{:.1}%", f as f64 / 10.0),
                    "",
                ));
            }
            if let Some(m) = x.waist_mm {
                items.push(Item::row(
                    &w("hl_waist"),
                    "",
                    &format!("{} cm", (m + 5) / 10),
                    "",
                ));
            }
            items.push(Item::row(
                &w("hl_time"),
                "",
                &format!(
                    "{} · {}",
                    short_day(health::day::day_of(x.time, cx.tz, 0)),
                    clock(x.time, cx.tz)
                ),
                "",
            ));
            if !x.note.is_empty() {
                items.push(Item::note(&x.note));
            }
            w("hl_weight")
        }
        Record::Sleep(x) => {
            items.push(Item::row(
                &w("hl_went_to_bed"),
                "",
                &clock(x.start, cx.tz),
                "",
            ));
            items.push(Item::row(&w("hl_woke_up"), "", &clock(x.end, cx.tz), ""));
            items.push(Item::row(
                &w("hl_sleep"),
                "",
                &hours_min((x.end - x.start) / 60_000),
                "",
            ));
            w(if x.nap { "hl_was_nap" } else { "hl_sleep" })
        }
        Record::Fast(f) => {
            items.push(Item::row(&w("hl_started"), "", &clock(f.start, cx.tz), ""));
            items.push(Item::row(
                &w("hl_fasting"),
                "",
                &hours_min(health::fast::length_ms(f.start, f.end, cx.now) / 60_000),
                "",
            ));
            w("hl_fasting")
        }
        Record::Food(f) => {
            items.push(Item::row(
                &w("hl_n_energy"),
                &w("hl_per_100"),
                &cx.energy(f.per100.energy_kj.unwrap_or(0)),
                "",
            ));
            f.name.clone()
        }
        Record::Meal(m) => m.name.clone(),
        _ => String::new(),
    };
    let changeable = matches!(
        r,
        Record::Water(_)
            | Record::Entry(_)
            | Record::Workout(_)
            | Record::Weight(_)
            | Record::Sleep(_)
            | Record::Food(_)
    );
    if changeable {
        items.push(Item::button(&w("hl_change"), &format!("edit:{id}")));
    }
    items.push(Item::danger(&w("delete"), &format!("delete:{id}")));
    Screen {
        title,
        items,
        ..Screen::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::act::tests::{Fake, NOW};
    use crate::keep::Kept;
    use health::model::{Reading, Record};

    fn cx_for<'a>(snap: &'a Snap, s: &'a Settings, tz: &'a TimeZone) -> Ctx<'a> {
        Ctx {
            snap,
            s,
            now: NOW,
            tz,
            energy: Energy::Kj,
            device: "d1",
            marks: true,
        }
    }

    #[test]
    fn rings_are_whole_rings_and_arcs() {
        let r = rings(&[(0.5, 0), (1.5, 1), (0.0, 2)]);
        assert_eq!(r.len(), 5, "three tracks, two arcs");
        assert!(r.iter().all(|(p, _, _)| p.starts_with('M')));
        assert_eq!(arc(0.3, 0.3, 50.0, 40.0), "");
    }

    #[test]
    fn clock_words() {
        assert_eq!(clock_of(0), "12:00 am");
        assert_eq!(clock_of(6 * 60 + 40), "6:40 am");
        assert_eq!(clock_of(22 * 60 + 15), "10:15 pm");
        assert_eq!(clock_of(12 * 60), "12:00 pm");
    }

    #[test]
    fn readings_from_another_phone_say_where_they_came_from() {
        let r = Reading {
            what: "steps".into(),
            source: "com.garmin.android.apps.connectmobile".into(),
            device: "d2".into(),
            device_name: "Declan's Pixel".into(),
            ..Reading::default()
        };
        assert_eq!(from_words(&r, "d1"), "from Garmin · on Declan's Pixel");
        assert_eq!(from_words(&r, "d2"), "from Garmin");
    }

    #[test]
    fn today_shows_rings_and_cards_and_counts_water() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        crate::act::me(&mut k, &phone, None);
        crate::act::first_drink(&mut k, &phone).unwrap();
        let day = health::day::key(health::day::day_of(
            NOW,
            &TimeZone::get("Australia/Sydney").unwrap(),
            0,
        ));
        let mut hours = vec![None; 24];
        hours[9] = Some(6240);
        let r = Reading {
            what: "steps".into(),
            source: "com.garmin.x".into(),
            device: "d1".into(),
            day,
            hours,
            ..Reading::default()
        };
        k.put("d1.r.steps.garmin.x", &Record::Reading(r), NOW)
            .unwrap();
        let snap = Snap::read(&k, &k.me());
        let tz = TimeZone::get("Australia/Sydney").unwrap();
        let cx = cx_for(&snap, &k.settings, &tz);
        let t = today(&cx);
        assert_eq!(t.items[0].kind, Kind::Rings);
        assert_eq!(t.items[0].labels[0], "Steps 6,240 / 8,000");
        assert_eq!(t.items[0].labels[2], "Water 0.25 / 2.5 L");
        assert!(t.items.iter().any(|i| i.title == "Water · 250 of 2,500 mL"));
        let m = move_screen(&cx, cx.today());
        assert!(m.items.iter().any(|i| i.kind == Kind::Bars));
        let tr = trends(&cx, 1, 0, cx.today());
        assert!(tr.items.iter().any(|i| i.kind == Kind::Month));
        let f = food(&cx, cx.today());
        assert!(f.items.iter().any(|i| i.title == "Breakfast"));
        assert!(!cycle(&cx, cx.today()).items.is_empty());
        assert!(!fasting(&cx).items.is_empty());
        assert!(!sleep_screen(&cx).items.is_empty());
        assert!(!water_screen(&cx).items.is_empty());
        assert!(!you(&cx, None).items.is_empty());
    }
}
