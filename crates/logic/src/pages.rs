//! Health's Settings (handover §7): the main page's own sections (Your health · Tracking · Watches) in the family
//! order, those pages and Notifications, built from Plenty Core's rows. Every other page is Plenty Core's.

use plenty_ui::settings::make::{action, choice, note, opens, page, section, toggle};
use plenty_ui::settings::{ids, App, Page, Row, Value};
use serde_json::json;

use crate::keep::Settings;
use crate::view::clock_of;
use crate::{fill, w};

/// You.
pub const YOU: &str = "hl_you";
/// Goals.
pub const GOALS: &str = "hl_goals";
/// Today.
pub const TODAY: &str = "hl_today_page";
/// Food.
pub const FOOD: &str = "hl_food_page";
/// Water.
pub const WATER: &str = "hl_water_page";
/// Move and workouts.
pub const MOVE: &str = "hl_move_page";
/// Sleep.
pub const SLEEP: &str = "hl_sleep_page";
/// Cycle.
pub const CYCLE: &str = "hl_cycle_page";
/// Watches and Health Connect.
pub const WATCHES: &str = "hl_watches";

/// The app, as Plenty Core's Settings sees it.
pub fn app() -> App {
    App {
        name: w("app_home_name"),
        description: w("hl_settings_line"),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![
            section(
                Some(&w("hl_your_health")),
                vec![
                    opens(&w("hl_you"), "you", YOU),
                    opens(&w("hl_goals"), "goals", GOALS),
                    opens(&w("hl_today"), "edit-today", TODAY),
                ],
            ),
            section(
                Some(&w("hl_tracking")),
                vec![
                    opens(&w("hl_food"), "food", FOOD),
                    opens(&w("hl_water"), "water", WATER),
                    opens(&w("hl_move_workouts"), "move", MOVE),
                    opens(&w("hl_sleep"), "sleep", SLEEP),
                    opens(&w("hl_cycle"), "cycle", CYCLE),
                ],
            ),
            section(
                Some(&w("hl_watches")),
                vec![opens(&w("hl_watches_hc"), "watch", WATCHES)],
            ),
        ],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-health#help".into()),
        version: crate::VERSION.into(),
        home_assistant: false,
        widgets: Vec::new(),
        bottom_bar: true,
        export: Default::default(),
    }
}

/// The crates, data and projects About thanks.
pub fn credits() -> Vec<String> {
    [
        "Plenty Core (GPL-3.0)",
        "Slint (GPL-3.0)",
        "jiff (MIT or Unlicense)",
        "serde and serde_json (MIT or Apache-2.0)",
        "csv (MIT or Unlicense)",
        "quick-xml (MIT)",
        "zip (MIT)",
        "rusqlite and SQLite (MIT, public domain)",
        "Australian Food Composition Database, Release 3, Food Standards Australia New Zealand (credited)",
        "Open Food Facts (Open Database Licence)",
        "2024 Adult Compendium of Physical Activities: Herrmann SD, Willis EA, Ainsworth BE and others, Journal of Sport and Health Science 13 (2024), pacompendium.com (MET values, cited)",
        "pdf-writer (MIT or Apache-2.0)",
        "Google's Health Connect client (Apache-2.0)",
        "Ideas from Chompass, OpenNutriTracker, HydroTracker, Gadgetbridge, Feeel, Google, Samsung, Apple, Flo and Clearblue (ideas only, no code)",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// Health Connect as Watches and Health Connect shows it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HcState {
    /// 0 missing (Android 8), 1 needs installing, 2 ready.
    pub status: i32,
    /// The sources found, in order.
    pub sources: Vec<String>,
    /// The last read (ms), 0 for never.
    pub last: i64,
    /// Now (ms).
    pub now: i64,
    /// The problem at the last read.
    pub problem: String,
    /// Reading older than 30 days is allowed.
    pub history: bool,
}

/// What the pages need besides the settings.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Extra {
    /// About you's values: (name, birthday, sex, gender, height, step length).
    pub you: [String; 6],
    /// Health Connect.
    pub hc: HcState,
    /// "kJ" or "Cal" (Format).
    pub energy: String,
}

fn t(s: &Settings, title: &str, key: &'static str, info: Option<&str>) -> Row {
    toggle(&w(title), info.map(w).as_deref(), key, s.bool(key), None)
}

fn half_hours() -> Vec<(Value, String)> {
    (0..48)
        .map(|i| (Value::Int(i * 30), clock_of((i * 30) as i32)))
        .collect()
}

/// The bedtime reminder's times: every half hour, with the one kept in its place among them (10:15 pm to start),
/// not added at the end.
fn bed_times(kept: i64) -> Vec<(Value, String)> {
    let mut v = half_hours();
    if !v.iter().any(|(x, _)| *x == Value::Int(kept)) {
        let at = v
            .iter()
            .position(|(x, _)| matches!(x, Value::Int(m) if *m > kept))
            .unwrap_or(v.len());
        v.insert(
            at,
            (
                Value::Int(kept),
                clock_of(i32::try_from(kept).unwrap_or(1335)),
            ),
        );
    }
    v
}

fn int(s: &Settings, key: &str, none: i64) -> Value {
    Value::Int(s.int(key).unwrap_or(none))
}

fn goal_row(s: &Settings, key: &'static str, id: &'static str, energy: &str) -> Row {
    let e = if energy == "Cal" {
        health::units::Energy::Cal
    } else {
        health::units::Energy::Kj
    };
    let v = s
        .int(key)
        .or_else(|| health::settings::default(key).and_then(|v| v.as_i64()));
    let unit = match key.replace("goal.weekend.", "goal.").as_str() {
        "goal.move_min" => " min".to_string(),
        "goal.water_ml" => " L".into(),
        "goal.sleep_min" => " h".into(),
        "goal.energy_kj" => format!(" {energy}"),
        "goal.weight_g" => " kg".into(),
        "goal.steps" => String::new(),
        _ => " g".into(),
    };
    let shown = v
        .map(|v| format!("{}{unit}", crate::forms::goal_shown(key, v, e)))
        .unwrap_or_else(|| "–".into());
    action(&crate::forms::goal_word(key), None, id, Some(&shown), false)
}

/// Health's own pages (and Notifications), or None for Plenty Core's.
pub fn own_page(id: &str, s: &Settings, x: &Extra) -> Option<Page> {
    Some(match id {
        YOU => {
            let labels = [
                "hl_your_name",
                "hl_birthday",
                "hl_sex",
                "hl_gender",
                "hl_height",
                "hl_step_length",
            ];
            let rows: Vec<Row> = labels
                .iter()
                .zip(x.you.iter())
                .map(|(l, v)| {
                    action(
                        &w(l),
                        None,
                        "form:you",
                        Some(if v.is_empty() { "–" } else { v }),
                        false,
                    )
                })
                .collect();
            page(
                YOU,
                &w("hl_you"),
                &w("hl_about_you_line"),
                vec![
                    section(None, rows),
                    section(None, vec![note(&w("hl_privacy_card"))]),
                ],
            )
        }
        GOALS => {
            let e = x.energy.as_str();
            let mut sections = vec![
                section(
                    Some(&w("hl_your_day")),
                    vec![choice(
                        &w("hl_day_starts"),
                        Some(&w("hl_day_starts_info")),
                        "day.start_min",
                        half_hours(),
                        int(s, "day.start_min", 0),
                    )],
                ),
                section(
                    Some(&w("hl_every_day")),
                    vec![
                        goal_row(s, "goal.steps", "num:goal.steps", e),
                        goal_row(s, "goal.move_min", "num:goal.move_min", e),
                        goal_row(s, "goal.water_ml", "num:goal.water_ml", e),
                        goal_row(s, "goal.sleep_min", "num:goal.sleep_min", e),
                        goal_row(s, "goal.energy_kj", "num:goal.energy_kj", e),
                        goal_row(s, "goal.protein_g", "num:goal.protein_g", e),
                        goal_row(s, "goal.carb_g", "num:goal.carb_g", e),
                        goal_row(s, "goal.fat_g", "num:goal.fat_g", e),
                        goal_row(s, "goal.fibre_g", "num:goal.fibre_g", e),
                        t(s, "hl_weekend_goals", "goal.weekend_on", None),
                    ],
                ),
            ];
            if s.bool("goal.weekend_on") {
                sections.push(section(
                    Some(&w("hl_weekend_label")),
                    vec![
                        goal_row(s, "goal.weekend.steps", "num:goal.weekend.steps", e),
                        goal_row(s, "goal.weekend.move_min", "num:goal.weekend.move_min", e),
                        goal_row(s, "goal.weekend.water_ml", "num:goal.weekend.water_ml", e),
                        goal_row(s, "goal.weekend.sleep_min", "num:goal.weekend.sleep_min", e),
                        goal_row(s, "goal.weekend.energy_kj", "num:goal.weekend.energy_kj", e),
                    ],
                ));
            }
            sections.push(section(
                None,
                vec![goal_row(s, "goal.weight_g", "num:goal.weight_g", e)],
            ));
            sections.push(section(
                None,
                vec![
                    note(&w("hl_goals_info")),
                    action(&w("hl_link_move"), None, "link:move", None, false),
                    action(&w("hl_link_eat"), None, "link:eat", None, false),
                ],
            ));
            page(GOALS, &w("hl_goals"), &w("hl_goals_line"), sections)
        }
        TODAY => page(
            TODAY,
            &w("hl_today"),
            &w("hl_today_line"),
            vec![section(
                None,
                vec![action(
                    &w("hl_edit_today"),
                    None,
                    "page:edit_today",
                    None,
                    false,
                )],
            )],
        ),
        FOOD => {
            let plan = s.text("fast.plan");
            let mut plans: Vec<(Value, String)> = health::fast::PLANS
                .iter()
                .map(|p| (Value::Text(p.to_string()), p.to_string()))
                .collect();
            plans.push((Value::Text("own".into()), w("hl_plan_own")));
            let chosen = if health::fast::PLANS.contains(&plan.as_str()) {
                plan.clone()
            } else {
                "own".into()
            };
            page(
                FOOD,
                &w("hl_food"),
                &w("hl_food_settings_line"),
                vec![
                    section(
                        Some(&w("hl_logging")),
                        vec![
                            action(
                                &w("hl_meals"),
                                None,
                                "form:meals",
                                Some(&s.meals().join(", ")),
                                false,
                            ),
                            choice(
                                &w("hl_split"),
                                None,
                                "food.split",
                                vec![
                                    (Value::Text("even".into()), w("hl_split_even")),
                                    (Value::Text("standard".into()), w("hl_split_standard")),
                                    (Value::Text("five".into()), w("hl_split_five")),
                                    (Value::Text("two".into()), w("hl_split_two")),
                                ],
                                Value::Text(s.text("food.split")),
                            ),
                            t(s, "hl_grams_first", "food.grams_first", None),
                            action(
                                &w("hl_energy"),
                                None,
                                "open_format",
                                Some(&fill("hl_from_format", &[&x.energy])),
                                false,
                            ),
                        ],
                    ),
                    section(
                        Some(&w("hl_nutrients")),
                        vec![
                            t(s, "hl_n_label_set", "food.n.label", Some("hl_as_labels")),
                            t(s, "hl_n_satfat_set", "food.n.satfat", None),
                        ],
                    ),
                    section(
                        Some(&w("hl_more_nutrients")),
                        vec![
                            t(s, "hl_n_calcium", "food.n.calcium", None),
                            t(s, "hl_n_iron", "food.n.iron", None),
                            t(s, "hl_n_potassium", "food.n.potassium", None),
                            t(s, "hl_n_magnesium", "food.n.magnesium", None),
                            t(s, "hl_n_vitd", "food.n.vitd", None),
                            t(s, "hl_n_b12", "food.n.b12", None),
                            t(s, "hl_n_caffeine", "food.n.caffeine", None),
                        ],
                    ),
                    section(
                        Some(&w("hl_fasting")),
                        vec![
                            toggle(
                                &w("hl_fasting"),
                                Some(&w("hl_fasting_off_info")),
                                "fast.on",
                                s.bool("fast.on"),
                                None,
                            ),
                            choice(&w("hl_plan"), None, "fast.plan", plans, Value::Text(chosen)),
                        ],
                    ),
                    section(
                        Some(&w("hl_where_foods")),
                        vec![
                            action(
                                &w("hl_australian_list"),
                                Some(&w("hl_afcd_info")),
                                "afcd_info",
                                Some(&w("hl_built_in")),
                                false,
                            ),
                            toggle(
                                &w("hl_going_online_off"),
                                Some(&w("hl_off_info")),
                                "online.off",
                                s.bool("online.off"),
                                None,
                            ),
                        ],
                    ),
                ],
            )
        }
        WATER => {
            let every = [30, 60, 90, 120, 180]
                .iter()
                .map(|m| (Value::Int(*m), crate::view::hours_min(*m)))
                .collect();
            page(
                WATER,
                &w("hl_water"),
                &w("hl_water_settings_line"),
                vec![
                    section(
                        None,
                        vec![action(
                            &w("hl_your_drinks_set"),
                            None,
                            "page:drinks",
                            None,
                            false,
                        )],
                    ),
                    section(
                        Some(&w("hl_reminders")),
                        vec![
                            t(s, "hl_reminders", "water.remind_on", None),
                            choice(
                                &w("hl_every"),
                                None,
                                "water.remind_every",
                                every,
                                int(s, "water.remind_every", 120),
                            ),
                            choice(
                                &w("hl_from"),
                                None,
                                "water.remind_from",
                                half_hours(),
                                int(s, "water.remind_from", 480),
                            ),
                            choice(
                                &w("hl_until"),
                                None,
                                "water.remind_until",
                                half_hours(),
                                int(s, "water.remind_until", 1200),
                            ),
                            t(s, "hl_not_asleep", "water.remind_skip_sleep", None),
                            t(s, "hl_stop_goal", "water.remind_stop_goal", None),
                        ],
                    ),
                ],
            )
        }
        MOVE => page(
            MOVE,
            &w("hl_move_workouts"),
            &w("hl_move_settings_line"),
            vec![
                section(
                    None,
                    vec![t(
                        s,
                        "hl_phone_steps",
                        "move.phone_steps",
                        Some("hl_phone_steps_info"),
                    )],
                ),
                section(
                    None,
                    vec![action(
                        &w("hl_move_count"),
                        Some(&w("hl_move_count_info")),
                        "move_info",
                        None,
                        false,
                    )],
                ),
                section(None, vec![t(s, "hl_goal_notify", "notify.goals", None)]),
            ],
        ),
        SLEEP => page(
            SLEEP,
            &w("hl_sleep"),
            &w("hl_sleep_settings_line"),
            vec![
                section(
                    None,
                    vec![
                        goal_row(s, "goal.sleep_min", "num:goal.sleep_min", &x.energy),
                        t(s, "hl_naps_count", "sleep.naps", Some("hl_naps_info")),
                        t(s, "hl_show_stages", "sleep.stages", Some("hl_stages_info")),
                    ],
                ),
                section(
                    Some(&w("hl_bedtime_reminder")),
                    vec![
                        t(s, "hl_bedtime_reminder", "sleep.bed_remind", None),
                        choice(
                            &w("hl_time"),
                            None,
                            "sleep.bed_time",
                            bed_times(s.int("sleep.bed_time").unwrap_or(1335)),
                            int(s, "sleep.bed_time", 1335),
                        ),
                        choice(
                            &w("hl_remind_on"),
                            None,
                            "sleep.bed_days",
                            vec![
                                (Value::Text("every".into()), w("hl_every_night")),
                                (Value::Text("weeknights".into()), w("hl_weeknights")),
                            ],
                            Value::Text(s.text("sleep.bed_days")),
                        ),
                    ],
                ),
                section(
                    None,
                    vec![action(
                        &w("hl_sleep_from"),
                        None,
                        "priority:sleep",
                        Some(&priority_words(s, "hc.priority.sleep")),
                        false,
                    )],
                ),
            ],
        ),
        CYCLE => {
            let mut rows = vec![t(s, "hl_track_cycle_set", "cycle.on", None)];
            if s.bool("cycle.on") {
                let days = |a: i64, b: i64| {
                    (a..=b)
                        .map(|d| (Value::Int(d), format!("{d} days")))
                        .collect::<Vec<_>>()
                };
                let times = || {
                    std::iter::once((Value::Int(-1), w("hl_off")))
                        .chain(half_hours())
                        .collect::<Vec<_>>()
                };
                rows.extend([
                    choice(
                        &w("hl_cycle_for"),
                        None,
                        "cycle.purpose",
                        vec![
                            (Value::Text("due".into()), w("hl_purpose_due")),
                            (Value::Text("baby".into()), w("hl_purpose_baby")),
                            (Value::Text("record".into()), w("hl_purpose_record")),
                        ],
                        Value::Text(s.text("cycle.purpose")),
                    ),
                    t(s, "hl_show_fertile", "cycle.fertile", None),
                    choice(
                        &w("hl_period_len"),
                        None,
                        "cycle.period_len",
                        days(2, 10),
                        int(s, "cycle.period_len", 5),
                    ),
                    choice(
                        &w("hl_cycle_len"),
                        None,
                        "cycle.cycle_len",
                        days(15, 60),
                        int(s, "cycle.cycle_len", 28),
                    ),
                    choice(
                        &w("hl_pause"),
                        None,
                        "cycle.pause",
                        vec![
                            (Value::Text("off".into()), w("hl_off")),
                            (Value::Text("pregnant".into()), w("hl_pregnant")),
                            (Value::Text("breastfeeding".into()), w("hl_breastfeeding")),
                            (Value::Text("menopause".into()), w("hl_menopause")),
                            (Value::Text("other".into()), w("hl_w_other")),
                        ],
                        Value::Text(s.text("cycle.pause")),
                    ),
                    t(s, "hl_log_sex", "cycle.log_sex", None),
                    choice(
                        &w("hl_ch_due"),
                        None,
                        "cycle.remind_due",
                        vec![
                            (Value::Int(-1), w("hl_off")),
                            (Value::Int(0), w("hl_on_the_day")),
                            (Value::Int(1), fill("hl_days_before", &["1"])),
                            (Value::Int(2), fill("hl_days_before", &["2"])),
                            (Value::Int(3), fill("hl_days_before", &["3"])),
                        ],
                        int(s, "cycle.remind_due", -1),
                    ),
                    choice(
                        &w("hl_ch_pill"),
                        None,
                        "cycle.remind_pill",
                        times(),
                        int(s, "cycle.remind_pill", -1),
                    ),
                    choice(
                        &w("hl_ch_log"),
                        None,
                        "cycle.remind_log",
                        times(),
                        int(s, "cycle.remind_log", -1),
                    ),
                    t(
                        s,
                        "hl_phone_only",
                        "cycle.phone_only",
                        Some("hl_phone_only_info"),
                    ),
                    t(s, "hl_cycle_lock", "cycle.lock", None),
                    t(s, "hl_on_today", "cycle.on_today", None),
                    t(s, "hl_cycle_hc", "cycle.hc", None),
                    action(&w("hl_cycle_report"), None, "cycle_report", None, false),
                ]);
            }
            let mut sections = vec![section(None, rows)];
            sections.push(section(
                None,
                vec![action(
                    &w("hl_delete_cycle"),
                    None,
                    "delete_cycle",
                    None,
                    true,
                )],
            ));
            page(
                CYCLE,
                &w("hl_cycle"),
                &w("hl_cycle_settings_line"),
                sections,
            )
        }
        WATCHES => watches(s, &x.hc),
        ids::NOTIFICATIONS => notifications(s),
        _ => return None,
    })
}

fn priority_words(s: &Settings, key: &str) -> String {
    let list = s.list(key);
    if list.is_empty() {
        w("hl_priority_default")
    } else {
        list.iter()
            .map(|p| crate::view::source_name(p))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Watches and Health Connect (handover §7.10).
pub fn watches(s: &Settings, hc: &HcState) -> Page {
    let status = match hc.status {
        2 => {
            let from = if hc.sources.is_empty() {
                w("hl_no_sources")
            } else {
                hc.sources
                    .iter()
                    .map(|p| crate::view::source_name(p))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let when = if hc.last <= 0 {
                w("hl_never")
            } else {
                plenty_ui::settings::ago(hc.last, hc.now)
            };
            Row::Status {
                headline: w("hl_hc_connected"),
                lines: vec![fill("hl_hc_reading_from", &[&from, &when])],
                problem: Some(hc.problem.clone()).filter(|p| !p.is_empty()),
                ok: hc.problem.is_empty(),
            }
        }
        1 => Row::Status {
            headline: w("hl_hc_missing"),
            lines: Vec::new(),
            problem: None,
            ok: false,
        },
        _ => Row::Status {
            headline: w("hl_hc_missing"),
            lines: vec![w("hl_hc_needs_9")],
            problem: None,
            ok: false,
        },
    };
    let mut head = vec![status];
    match hc.status {
        2 => {
            head.push(action(&w("hl_read_now"), None, "read_now", None, false));
            head.push(action(&w("hl_open_hc"), None, "open_hc", None, false));
        }
        1 => head.push(action(&w("hl_get_hc"), None, "get_hc", None, false)),
        _ => {}
    }
    page(
        WATCHES,
        &w("hl_watches_hc"),
        &w("hl_hc_header"),
        vec![
            section(None, head),
            section(
                Some(&w("hl_what_reads")),
                vec![
                    t(s, "hl_r_steps", "hc.read.steps", None),
                    t(s, "hl_r_workouts", "hc.read.workouts", None),
                    t(s, "hl_r_sleep", "hc.read.sleep", None),
                    t(s, "hl_r_heart", "hc.read.heart", None),
                    t(s, "hl_r_body", "hc.read.body", None),
                    t(s, "hl_r_vitals", "hc.read.vitals", None),
                    t(s, "hl_r_nutrition", "hc.read.nutrition", None),
                ],
            ),
            section(
                Some(&w("hl_what_writes")),
                vec![
                    t(s, "hl_w_nutrition", "hc.write.nutrition", None),
                    t(s, "hl_w_weight", "hc.write.weight", None),
                    t(s, "hl_w_workouts", "hc.write.workouts", None),
                ],
            ),
            section(
                Some(&w("hl_two_apps")),
                vec![
                    action(
                        &w("hl_steps"),
                        None,
                        "priority:steps",
                        Some(&priority_words(s, "hc.priority.steps")),
                        false,
                    ),
                    action(
                        &w("hl_sleep"),
                        None,
                        "priority:sleep",
                        Some(&priority_words(s, "hc.priority.sleep")),
                        false,
                    ),
                    action(
                        &w("hl_heart_rate"),
                        None,
                        "priority:heart",
                        Some(&priority_words(s, "hc.priority.heart")),
                        false,
                    ),
                    action(
                        &w("hl_weight"),
                        None,
                        "priority:weight",
                        Some(&priority_words(s, "hc.priority.weight")),
                        false,
                    ),
                ],
            ),
            section(
                Some(&w("hl_reading")),
                vec![
                    t(s, "hl_background", "hc.background", None),
                    action(
                        &w("hl_history"),
                        None,
                        "hc_history",
                        Some(&w(if hc.history {
                            "hl_allowed"
                        } else {
                            "hl_not_allowed"
                        })),
                        false,
                    ),
                ],
            ),
        ],
    )
}

/// Settings › Notifications (handover §8.12): each kind can be turned off.
pub fn notifications(s: &Settings) -> Page {
    let mut rows = vec![
        t(s, "hl_ch_water", "water.remind_on", None),
        t(s, "hl_ch_bedtime", "sleep.bed_remind", None),
        t(s, "hl_ch_fasting", "fast.tell_done", None),
        t(s, "hl_ch_goals", "notify.goals", None),
        t(s, "hl_ch_problem", "notify.hc_problem", None),
        choice(
            &w("hl_lock_screen"),
            None,
            "notify.lock",
            vec![
                (Value::Text("everything".into()), w("hl_lock_everything")),
                (Value::Text("words".into()), w("hl_lock_words")),
                (Value::Text("nothing".into()), w("hl_lock_nothing")),
            ],
            Value::Text(s.text("notify.lock")),
        ),
    ];
    if s.bool("cycle.on") {
        rows.push(action(
            &w("hl_cycle_reminders"),
            None,
            "settings:cycle",
            None,
            false,
        ));
    }
    page(
        ids::NOTIFICATIONS,
        &w("plenty_section_notifications"),
        &w("hl_notif_line"),
        vec![
            section(None, rows),
            section(
                None,
                vec![action(
                    &w("plenty_notifications_system"),
                    Some(&w("plenty_notifications_system_info")),
                    "android_notifications",
                    None,
                    false,
                )],
            ),
        ],
    )
}

/// A choice or switch made on one of Health's pages, as kept (`-1` is off for the times and Period's due). False
/// for a key that isn't Health's.
pub fn value(key: &str, v: &Value) -> Option<serde_json::Value> {
    health::settings::default(key)?;
    Some(match v {
        Value::Bool(b) => json!(*b),
        Value::Int(-1) if matches!(key, "cycle.remind_pill" | "cycle.remind_log") => {
            serde_json::Value::Null
        }
        Value::Int(i) => json!(*i),
        Value::Text(t) => json!(t),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_pages_build() {
        let mut s = Settings::default();
        s.put("cycle.on", json!(true));
        s.put("goal.weekend_on", json!(true));
        let x = Extra {
            energy: "kJ".into(),
            ..Extra::default()
        };
        for id in [
            YOU,
            GOALS,
            TODAY,
            FOOD,
            WATER,
            MOVE,
            SLEEP,
            CYCLE,
            WATCHES,
            ids::NOTIFICATIONS,
        ] {
            let p = own_page(id, &s, &x).unwrap();
            assert!(!p.sections.is_empty(), "{id}");
        }
        assert!(own_page(ids::ABOUT, &s, &x).is_none());
        assert_eq!(
            value("cycle.remind_pill", &Value::Int(-1)),
            Some(serde_json::Value::Null)
        );
        assert_eq!(value("goal.steps", &Value::Int(9000)), Some(json!(9000)));
        assert_eq!(value("plenty_bold", &Value::Bool(true)), None);
        assert_eq!(app().own.len(), 3);
    }
}
