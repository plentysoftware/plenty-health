//! The short forms (design handover §5): About you and Your goals (first open's two steps), Add weight, Log a
//! workout, Log sleep, Other water, a drink button, Quick add energy, Make a food, Log a cycle day, a goal's number,
//! and changing something logged. Each is data the app draws with Plenty Core's pieces and one pinned Save (Standard
//! §6.4); the fields shown can depend on what's chosen (Other asks for a name; Distance hides for Strength).
//! Saving checks what was typed and keeps it through [`crate::act`].

use std::collections::HashMap;

use health::model::{CycleDay, Effort, Entry, Food, Record, Serving, Sleep, Weight, Workout, You};
use health::units::{read_thousandths, Energy};
use serde_json::json;

use crate::keep::Kept;
use crate::phone::{tz, Phone};
use crate::{act, fill, w};

/// How a field is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    /// One line of words.
    Text,
    /// A number (decimals allowed).
    Number,
    /// One of a few chips.
    Choice,
    /// A switch.
    Switch,
    /// Words only.
    Note,
    /// A time of day (minutes after midnight).
    Time,
    /// Chips that each turn on and off (values joined with `,`).
    Multi,
}

impl FieldKind {
    /// The number the Slint form draws by.
    pub fn code(self) -> i32 {
        self as i32
    }
}

/// One field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    /// How it's drawn.
    pub kind: FieldKind,
    /// Its answer's key ("" for words only).
    pub key: String,
    /// Its label.
    pub label: String,
    /// The hint inside it, or the unit.
    pub hint: String,
    /// Choices: (value, words).
    pub options: Vec<(String, String)>,
}

fn field(kind: FieldKind, key: &str, label: &str, hint: &str) -> Field {
    Field {
        kind,
        key: key.into(),
        label: label.into(),
        hint: hint.into(),
        options: Vec::new(),
    }
}

fn text(key: &str, label: &str, hint: &str) -> Field {
    field(FieldKind::Text, key, label, hint)
}

fn number(key: &str, label: &str, hint: &str) -> Field {
    field(FieldKind::Number, key, label, hint)
}

fn note(words: &str) -> Field {
    field(FieldKind::Note, "", words, "")
}

fn switch(key: &str, label: &str) -> Field {
    field(FieldKind::Switch, key, label, "")
}

fn time(key: &str, label: &str) -> Field {
    field(FieldKind::Time, key, label, "")
}

fn choice(key: &str, label: &str, options: Vec<(&str, String)>) -> Field {
    Field {
        options: options
            .into_iter()
            .map(|(v, l)| (v.to_string(), l))
            .collect(),
        ..field(FieldKind::Choice, key, label, "")
    }
}

fn multi(key: &str, label: &str, options: Vec<(&str, String)>) -> Field {
    Field {
        kind: FieldKind::Multi,
        ..choice(key, label, options)
    }
}

/// The day: today, yesterday, two days ago, or any day before from Android's date picker (the fourth chip; it
/// shows the day picked). Older days couldn't be logged (a late weigh-in, an earlier workout).
fn day_choice_at(key: &str, label: &str, now: &str) -> Field {
    let back: i64 = now.parse().unwrap_or(0);
    let pick = if back > 2 {
        (now.to_string(), fill("hl_days_ago", &[&back.to_string()]))
    } else {
        ("pick".to_string(), w("hl_pick_day"))
    };
    let mut f = choice(
        key,
        label,
        vec![
            ("0", w("hl_today")),
            ("1", w("hl_yesterday")),
            ("2", w("hl_two_days_ago")),
        ],
    );
    f.options.push(pick);
    f
}

/// A form.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Form {
    /// Its id.
    pub id: String,
    /// The top bar's title.
    pub title: String,
    /// The pinned button's words.
    pub save: String,
    /// A second, outlined button (first open's Skip), "" for none.
    pub skip: String,
    /// The fields.
    pub fields: Vec<Field>,
}

/// The answers so far, by key.
pub type Answers = HashMap<String, String>;

/// What a form needs to know.
pub struct Ask<'a> {
    /// The settings.
    pub k: &'a Kept,
    /// kJ or Cal.
    pub energy: Energy,
    /// The person's name from Plenty Connect, when joined.
    pub joined_name: Option<String>,
}

fn energy_label(a: &Ask<'_>) -> String {
    match a.energy {
        Energy::Kj => "kJ".into(),
        Energy::Cal => "Cal".into(),
    }
}

/// The workout types (handover §5.12).
pub const WORKOUTS: [&str; 8] = [
    "walk", "run", "cycle", "swim", "strength", "yoga", "pilates", "other",
];

/// The form `id` as it stands with these answers.
pub fn form(id: &str, ans: &Answers, a: &Ask<'_>) -> Form {
    let s = &a.k.settings;
    let get = |k: &str| ans.get(k).map(String::as_str).unwrap_or("");
    let (base, _) = id.split_once(':').unwrap_or((id, ""));
    let mut f = Form {
        id: id.into(),
        save: w("save"),
        ..Form::default()
    };
    match base {
        "weight" => {
            f.title = w("hl_add_weight");
            f.fields = vec![
                number("weight", &w("hl_weight"), "kg"),
                number("fat", &w("hl_body_fat"), "%"),
                number("waist", &w("hl_waist"), "cm"),
                day_choice_at("day", &w("hl_day"), get("day")),
                time("time", &w("hl_time")),
                text("note", &w("hl_note"), ""),
            ];
        }
        "workout" => {
            f.title = w("hl_log_workout");
            f.fields.push(choice(
                "kind",
                &w("hl_workout_type"),
                WORKOUTS
                    .iter()
                    .map(|k| (*k, w(&format!("hl_w_{k}"))))
                    .collect(),
            ));
            if get("kind") == "other" {
                f.fields.push(text("own", &w("hl_workout_name"), ""));
            }
            f.fields
                .push(day_choice_at("day", &w("hl_started"), get("day")));
            f.fields.push(time("time", ""));
            f.fields.push(number("minutes", &w("hl_how_long"), "min"));
            if !matches!(get("kind"), "strength" | "yoga" | "pilates") {
                f.fields.push(number("km", &w("hl_distance"), "km"));
            }
            f.fields
                .push(number("energy", &w("hl_energy_used"), &energy_label(a)));
            f.fields.push(note(&w("hl_energy_optional")));
            f.fields.push(choice(
                "effort",
                &w("hl_how_hard"),
                vec![
                    ("easy", w("hl_easy")),
                    ("moderate", w("hl_moderate")),
                    ("hard", w("hl_hard")),
                ],
            ));
            f.fields.push(note(&w("hl_counts_move")));
            f.fields.push(text("notes", &w("hl_notes"), ""));
            if s.bool("hc.write.workouts") {
                f.fields.push(switch("hc", &w("hl_also_hc")));
            }
        }
        "sleep" => {
            f.title = w("hl_log_sleep");
            f.fields = vec![
                day_choice_at("bed_day", &w("hl_went_to_bed"), get("bed_day")),
                time("bed", ""),
                day_choice_at("woke_day", &w("hl_woke_up"), get("woke_day")),
                time("woke", ""),
                switch("nap", &w("hl_was_nap")),
            ];
        }
        "water_other" => {
            f.title = w("hl_water");
            let me = a.k.me();
            let snap = crate::snap::Snap::read(a.k, &me);
            f.fields = vec![
                choice(
                    "drink",
                    &w("hl_drink"),
                    snap.drinks
                        .iter()
                        .enumerate()
                        .map(|(i, (_, d))| {
                            (
                                ["0", "1", "2", "3", "4", "5", "6", "7"]
                                    .get(i)
                                    .copied()
                                    .unwrap_or("0"),
                                d.name.clone(),
                            )
                        })
                        .collect(),
                ),
                number("ml", &w("hl_amount"), "mL"),
            ];
        }
        "drink" => {
            // "Drink", not the list's "Edit drinks": the same name made the form and the list read as one page
            f.title = w("hl_drink");
            f.fields = vec![
                text("name", &w("hl_drink_name"), ""),
                number("ml", &w("hl_amount"), "mL"),
                number("caffeine", &w("hl_caffeine"), "mg"),
            ];
        }
        "quick" => {
            f.title = w("hl_quick_add");
            f.fields = vec![
                text("name", &w("hl_name_optional"), ""),
                number("energy", &w("hl_energy"), &energy_label(a)),
                number("protein", &w("hl_protein"), "g"),
                number("carb", &w("hl_carbs"), "g"),
                number("fat", &w("hl_fat"), "g"),
                meal_choice(a),
            ];
        }
        "make_food" | "food" => {
            f.title = w("hl_make_food");
            f.fields = vec![
                text("name", &w("hl_food_name"), ""),
                text("brand", &w("hl_brand"), ""),
                text("serving", &w("hl_serving_name"), "serve"),
                number("serving_g", &w("hl_serving"), "g"),
                note(&w("hl_per_100")),
                number("energy", &w("hl_n_energy"), &energy_label(a)),
                number("protein", &w("hl_n_protein"), "g"),
                number("fat", &w("hl_n_fat"), "g"),
                number("satfat", &w("hl_n_satfat"), "g"),
                number("carb", &w("hl_n_carb"), "g"),
                number("sugars", &w("hl_n_sugars"), "g"),
                number("fibre", &w("hl_n_fibre"), "g"),
                number("sodium", &w("hl_n_sodium"), "mg"),
                text("barcode", &w("hl_barcode"), ""),
            ];
        }
        "entry" => {
            f.title = w("hl_change");
            f.fields = vec![
                number("grams", &w("hl_amount"), "g"),
                meal_choice(a),
                time("time", &w("hl_time")),
            ];
        }
        "cycle_day" => {
            f.title = w("hl_log_cycle_day");
            let kinds = s.list("cycle.log_kinds");
            let on = |k: &str| kinds.is_empty() || kinds.iter().any(|x| x == k);
            f.fields.push(text("date", &w("hl_date"), "YYYY-MM-DD"));
            if on("period") {
                f.fields.push(choice(
                    "flow",
                    &w("hl_period"),
                    vec![
                        ("none", w("hl_flow_none")),
                        ("spotting", w("hl_flow_spotting")),
                        ("light", w("hl_flow_light")),
                        ("medium", w("hl_flow_medium")),
                        ("heavy", w("hl_flow_heavy")),
                    ],
                ));
            }
            if on("feel") {
                f.fields.push(multi(
                    "feel",
                    &w("hl_how_feel"),
                    FEELINGS.iter().map(|(k, word)| (*k, w(word))).collect(),
                ));
            }
            if on("mood") {
                f.fields.push(multi(
                    "mood",
                    &w("hl_mood"),
                    MOODS.iter().map(|(k, word)| (*k, w(word))).collect(),
                ));
            }
            if on("discharge") {
                f.fields.push(choice(
                    "discharge",
                    &w("hl_discharge"),
                    DISCHARGE.iter().map(|(k, word)| (*k, w(word))).collect(),
                ));
            }
            if on("test") {
                f.fields.push(choice(
                    "test",
                    &w("hl_ovulation_test"),
                    vec![
                        ("", w("hl_not_taken")),
                        ("negative", w("hl_negative")),
                        ("high", w("hl_high")),
                        ("peak", w("hl_peak")),
                    ],
                ));
            }
            if on("temp") {
                f.fields.push(number("temp", &w("hl_temp_waking"), "°C"));
            }
            if !s.get("cycle.remind_pill").is_null() {
                f.fields.push(switch("pill", &w("hl_pill_taken")));
            }
            if s.bool("cycle.log_sex") {
                f.fields.push(choice(
                    "sex",
                    &w("hl_sex_logged"),
                    vec![
                        ("", w("hl_flow_none")),
                        ("protected", w("hl_protected")),
                        ("unprotected", w("hl_unprotected")),
                    ],
                ));
            }
            if on("notes") {
                f.fields.push(text("notes", &w("hl_notes"), ""));
            }
        }
        "you" | "about" => {
            let first = base == "about";
            f.title = if first {
                w("hl_step_1")
            } else {
                w("hl_about_you")
            };
            if first {
                f.fields.push(note(&w("hl_about_you")));
                f.fields.push(note(&w("hl_about_you_line")));
                f.save = w("hl_next");
                f.skip = w("hl_skip");
            }
            let hint = if a.joined_name.is_some() {
                w("hl_from_connect")
            } else {
                String::new()
            };
            f.fields.push(text("name", &w("hl_your_name"), &hint));
            f.fields
                .push(text("birthday", &w("hl_birthday"), "YYYY-MM-DD"));
            f.fields.push(number("height", &w("hl_height"), "cm"));
            if first {
                f.fields.push(number("weight", &w("hl_weight"), "kg"));
            }
            f.fields.push(choice(
                "sex",
                &w("hl_sex"),
                vec![
                    ("female", w("hl_female")),
                    ("male", w("hl_male")),
                    ("intersex", w("hl_intersex")),
                    ("own", w("hl_write_own")),
                    ("", w("hl_skip")),
                ],
            ));
            if get("sex") == "own" {
                f.fields.push(text("sex_own", &w("hl_write_own"), ""));
            }
            f.fields.push(choice(
                "gender",
                &w("hl_gender"),
                vec![
                    ("woman", w("hl_woman")),
                    ("man", w("hl_man")),
                    ("nonbinary", w("hl_nonbinary")),
                    ("own", w("hl_write_own")),
                    ("", w("hl_skip")),
                ],
            ));
            if get("gender") == "own" {
                f.fields.push(text("gender_own", &w("hl_write_own"), ""));
            }
            if first {
                f.fields.push(switch("cycle", &w("hl_track_cycle")));
                f.fields.push(note(&w("hl_track_cycle_line")));
            } else {
                f.fields
                    .push(number("step", &w("hl_step_length"), &w("hl_from_height")));
            }
            f.fields.push(note(&w("hl_privacy_card")));
        }
        "goals" => {
            f.title = w("hl_step_2");
            f.save = w("hl_done");
            f.skip = w("hl_skip");
            f.fields = vec![
                note(&w("hl_your_goals")),
                note(&w("hl_your_goals_line")),
                number("goal.steps", &w("hl_steps"), ""),
                number("goal.move_min", &w("hl_move_minutes"), "min"),
                number("goal.water_ml", &w("hl_water"), "L"),
                number("goal.sleep_min", &w("hl_sleep"), "h"),
                number("goal.energy_kj", &w("hl_energy"), &energy_label(a)),
                number("goal.protein_g", &w("hl_protein"), "g"),
                number("goal.carb_g", &w("hl_carbs"), "g"),
                number("goal.fat_g", &w("hl_fat"), "g"),
                number("goal.fibre_g", &w("hl_n_fibre"), "g"),
                note(&w("hl_goals_info")),
            ];
        }
        "num" => {
            let key = id.strip_prefix("num:").unwrap_or("");
            // "Sleep goal", not "Sleep": Settings › Sleep's own goal row opened a form with the page's own name, so
            // the screens walk took it for the page (Screens 50407484009, large text)
            f.title = if key.starts_with("goal.") && key != "goal.weight_g" {
                crate::fill("hl_goal_title", &[&goal_word(key)])
            } else {
                goal_word(key)
            };
            f.fields = vec![number("v", &goal_word(key), &goal_unit(key, a))];
            if key.starts_with("goal.") {
                f.fields.push(note(&w("hl_goals_info")));
            }
        }
        // a time of day kept in a setting (Settings › Sleep's bedtime reminder), on Plenty Core's time picker: its
        // half-hour list was 49 choices long, past the screen sideways
        "clock" => {
            f.title = w("hl_bedtime_reminder");
            f.fields = vec![time("t", &w("hl_time"))];
        }
        "meals" => {
            f.title = w("hl_meals");
            f.fields = (0..6)
                .map(|i| {
                    text(
                        ["m0", "m1", "m2", "m3", "m4", "m5"]
                            .get(i)
                            .copied()
                            .unwrap_or("m0"),
                        &fill("hl_meal_n", &[&(i + 1).to_string()]),
                        "",
                    )
                })
                .collect();
            f.fields.push(note(&w("hl_meals_info")));
        }
        "fast_own" => {
            f.title = w("hl_plan");
            f.fields = vec![number("hours", &w("hl_fast_hours"), "h")];
        }
        "cycle_report" => {
            f.title = w("hl_cycle_report");
            f.save = w("hl_make_pdf");
            f.fields.push(choice(
                "cycles",
                &w("hl_report_cycles"),
                crate::report::RANGES
                    .iter()
                    .map(|n| {
                        (
                            match n {
                                3 => "3",
                                6 => "6",
                                _ => "12",
                            },
                            fill("hl_report_cycles_n", &[&n.to_string()]),
                        )
                    })
                    .collect(),
            ));
            if s.bool("cycle.log_sex") {
                f.fields.push(switch("sex", &w("hl_report_with_sex")));
            }
            f.fields.push(switch("notes", &w("hl_report_with_notes")));
            f.fields.push(note(&w("hl_report_info")));
        }
        _ => {}
    }
    f
}

/// The cycle report's choices from its form's answers.
pub fn report_choice(ans: &Answers) -> crate::report::Choice {
    let on = |k: &str| ans.get(k).map(String::as_str) == Some("on");
    crate::report::Choice {
        cycles: ans
            .get("cycles")
            .and_then(|n| n.parse().ok())
            .filter(|n| crate::report::RANGES.contains(n))
            .unwrap_or(6),
        sex: on("sex"),
        notes: on("notes"),
    }
}

fn meal_choice(a: &Ask<'_>) -> Field {
    let meals = a.k.settings.meals();
    choice(
        "meal",
        &w("hl_meal"),
        meals
            .into_iter()
            .enumerate()
            .map(|(i, m)| {
                (
                    ["0", "1", "2", "3", "4", "5"]
                        .get(i)
                        .copied()
                        .unwrap_or("0"),
                    m,
                )
            })
            .collect(),
    )
}

/// How you feel.
pub const FEELINGS: [(&str, &str); 10] = [
    ("cramps", "hl_f_cramps"),
    ("headache", "hl_f_headache"),
    ("bloating", "hl_f_bloating"),
    ("tender", "hl_f_tender"),
    ("backache", "hl_f_backache"),
    ("tired", "hl_f_tired"),
    ("acne", "hl_f_acne"),
    ("cravings", "hl_f_cravings"),
    ("nausea", "hl_f_nausea"),
    ("sleep", "hl_f_sleep"),
];

/// Mood.
pub const MOODS: [(&str, &str); 7] = [
    ("calm", "hl_m_calm"),
    ("happy", "hl_m_happy"),
    ("energetic", "hl_m_energetic"),
    ("irritable", "hl_m_irritable"),
    ("anxious", "hl_m_anxious"),
    ("low", "hl_m_low"),
    ("swings", "hl_m_swings"),
];

/// Discharge.
pub const DISCHARGE: [(&str, &str); 6] = [
    ("none", "hl_flow_none"),
    ("dry", "hl_d_dry"),
    ("sticky", "hl_d_sticky"),
    ("creamy", "hl_d_creamy"),
    ("watery", "hl_d_watery"),
    ("eggwhite", "hl_d_eggwhite"),
];

/// A goal's words.
pub fn goal_word(key: &str) -> String {
    w(match key {
        "goal.steps" => "hl_steps",
        "goal.move_min" => "hl_move_minutes",
        "goal.water_ml" => "hl_water",
        "goal.sleep_min" => "hl_sleep",
        "goal.energy_kj" => "hl_energy",
        "goal.protein_g" => "hl_protein",
        "goal.carb_g" => "hl_carbs",
        "goal.fat_g" => "hl_fat",
        "goal.fibre_g" => "hl_n_fibre",
        "goal.weight_g" => "hl_goal_weight",
        k if k.starts_with("goal.weekend.") => {
            return format!(
                "{} ({})",
                goal_word(&format!("goal.{}", k.trim_start_matches("goal.weekend."))),
                w("hl_weekends")
            )
        }
        _ => "hl_goals",
    })
}

fn goal_unit(key: &str, a: &Ask<'_>) -> String {
    let k = key.replace("goal.weekend.", "goal.");
    match k.as_str() {
        "goal.move_min" => "min".into(),
        "goal.water_ml" => "L".into(),
        "goal.sleep_min" => "h".into(),
        "goal.energy_kj" => energy_label(a),
        "goal.weight_g" => "kg".into(),
        "goal.steps" => String::new(),
        _ => "g".into(),
    }
}

/// A goal's kept value as typed ("2.5" L, "8" h, "8700" kJ).
pub fn goal_shown(key: &str, v: i64, energy: Energy) -> String {
    let k = key.replace("goal.weekend.", "goal.");
    match k.as_str() {
        "goal.water_ml" => health::units::litres_text(v),
        "goal.sleep_min" => {
            if v % 60 == 0 {
                (v / 60).to_string()
            } else {
                format!("{:.2}", v as f64 / 60.0)
            }
        }
        "goal.energy_kj" if energy == Energy::Cal => health::units::kj_to_cal(v).to_string(),
        "goal.weight_g" => health::units::kg_text(v),
        _ => v.to_string(),
    }
}

/// A goal typed, as kept (and its limits, handover §7.3), or none for nonsense.
pub fn goal_typed(key: &str, typed: &str, energy: Energy) -> Option<i64> {
    let th = read_thousandths(typed)?;
    let k = key.replace("goal.weekend.", "goal.");
    let (v, lo, hi) = match k.as_str() {
        "goal.steps" => (th / 1000, 1000, 50_000),
        "goal.move_min" => (th / 1000, 5, 900),
        "goal.water_ml" => (th, 500, 6000),
        "goal.sleep_min" => (th * 60 / 1000, 240, 720),
        "goal.energy_kj" => {
            let n = th / 1000;
            (
                if energy == Energy::Cal {
                    health::units::cal_to_kj(n)
                } else {
                    n
                },
                1000,
                40_000,
            )
        }
        "goal.weight_g" => (th, 20_000, 400_000),
        _ => (th / 1000, 0, 2000),
    };
    (v >= lo && v <= hi).then_some(v)
}

/// The answers a form starts with: today's defaults, or what's kept when changing a record.
pub fn start(id: &str, k: &Kept, phone: &dyn Phone, energy: Energy) -> Answers {
    let mut a = Answers::new();
    let zone = tz(phone);
    let z = health::day::zoned(phone.now(), &zone);
    let minute = i32::from(z.hour()) * 60 + i32::from(z.minute());
    let set = |a: &mut Answers, k: &str, v: String| {
        a.insert(k.to_string(), v);
    };
    let (base, rest) = id.split_once(':').unwrap_or((id, ""));
    match base {
        "weight" | "workout" => {
            set(&mut a, "day", "0".into());
            set(&mut a, "time", minute.to_string());
            if base == "workout" {
                set(&mut a, "kind", "walk".into());
                set(&mut a, "effort", "moderate".into());
                set(
                    &mut a,
                    "hc",
                    if k.settings.bool("hc.write.workouts") {
                        "on".into()
                    } else {
                        String::new()
                    },
                );
            }
        }
        "sleep" => {
            set(&mut a, "bed_day", "1".into());
            set(&mut a, "bed", (22 * 60 + 30).to_string());
            set(&mut a, "woke_day", "0".into());
            set(&mut a, "woke", (6 * 60 + 30).to_string());
        }
        "water_other" => {
            set(&mut a, "drink", "0".into());
            set(&mut a, "ml", "250".into());
        }
        "drink" => {
            if let Ok(i) = rest.parse::<usize>() {
                let me = k.me();
                let snap = crate::snap::Snap::read(k, &me);
                if let Some((_, d)) = snap.drinks.get(i) {
                    set(&mut a, "name", d.name.clone());
                    set(&mut a, "ml", d.default_ml.to_string());
                    set(&mut a, "caffeine", d.caffeine_mg.to_string());
                }
            }
        }
        "quick" => {
            set(
                &mut a,
                "meal",
                health::food::meal_for(minute, k.settings.meals().len()).to_string(),
            );
        }
        "make_food" => {
            set(&mut a, "serving", "serve".into());
            if !rest.is_empty() {
                set(&mut a, "barcode", rest.into());
            }
        }
        "cycle_day" => {
            let date = if rest.is_empty() {
                health::day::key(health::day::day_of(
                    phone.now(),
                    &zone,
                    k.settings.day_start(),
                ))
            } else {
                rest.to_string()
            };
            set(&mut a, "date", date.clone());
            set(&mut a, "flow", "none".into());
            let me = k.me();
            if let Some(Record::CycleDay(c)) = k.record(&health::model::ids::cycle_day(&me, &date))
            {
                set(&mut a, "flow", c.flow.unwrap_or_else(|| "none".into()));
                set(&mut a, "feel", c.feelings.join(","));
                set(&mut a, "mood", c.mood.join(","));
                set(&mut a, "discharge", c.discharge.unwrap_or_default());
                set(&mut a, "test", c.ovulation_test.unwrap_or_default());
                set(
                    &mut a,
                    "temp",
                    c.temp_mc
                        .map(|t| format!("{:.2}", t as f64 / 1000.0))
                        .unwrap_or_default(),
                );
                set(
                    &mut a,
                    "pill",
                    if c.pill_taken == Some(true) {
                        "on".into()
                    } else {
                        String::new()
                    },
                );
                set(&mut a, "sex", c.sex.unwrap_or_default());
                set(&mut a, "notes", c.notes);
            }
        }
        "you" | "about" => {
            let me = k.me();
            let snap = crate::snap::Snap::read(k, &me);
            let y = snap.you;
            set(&mut a, "name", y.name);
            set(&mut a, "birthday", y.birthday.unwrap_or_default());
            set(
                &mut a,
                "height",
                y.height_mm
                    .map(|h| format!("{}", (h + 5) / 10))
                    .unwrap_or_default(),
            );
            let own = |v: Option<String>, known: &[&str]| -> (String, String) {
                match v {
                    Some(x) if known.contains(&x.as_str()) => (x, String::new()),
                    Some(x) if !x.is_empty() => ("own".into(), x),
                    _ => (String::new(), String::new()),
                }
            };
            let (sx, sx_own) = own(y.sex, &["female", "male", "intersex"]);
            let (g, g_own) = own(y.gender, &["woman", "man", "nonbinary"]);
            set(&mut a, "sex", sx);
            set(&mut a, "sex_own", sx_own);
            set(&mut a, "gender", g);
            set(&mut a, "gender_own", g_own);
            set(
                &mut a,
                "step",
                y.step_length_mm
                    .filter(|v| *v > 0)
                    .map(|v| format!("{}", (v + 5) / 10))
                    .unwrap_or_default(),
            );
            set(
                &mut a,
                "cycle",
                if k.settings.bool("cycle.on") {
                    "on".into()
                } else {
                    String::new()
                },
            );
        }
        "goals" => {
            for key in [
                "goal.steps",
                "goal.move_min",
                "goal.water_ml",
                "goal.sleep_min",
                "goal.energy_kj",
                "goal.protein_g",
                "goal.carb_g",
                "goal.fat_g",
                "goal.fibre_g",
            ] {
                set(
                    &mut a,
                    key,
                    goal_shown(key, k.settings.goal(key, false), energy),
                );
            }
        }
        "num" => {
            let v = k
                .settings
                .get(rest)
                .as_i64()
                .or_else(|| health::settings::default(rest).and_then(|v| v.as_i64()));
            set(
                &mut a,
                "v",
                v.map(|v| goal_shown(rest, v, energy)).unwrap_or_default(),
            );
        }
        "clock" => {
            let m = k
                .settings
                .get(rest)
                .as_i64()
                .or_else(|| health::settings::default(rest).and_then(|v| v.as_i64()))
                .unwrap_or(22 * 60);
            set(&mut a, "t", m.to_string());
        }
        "meals" => {
            for (i, m) in k.settings.meals().into_iter().enumerate() {
                set(&mut a, &format!("m{i}"), m);
            }
        }
        "cycle_report" => {
            set(&mut a, "cycles", "6".into());
        }
        "fast_own" => {
            set(
                &mut a,
                "hours",
                health::fast::plan_hours(&k.settings.text("fast.plan"))
                    .unwrap_or(16)
                    .to_string(),
            );
        }
        _ => {}
    }
    a
}

/// The answers to change a kept record: (the form to use, its answers).
pub fn start_edit(
    id: &str,
    k: &Kept,
    phone: &dyn Phone,
    energy: Energy,
) -> Option<(String, Answers)> {
    let zone = tz(phone);
    let start = health::day::day_of(phone.now(), &zone, 0);
    let day_back = |ms: i64| {
        health::day::days_between(health::day::day_of(ms, &zone, 0), start)
            .clamp(0, 2)
            .to_string()
    };
    let minute = |ms: i64| {
        let z = health::day::zoned(ms, &zone);
        (i32::from(z.hour()) * 60 + i32::from(z.minute())).to_string()
    };
    let th = |v: i64, div: i64| {
        let x = v as f64 / div as f64;
        if (x.fract()).abs() < 1e-9 {
            format!("{}", x as i64)
        } else {
            format!("{x:.1}")
        }
    };
    let mut a = Answers::new();
    let form = match k.record(id)? {
        Record::Weight(x) => {
            a.insert(
                "weight".into(),
                x.weight_g.map(|g| th(g, 1000)).unwrap_or_default(),
            );
            a.insert(
                "fat".into(),
                x.body_fat_pm.map(|v| th(v, 10)).unwrap_or_default(),
            );
            a.insert(
                "waist".into(),
                x.waist_mm.map(|v| th(v, 10)).unwrap_or_default(),
            );
            a.insert("day".into(), day_back(x.time));
            a.insert("time".into(), minute(x.time));
            a.insert("note".into(), x.note);
            "weight"
        }
        Record::Workout(x) => {
            a.insert("kind".into(), x.kind.clone());
            a.insert("own".into(), x.own_name.clone());
            a.insert("day".into(), day_back(x.start));
            a.insert("time".into(), minute(x.start));
            a.insert("minutes".into(), (x.duration_s / 60).to_string());
            a.insert(
                "km".into(),
                x.distance_mm.map(|v| th(v, 1_000_000)).unwrap_or_default(),
            );
            a.insert(
                "energy".into(),
                x.energy_kj
                    .filter(|_| !x.energy_estimated)
                    .map(|v| {
                        match energy {
                            Energy::Kj => v,
                            Energy::Cal => health::units::kj_to_cal(v),
                        }
                        .to_string()
                    })
                    .unwrap_or_default(),
            );
            a.insert(
                "effort".into(),
                match x.effort {
                    Effort::Easy => "easy",
                    Effort::Moderate => "moderate",
                    Effort::Hard => "hard",
                }
                .into(),
            );
            a.insert("notes".into(), x.notes.clone());
            a.insert(
                "hc".into(),
                if x.hc_written {
                    "on".into()
                } else {
                    String::new()
                },
            );
            "workout"
        }
        Record::Sleep(x) => {
            a.insert("bed_day".into(), day_back(x.start));
            a.insert("bed".into(), minute(x.start));
            a.insert("woke_day".into(), day_back(x.end));
            a.insert("woke".into(), minute(x.end));
            a.insert(
                "nap".into(),
                if x.nap { "on".into() } else { String::new() },
            );
            "sleep"
        }
        Record::Water(x) => {
            a.insert("drink".into(), "0".into());
            a.insert("ml".into(), x.ml.to_string());
            "water_other"
        }
        Record::Entry(e) => {
            a.insert("grams".into(), e.grams.to_string());
            a.insert("meal".into(), e.meal.to_string());
            a.insert("time".into(), minute(e.time));
            "entry"
        }
        Record::Food(f) => {
            let mg = |v: Option<i64>| v.map(|x| th(x, 1000)).unwrap_or_default();
            a.insert("name".into(), f.name.clone());
            a.insert("brand".into(), f.brand.clone());
            a.insert("barcode".into(), f.barcode.clone());
            a.insert(
                "serving".into(),
                f.servings
                    .first()
                    .map(|s| s.name.clone())
                    .unwrap_or_else(|| "serve".into()),
            );
            a.insert(
                "serving_g".into(),
                f.servings
                    .first()
                    .map(|s| s.amount.to_string())
                    .unwrap_or_default(),
            );
            a.insert(
                "energy".into(),
                f.per100
                    .energy_kj
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
            );
            a.insert("protein".into(), mg(f.per100.protein_mg));
            a.insert("fat".into(), mg(f.per100.fat_mg));
            a.insert("satfat".into(), mg(f.per100.satfat_mg));
            a.insert("carb".into(), mg(f.per100.carb_mg));
            a.insert("sugars".into(), mg(f.per100.sugars_mg));
            a.insert("fibre".into(), mg(f.per100.fibre_mg));
            a.insert(
                "sodium".into(),
                f.per100
                    .sodium_mg
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
            );
            "food"
        }
        _ => return None,
    };
    Some((format!("{form}:{id}"), a))
}

/// What saving gave: the new record's id (for Undo), or none.
pub type Saved = Option<String>;

fn when(phone: &dyn Phone, day: &str, minute: &str) -> i64 {
    let zone = tz(phone);
    let today = health::day::day_of(phone.now(), &zone, 0);
    let back: i64 = day.parse().unwrap_or(0);
    let m: i32 = minute.parse().unwrap_or(12 * 60);
    health::day::at_minute(health::day::add_days(today, -back.clamp(0, 3650)), m, &zone)
}

fn num(a: &Answers, key: &str) -> Option<i64> {
    a.get(key).and_then(|t| read_thousandths(t))
}

/// Saves the form `id` with these answers (`<form>:<record id>` changes that record). The problem, in words, when
/// something typed can't be used.
pub fn save(
    id: &str,
    ans: &Answers,
    k: &mut Kept,
    phone: &dyn Phone,
    energy: Energy,
) -> Result<Saved, String> {
    let (base, rest) = id.split_once(':').unwrap_or((id, ""));
    let get = |key: &str| {
        ans.get(key)
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };
    let kj = |key: &str| {
        num(ans, key).map(|t| {
            let n = t / 1000;
            match energy {
                Energy::Kj => n,
                Energy::Cal => health::units::cal_to_kj(n),
            }
        })
    };
    let editing = !rest.is_empty() && k.record(rest).is_some();
    let keep_or_new = |k: &mut Kept, r: Record| -> Result<Saved, String> {
        if editing {
            act::keep(k, phone, rest, r).map_err(|e| e.0)?;
            Ok(None)
        } else {
            let kind = r.kind().to_string();
            let nid = act::new_id(k, phone, &kind);
            act::keep(k, phone, &nid, r).map_err(|e| e.0)?;
            Ok(Some(nid))
        }
    };
    match base {
        "weight" => {
            let weight = num(ans, "weight").filter(|g| (1_000..=500_000).contains(g));
            let fat = num(ans, "fat")
                .map(|t| t / 100)
                .filter(|v| (1..=900).contains(v));
            let waist = num(ans, "waist").map(|t| t / 100).filter(|v| *v > 0);
            if weight.is_none() && fat.is_none() && waist.is_none() {
                return Err(w("hl_need_number"));
            }
            let mut x = match k.record(rest) {
                Some(Record::Weight(x)) => x,
                _ => Weight::default(),
            };
            x.time = when(phone, &get("day"), &get("time"));
            x.weight_g = weight;
            x.body_fat_pm = fat;
            x.waist_mm = waist;
            x.note = health::cut(&get("note"), health::limits::TEXT);
            keep_or_new(k, Record::Weight(x))
        }
        "workout" => {
            let minutes = num(ans, "minutes")
                .map(|t| t / 1000)
                .filter(|m| (1..=24 * 60).contains(m))
                .ok_or_else(|| w("hl_need_minutes"))?;
            let kind = if WORKOUTS.contains(&get("kind").as_str()) {
                get("kind")
            } else {
                "other".into()
            };
            let mut x = match k.record(rest) {
                Some(Record::Workout(x)) => x,
                _ => Workout::default(),
            };
            x.kind = kind;
            x.own_name = health::cut(&get("own"), health::limits::TEXT);
            x.start = when(phone, &get("day"), &get("time"));
            x.duration_s = minutes * 60;
            x.distance_mm = num(ans, "km").map(|t| t * 1000).filter(|v| *v > 0);
            x.energy_kj = kj("energy").filter(|v| *v > 0);
            x.energy_estimated = x.energy_kj.is_none();
            x.effort = match get("effort").as_str() {
                "easy" => Effort::Easy,
                "hard" => Effort::Hard,
                _ => Effort::Moderate,
            };
            x.notes = health::cut(&get("notes"), health::limits::NOTES);
            x.hc_written = get("hc") == "on";
            keep_or_new(k, Record::Workout(x))
        }
        "sleep" => {
            let start = when(phone, &get("bed_day"), &get("bed"));
            let end = when(phone, &get("woke_day"), &get("woke"));
            if end <= start || end - start > 20 * health::HOUR {
                return Err(w("hl_woke_after"));
            }
            let mut x = match k.record(rest) {
                Some(Record::Sleep(x)) => x,
                _ => Sleep::default(),
            };
            x.start = start;
            x.end = end;
            x.nap = get("nap") == "on";
            keep_or_new(k, Record::Sleep(x))
        }
        "water_other" => {
            let ml = num(ans, "ml")
                .map(|t| t / 1000)
                .filter(|v| (1..=5000).contains(v))
                .ok_or_else(|| w("hl_need_number"))?;
            if let Some(Record::Water(mut x)) = k.record(rest) {
                x.ml = ml;
                act::keep(k, phone, rest, Record::Water(x)).map_err(|e| e.0)?;
                return Ok(None);
            }
            let me = k.me();
            let snap = crate::snap::Snap::read(k, &me);
            let i: usize = get("drink").parse().unwrap_or(0);
            let d = snap
                .drinks
                .get(i)
                .map(|(_, d)| d.clone())
                .unwrap_or_default();
            act::drink(k, phone, &d, ml).map(Some).map_err(|e| e.0)
        }
        "drink" => {
            let name = get("name");
            if name.is_empty() {
                return Err(w("hl_need_name"));
            }
            let ml = num(ans, "ml")
                .map(|t| t / 1000)
                .filter(|v| (1..=5000).contains(v))
                .ok_or_else(|| w("hl_need_number"))?;
            let caffeine = num(ans, "caffeine")
                .map(|t| t / 1000)
                .unwrap_or(0)
                .clamp(0, 2000);
            let me = k.me();
            let snap = crate::snap::Snap::read(k, &me);
            // the defaults become records the first time one is changed, so the person's list travels
            let mut list = snap.drinks.clone();
            for (j, (did, d)) in list.iter_mut().enumerate() {
                if did.starts_with("default.") {
                    let nid = act::new_id(k, phone, "drink");
                    d.order = j as i64;
                    let _ = k.put(&nid, &Record::Drink(d.clone()), phone.now());
                    *did = nid;
                }
            }
            let i = rest.parse::<usize>().ok();
            let d = health::model::Drink {
                name: health::cut(&name, health::limits::TEXT),
                default_ml: ml,
                caffeine_mg: caffeine,
                order: i.map(|i| i as i64).unwrap_or(list.len() as i64),
                ..health::model::Drink::default()
            };
            match i.and_then(|i| list.get(i)) {
                Some((did, old)) => {
                    let d = health::model::Drink {
                        icon: old.icon.clone(),
                        extra: old.extra.clone(),
                        ..d
                    };
                    act::keep(k, phone, did, Record::Drink(d)).map_err(|e| e.0)?;
                }
                None => {
                    if list.len() >= health::water::MOST_DRINKS {
                        return Err(w("hl_most_drinks"));
                    }
                    let nid = act::new_id(k, phone, "drink");
                    act::keep(k, phone, &nid, Record::Drink(d)).map_err(|e| e.0)?;
                }
            }
            Ok(None)
        }
        "quick" => {
            let e = kj("energy")
                .filter(|v| *v > 0)
                .ok_or_else(|| w("hl_need_number"))?;
            let g = |key: &str| num(ans, key).filter(|v| *v >= 0);
            let meal: u8 = get("meal").parse().unwrap_or(0);
            let name = if get("name").is_empty() {
                w("hl_quick_add")
            } else {
                get("name")
            };
            let entry = health::food::quick(
                &name,
                e,
                g("protein"),
                g("carb"),
                g("fat"),
                phone.now(),
                meal,
            );
            act::eat(k, phone, entry).map(Some).map_err(|e| e.0)
        }
        "make_food" | "food" => {
            let name = get("name");
            if name.is_empty() {
                return Err(w("hl_need_name"));
            }
            let mg = |key: &str| num(ans, key);
            let food = Food {
                name: health::cut(&name, health::limits::TEXT),
                brand: health::cut(&get("brand"), health::limits::TEXT),
                barcode: get("barcode")
                    .chars()
                    .filter(char::is_ascii_digit)
                    .take(20)
                    .collect(),
                per100: health::model::Nutrients {
                    energy_kj: kj("energy"),
                    protein_mg: mg("protein"),
                    fat_mg: mg("fat"),
                    satfat_mg: mg("satfat"),
                    carb_mg: mg("carb"),
                    sugars_mg: mg("sugars"),
                    fibre_mg: mg("fibre"),
                    sodium_mg: num(ans, "sodium").map(|t| t / 1000),
                    ..health::model::Nutrients::default()
                },
                per: "g".into(),
                servings: num(ans, "serving_g")
                    .map(|t| t / 1000)
                    .filter(|g| *g > 0)
                    .map(|g| {
                        vec![Serving {
                            name: if get("serving").is_empty() {
                                "serve".into()
                            } else {
                                get("serving")
                            },
                            amount: g,
                        }]
                    })
                    .unwrap_or_default(),
                source: "own".into(),
                ..Food::default()
            };
            if editing {
                act::keep(k, phone, rest, Record::Food(food)).map_err(|e| e.0)?;
                return Ok(None);
            }
            let nid = act::new_id(k, phone, "food");
            act::keep(k, phone, &nid, Record::Food(food)).map_err(|e| e.0)?;
            Ok(Some(nid))
        }
        "entry" => {
            let Some(Record::Entry(e)) = k.record(rest) else {
                return Ok(None);
            };
            let grams = num(ans, "grams")
                .map(|t| t / 1000)
                .filter(|g| *g > 0 && *g <= 10_000)
                .ok_or_else(|| w("hl_need_number"))?;
            let food = crate::view::entry_food(&e);
            let meal: u8 = get("meal").parse().unwrap_or(e.meal);
            let zone = tz(phone);
            let day = health::day::day_of(e.time, &zone, 0);
            let m: i32 = get("time").parse().unwrap_or(12 * 60);
            let changed = Entry {
                meal,
                time: health::day::at_minute(day, m, &zone),
                amount: grams,
                unit: "g".into(),
                grams,
                nutrients: health::food::for_grams(&food.per100, grams),
                ..e
            };
            act::keep(k, phone, rest, Record::Entry(changed)).map_err(|e| e.0)?;
            Ok(None)
        }
        "cycle_day" => {
            let date = get("date");
            if health::day::parse_key(&date).is_none() {
                return Err(w("hl_need_date"));
            }
            let opt = |key: &str| Some(get(key)).filter(|v| !v.is_empty());
            let list = |key: &str| {
                get(key)
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            };
            let me = k.me();
            let mut c = match k.record(&health::model::ids::cycle_day(&me, &date)) {
                Some(Record::CycleDay(c)) => c,
                _ => CycleDay::default(),
            };
            c.date = date;
            c.flow = opt("flow").filter(|f| f != "none").or(Some("none".into()));
            c.feelings = list("feel");
            c.mood = list("mood");
            c.discharge = opt("discharge");
            c.ovulation_test = opt("test");
            c.temp_mc = num(ans, "temp").filter(|t| (30_000..=45_000).contains(t));
            c.pill_taken = ans.contains_key("pill").then(|| get("pill") == "on");
            c.sex = opt("sex");
            c.notes = health::cut(&get("notes"), health::limits::NOTES);
            act::cycle_day(k, phone, c).map(|_| None).map_err(|e| e.0)
        }
        "you" | "about" => {
            let me = k.me();
            let snap = crate::snap::Snap::read(k, &me);
            let birthday = Some(get("birthday")).filter(|b| !b.is_empty());
            if birthday
                .as_deref()
                .is_some_and(|b| health::day::parse_key(b).is_none())
            {
                return Err(w("hl_need_date"));
            }
            let pick = |key: &str, own: &str| match get(key).as_str() {
                "" => None,
                "own" => Some(get(own))
                    .filter(|v| !v.is_empty())
                    .map(|v| health::cut(&v, health::limits::TEXT)),
                v => Some(v.to_string()),
            };
            let you = You {
                name: health::cut(&get("name"), health::limits::TEXT),
                birthday,
                sex: pick("sex", "sex_own"),
                gender: pick("gender", "gender_own"),
                height_mm: num(ans, "height")
                    .map(|t| t / 100)
                    .filter(|h| (500..=2_500).contains(h)),
                step_length_mm: if base == "you" {
                    num(ans, "step").map(|t| t / 100).filter(|v| *v > 0)
                } else {
                    snap.you.step_length_mm
                },
                extra: snap.you.extra.clone(),
            };
            act::save_you(k, phone, you).map_err(|e| e.0)?;
            if base == "about" {
                if let Some(g) = num(ans, "weight").filter(|g| (1_000..=500_000).contains(g)) {
                    let _ = act::weigh(
                        k,
                        phone,
                        Weight {
                            time: phone.now(),
                            weight_g: Some(g),
                            ..Weight::default()
                        },
                    );
                }
                if get("cycle") == "on" {
                    act::set(k, phone, "cycle.on", json!(true));
                }
            }
            Ok(None)
        }
        "goals" => {
            for key in [
                "goal.steps",
                "goal.move_min",
                "goal.water_ml",
                "goal.sleep_min",
                "goal.energy_kj",
                "goal.protein_g",
                "goal.carb_g",
                "goal.fat_g",
                "goal.fibre_g",
            ] {
                if let Some(v) = goal_typed(key, &get(key), energy) {
                    k.settings.put(key, json!(v));
                }
            }
            act::save_goals(k, phone);
            Ok(None)
        }
        "clock" => {
            let m: i64 = get("t").parse().map_err(|_| w("hl_need_number"))?;
            act::set(k, phone, rest, json!(m.clamp(0, 24 * 60 - 1)));
            Ok(None)
        }
        "num" => {
            let v = goal_typed(rest, &get("v"), energy).ok_or_else(|| w("hl_need_number"))?;
            act::set(k, phone, rest, json!(v));
            Ok(None)
        }
        "meals" => {
            let list: Vec<String> = (0..6)
                .map(|i| health::cut(&get(&format!("m{i}")), 40))
                .filter(|m| !m.is_empty())
                .collect();
            if list.is_empty() {
                return Err(w("hl_need_name"));
            }
            act::set(k, phone, "food.meals", json!(list));
            Ok(None)
        }
        "fast_own" => {
            let h = num(ans, "hours")
                .map(|t| t / 1000)
                .filter(|h| (1..=72).contains(h))
                .ok_or_else(|| w("hl_need_number"))?;
            let plan = if h < 24 {
                format!("{h}:{}", 24 - h)
            } else {
                format!("{h}:0")
            };
            act::set(k, phone, "fast.plan", json!(plan));
            Ok(None)
        }
        _ => Ok(None),
    }
}

/// One serving of a food, now, at the meal that fits the time (Add food's round +).
pub fn one_serving(f: &Food, key: &str, meal: u8, now: i64) -> Entry {
    let amount = match f.servings.first() {
        Some(s) => health::food::Amount::Serving(s.name.clone(), 1000),
        None => health::food::Amount::Grams(100),
    };
    health::food::entry(f, key, &amount, now, meal)
}

/// "Added to lunch".
pub fn added_words(k: &Kept, meal: u8) -> String {
    fill(
        "hl_added_to",
        &[&k.settings
            .meals()
            .get(usize::from(meal))
            .cloned()
            .unwrap_or_default()
            .to_lowercase()],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::act::tests::{Fake, NOW};

    fn ask(k: &Kept) -> Ask<'_> {
        Ask {
            k,
            energy: Energy::Kj,
            joined_name: None,
        }
    }

    #[test]
    fn every_form_builds() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::open(dir.path()).unwrap();
        for id in [
            "weight",
            "workout",
            "sleep",
            "water_other",
            "drink",
            "quick",
            "make_food",
            "cycle_day",
            "you",
            "about",
            "goals",
            "num:goal.steps",
            "fast_own",
            "meals",
        ] {
            let f = form(id, &Answers::new(), &ask(&k));
            assert!(!f.fields.is_empty(), "{id}");
            assert!(!f.title.is_empty(), "{id}");
        }
    }

    #[test]
    fn other_asks_for_a_name_and_strength_has_no_distance() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::open(dir.path()).unwrap();
        let mut a = Answers::new();
        a.insert("kind".into(), "other".into());
        assert!(form("workout", &a, &ask(&k))
            .fields
            .iter()
            .any(|f| f.key == "own"));
        a.insert("kind".into(), "strength".into());
        let f = form("workout", &a, &ask(&k));
        assert!(!f.fields.iter().any(|f| f.key == "km" || f.key == "own"));
    }

    #[test]
    fn a_workout_saves_and_changes() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        let mut a = start("workout", &k, &phone, Energy::Kj);
        assert_eq!(
            save("workout", &a, &mut k, &phone, Energy::Kj),
            Err(w("hl_need_minutes"))
        );
        a.insert("minutes".into(), "32".into());
        a.insert("km".into(), "3.1".into());
        let id = save("workout", &a, &mut k, &phone, Energy::Kj)
            .unwrap()
            .unwrap();
        let Some(Record::Workout(x)) = k.record(&id) else {
            panic!()
        };
        assert_eq!(
            (x.duration_s, x.distance_mm, x.energy_estimated),
            (1920, Some(3_100_000), true)
        );
        let (fid, mut b) = start_edit(&id, &k, &phone, Energy::Kj).unwrap();
        assert_eq!(b.get("km").map(String::as_str), Some("3.1"));
        b.insert("minutes".into(), "40".into());
        assert_eq!(save(&fid, &b, &mut k, &phone, Energy::Kj), Ok(None));
        let Some(Record::Workout(x)) = k.record(&id) else {
            panic!()
        };
        assert_eq!(x.duration_s, 2400);
    }

    #[test]
    fn goals_keep_their_limits() {
        assert_eq!(goal_typed("goal.water_ml", "2.5", Energy::Kj), Some(2500));
        assert_eq!(goal_typed("goal.sleep_min", "7.5", Energy::Kj), Some(450));
        assert_eq!(goal_typed("goal.steps", "100", Energy::Kj), None);
        assert_eq!(
            goal_typed("goal.energy_kj", "2000", Energy::Cal),
            Some(8368)
        );
        assert_eq!(goal_shown("goal.sleep_min", 480, Energy::Kj), "8");
    }

    #[test]
    fn sleep_must_end_after_it_starts_and_a_cycle_day_keeps() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        let mut a = start("sleep", &k, &phone, Energy::Kj);
        assert!(save("sleep", &a, &mut k, &phone, Energy::Kj)
            .unwrap()
            .is_some());
        a.insert("bed_day".into(), "0".into());
        a.insert("bed".into(), "800".into());
        assert_eq!(
            save("sleep", &a, &mut k, &phone, Energy::Kj),
            Err(w("hl_woke_after"))
        );
        let mut c = start("cycle_day", &k, &phone, Energy::Kj);
        c.insert("flow".into(), "medium".into());
        c.insert("feel".into(), "cramps,tired".into());
        save("cycle_day", &c, &mut k, &phone, Energy::Kj).unwrap();
        let again = start("cycle_day", &k, &phone, Energy::Kj);
        assert_eq!(again.get("feel").map(String::as_str), Some("cramps,tired"));
    }
}
