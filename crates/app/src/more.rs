//! Plenty Core's shared Settings pages with Health's own parts (handover §7.11): Plenty Connect (what Health sends
//! and what stays), Backups, Permissions (grouped: "So Health can read your watch" and "For the extras"), Your data
//! (the Health file, CSV and bringing in from other apps), Make it yours' widgets, and Sync with another device.

use health_logic::phone::jobs;
use health_logic::{data, fill, w};
use plenty_ui::settings::{Page, Row, Section};

use crate::{AppPhone, HealthWindow, Ui};

/// Your data's own section (handover §7.11: Other apps and files).
pub fn your_data() -> Vec<Section> {
    use plenty_ui::settings::make::{action, section};
    vec![section(
        Some(&w("hl_other_apps")),
        vec![
            action(&w("hl_in_apple"), None, "import:apple", None, false),
            action(&w("hl_in_ont"), None, "import:ont", None, false),
            action(&w("hl_in_openscale"), None, "import:openscale", None, false),
            action(&w("hl_in_weights"), None, "import:weights", None, false),
            action(&w("hl_out_food_csv"), None, "export:food_csv", None, false),
        ],
    )]
}

/// Make it yours with Health's widgets.
pub fn make_it_yours(st: &Ui) -> Page {
    let mut app = health_logic::pages::app();
    app.widgets = widgets();
    plenty_ui::settings::make_it_yours_with(
        &st.shared.choices,
        &app,
        st.shared.choices.bar.unwrap_or(health_logic::BAR),
        st.shared.choices.accent.unwrap_or(health_logic::ACCENT),
        Vec::new(),
    )
}

/// Make it yours' widget rows (handover §7.11).
pub fn widgets() -> Vec<Row> {
    use plenty_ui::settings::make::{action, note};
    vec![
        action(&w("hl_add_today_widget"), None, "add_widget", None, false),
        action(
            &w("hl_add_water_widget"),
            None,
            "add_widget_water",
            None,
            false,
        ),
        action(
            &w("hl_add_steps_widget"),
            None,
            "add_widget_steps",
            None,
            false,
        ),
        action(
            &w("hl_add_tile"),
            Some(&w("hl_tile_line")),
            "add_tile",
            None,
            false,
        ),
        note(&w("hl_shortcuts_line")),
    ]
}

/// Your data's Choose what to export: a tick for your records, cycle data and your settings, then Export.
pub fn export_page(ticks: [bool; 3]) -> Page {
    use plenty_ui::settings::make::{action, page, section, toggle};
    page(
        EXPORT,
        &w("plenty_data_choose_export"),
        &w("hl_export_line"),
        vec![
            section(
                None,
                vec![
                    toggle(
                        &w("hl_export_records"),
                        None,
                        "hl_export.records",
                        ticks[0],
                        None,
                    ),
                    toggle(
                        &w("hl_export_cycle"),
                        None,
                        "hl_export.cycle",
                        ticks[1],
                        None,
                    ),
                    toggle(
                        &w("hl_export_settings"),
                        None,
                        "hl_export.settings",
                        ticks[2],
                        None,
                    ),
                ],
            ),
            section(
                None,
                vec![action(
                    &w("hl_export_go"),
                    None,
                    "hl_export_go",
                    None,
                    false,
                )],
            ),
        ],
    )
}

/// Choose what to export's page.
pub const EXPORT: &str = "hl_export";

/// A tick on Choose what to export; false when it isn't one.
pub fn export_tick(st: &mut Ui, key: &str, on: bool) -> bool {
    let i = match key {
        "hl_export.records" => 0,
        "hl_export.cycle" => 1,
        "hl_export.settings" => 2,
        _ => return false,
    };
    if let Some(t) = st.export.get_mut(i) {
        *t = on;
    }
    true
}

/// Your data's and Backups' actions; true when it was one of them.
pub fn data_action(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) -> bool {
    match id {
        // Choose what to export: its ticks first (it went straight to the share sheet with everything)
        "choose_export" => {
            st.nav.open(EXPORT);
            crate::show_settings(win, st, phone);
            true
        }
        "hl_export_go" => {
            let [records, cycle, settings] = st.export;
            match data::export(&st.k, records, cycle, settings) {
                Ok(file) => {
                    if let Err(e) = phone.share_files(&[(
                        data::backup_name(phone),
                        "application/zip".into(),
                        file,
                    )]) {
                        crate::say(win, &e, false);
                    }
                }
                Err(e) => crate::say(win, &e, false),
            }
            true
        }
        // Transfer between devices (Plenty Core 0.32.0's Tapped::Move): everything to a file where the person
        // chooses, once over the Wi-Fi to a device nearby, from another device's code, and What's stored
        "move_save" => {
            match data::backup(&st.k, false) {
                Ok(file) => {
                    let name = data::backup_name(phone);
                    let shown = name.clone();
                    phone.save_file(
                        &name,
                        "application/zip",
                        file,
                        Box::new(move |ok| {
                            if ok {
                                crate::later(move |win, _st, _phone| {
                                    crate::say(win, &fill("plenty_move_saved", &[&shown]), false);
                                });
                            }
                        }),
                    );
                }
                Err(e) => crate::say(win, &e, false),
            }
            true
        }
        "move_nearby" => {
            send_nearby(win, st, phone);
            true
        }
        "move_scan" => {
            phone.scan_code(
                &w("plenty_move_scan"),
                Box::new(|code| {
                    let Some(code) = code else { return };
                    crate::later(move |win, _st, _phone| receive_nearby(win, &code));
                }),
            );
            true
        }
        "whats_stored" => {
            let n =
                st.k.store
                    .list(health::COLLECTION)
                    .map(|l| l.len())
                    .unwrap_or(0)
                    + st.k.store.list(health::CYCLE).map(|l| l.len()).unwrap_or(0);
            let own = vec![fill("hl_stored_records", &[&n.to_string()])];
            let (title, body) =
                plenty_ui::transfer::whats_stored(phone.data_dir().as_deref(), &own);
            crate::ask(win, st, "", &title, &body, &w("ok"), false);
            true
        }
        "backup_now" | "move_share" => {
            match data::backup(&st.k, false) {
                Ok(file) => {
                    if let Err(e) = phone.share_files(&[(
                        data::backup_name(phone),
                        "application/zip".into(),
                        file,
                    )]) {
                        crate::say(win, &e, false);
                    }
                }
                Err(e) => crate::say(win, &e, false),
            }
            true
        }
        "export:food_csv" => {
            match data::food_csv(&st.k, phone) {
                Ok(csv) => {
                    let _ = phone.share_files(&[(
                        "plenty-health-food.csv".into(),
                        "text/csv".into(),
                        csv,
                    )]);
                }
                Err(e) => crate::say(win, &e, false),
            }
            true
        }
        "choose_import" | "move_from_file" | "import:apple" | "import:ont" | "import:openscale"
        | "import:weights" => {
            let what = id.strip_prefix("import:").unwrap_or("").to_string();
            let mime = match what.as_str() {
                "" => "application/*",
                "apple" | "ont" => "*/*",
                _ => "text/*",
            };
            phone.pick_file(
                mime,
                Box::new(move |got| {
                    let Some(bytes) = got else { return };
                    crate::later(move |win, st, phone| {
                        let said = if what.is_empty() {
                            match data::restore(&mut st.k, phone, &bytes) {
                                Ok(n) => fill("hl_restored", &[&n.to_string()]),
                                Err(e) => e,
                            }
                        } else {
                            match data::bring_in(&mut st.k, phone, &what, &bytes) {
                                Ok((0, 0, 0)) => w("hl_imported_none"),
                                Ok((wt, meals, _)) => {
                                    fill("hl_imported", &[&wt.to_string(), &meals.to_string()])
                                }
                                Err(e) => e,
                            }
                        };
                        crate::say(win, &said, false);
                        if !st.k.state.welcomed {
                            // brought in from first open: on to Today
                            health_logic::act::welcomed(&mut st.k);
                            win.set_tab(0);
                            win.set_screen(0);
                        }
                        if win.get_screen() == 1 {
                            crate::show_settings(win, st, phone);
                        } else {
                            crate::refresh(win, st, phone);
                        }
                    });
                }),
            );
            true
        }
        _ => false,
    }
}

/// Send to a device nearby: everything offered once over the Wi-Fi, its code shown for the other device to scan
/// (Plenty Core's `lan`). The code closes itself once it's been fetched.
fn send_nearby(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((host, package)) = phone.nearby() else {
        crate::say(win, &w("plenty_move_no_wifi"), false);
        return;
    };
    let bytes = match data::backup(&st.k, false) {
        Ok(b) => b,
        Err(e) => {
            crate::say(win, &e, false);
            return;
        }
    };
    let app = w("app_name");
    match plenty_backup::lan::send(&host, &package, &app, bytes) {
        Ok((offer, sender)) => {
            let title = w("plenty_move_nearby");
            win.set_qr_title(title.clone().into());
            if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&offer.link(), 6) {
                let buf =
                    slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
                win.set_qr_code(slint::Image::from_rgba8(buf));
            }
            win.set_qr_hint(fill("plenty_move_nearby_hint", &[&app]).into());
            win.set_dialog(12);
            std::thread::spawn(move || {
                let sent = sender.join().unwrap_or(false);
                crate::later(move |win, _st, _phone| {
                    if win.get_dialog() == 12 && win.get_qr_title().as_str() == title {
                        win.set_dialog(0);
                    }
                    if sent {
                        crate::say(win, &w("plenty_move_nearby_done"), false);
                    }
                });
            });
        }
        Err(_) => crate::say(win, &w("plenty_move_no_wifi"), false),
    }
}

/// Scan another device's code: what it offers, fetched over the Wi-Fi and brought back as a backup file would be.
fn receive_nearby(win: &HealthWindow, code: &str) {
    let Some(offer) = plenty_backup::lan::Offer::parse(code.trim()) else {
        crate::say(win, &w("plenty_move_failed"), false);
        return;
    };
    crate::say(win, &w("plenty_move_receiving"), false);
    std::thread::spawn(move || {
        let mut got = Vec::new();
        let ok = plenty_backup::lan::receive(&offer, &mut got).is_ok() && !got.is_empty();
        crate::later(move |win, st, phone| {
            if !ok {
                crate::say(win, &w("plenty_move_failed"), false);
                return;
            }
            let said = match data::restore(&mut st.k, phone, &got) {
                Ok(n) => fill("hl_restored", &[&n.to_string()]),
                Err(e) => e,
            };
            crate::say(win, &said, false);
            crate::refresh(win, st, phone);
        });
    });
}

/// Picks the folder backups go to (kept on this phone only).
pub fn pick_backup_folder(win: &HealthWindow, phone: &dyn AppPhone) {
    let _ = win;
    phone.pick_folder(Box::new(move |got| {
        let Some(tree) = got else { return };
        crate::later(move |win, st, phone| {
            st.k.state.backup_tree = tree.clone();
            let _ = st.k.save();
            let said = match phone.backup_to_folder(&st.k, &tree) {
                Ok(()) => w("hl_backup_folder_set"),
                Err(e) => e,
            };
            crate::say(win, &said, false);
            crate::show_settings(win, st, phone);
        });
    }));
}

/// "Disconnect this app" and "Disconnect all Plenty apps": asks first.
pub fn leave_ask(win: &HealthWindow, st: &mut Ui, all: bool) {
    let (title, text) = if all {
        (
            w("plenty_connect_leave_all"),
            w("plenty_connect_leave_all_info"),
        )
    } else {
        (
            w("plenty_connect_leave"),
            w("plenty_connect_leave_one_confirm").replace("%1$s", &w("plenty_connect")),
        )
    };
    crate::ask(
        win,
        st,
        if all { "leave_all" } else { "leave_one" },
        &title,
        &text,
        &title,
        true,
    );
}

/// Leaves the server (away from the screen), then says so. What's on this phone stays.
pub fn leave(win: &HealthWindow, phone: &dyn AppPhone, all: bool) {
    let _ = win;
    let Some(c) = phone.client() else { return };
    std::thread::spawn(move || {
        let r = c.leave(all).map_err(|e| e.message);
        crate::later(move |win, st, phone| {
            if r.is_ok() {
                phone.every(jobs::SYNC, 0);
            }
            let said = r
                .map(|_| w("plenty_connect_left_keep"))
                .unwrap_or_else(|e| e);
            crate::say(win, &said, false);
            crate::show_settings(win, st, phone);
        });
    });
}

/// Settings › Plenty Connect: Plenty Core's page, filled from the client, with what Health sends and what stays.
pub fn connect_page(phone: &dyn AppPhone) -> Page {
    use plenty_ui::settings::{Connect, Encrypted, SyncNow};
    let c = phone.client();
    let joined = c.as_ref().is_some_and(|c| c.is_joined());
    let info = phone
        .data_dir()
        .map(|d| health_logic::keep::SyncInfo::read(&d))
        .unwrap_or_default();
    let encrypted = match c.as_ref() {
        Some(c) if c.needs_rejoin() => Encrypted::Rejoin,
        Some(c) if c.is_key_checked() => Encrypted::Yes,
        Some(c) if c.is_encrypted() => Encrypted::Unchecked,
        _ => Encrypted::No,
    };
    let (cycle_on, cycle_here) = phone
        .data_dir()
        .and_then(|d| health_logic::keep::Kept::open(&d).ok())
        .map(|k| {
            (
                k.settings.bool("cycle.on"),
                k.settings.bool("cycle.phone_only"),
            )
        })
        .unwrap_or((false, false));
    // (kind, its words, on): the words went in the kind's place, so the switches showed no words once joined
    // (Household 50432355280)
    let mut kinds = vec![
        ("records".to_string(), w("hl_sends_1"), true),
        ("foods".to_string(), w("hl_sends_2"), true),
        ("goals".to_string(), w("hl_sends_goals"), true),
        ("readings".to_string(), w("hl_sends_readings"), true),
    ];
    if cycle_on && !cycle_here {
        kinds.push(("cycle".to_string(), w("hl_sends_cycle"), true));
    }
    let mut stays = vec![w("hl_stays")];
    if cycle_here {
        stays.push(w("hl_stays_cycle"));
    }
    let p = plenty_ui::settings::connect(&Connect {
        description: None,
        note: None,
        joined,
        needs_rejoin: c.as_ref().is_some_and(|c| c.needs_rejoin()),
        server: c.as_ref().and_then(|c| c.server_name()),
        person: c.as_ref().and_then(|c| c.person_name()),
        device: c.as_ref().and_then(|c| c.device_name()),
        home: c.as_ref().and_then(|c| c.home()),
        away: c.as_ref().and_then(|c| c.away()),
        encrypted,
        last_sync: info.last,
        now: phone.now(),
        last_problem: Some(info.problem).filter(|p| !p.is_empty()),
        sync_now: SyncNow::Idle,
        waiting_for: None,
        every: if info.minutes > 0 { info.minutes } else { 15 },
        kinds,
        stays_here: stays,
        welcome_back: None,
    });
    // Plenty Core 0.33.0: the page's one Join Plenty Connect row opens the one join flow (Tapped::Join)
    p
}

/// Settings › Backups: Plenty Core's page with what Health has (a backup a day, the newest 7 kept, a second copy in
/// a folder the person picks, and Back up now).
pub fn backups_page(st: &Ui, phone: &dyn AppPhone) -> Page {
    let last = phone
        .data_dir()
        .and_then(|d| std::fs::read_dir(d.join("backups")).ok())
        .and_then(|d| {
            d.filter_map(|e| e.ok()?.metadata().ok()?.modified().ok())
                .max()
        })
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let tree = &st.k.state.backup_tree;
    let mut p = plenty_ui::settings::backups(&plenty_ui::settings::Backups {
        folder: (!tree.is_empty()).then(|| folder_name(tree)),
        every: "DAILY".into(),
        password: false,
        joined: false,
        to_connect: false,
        last,
        now: phone.now(),
        problem: None,
        keep: 7,
    });
    for s in &mut p.sections {
        s.rows.retain(|r| matches!(r, Row::Action { .. }));
    }
    p.sections.push(Section {
        label: None,
        rows: vec![plenty_ui::settings::make::note(&w("hl_backups_note"))],
    });
    p
}

fn folder_name(tree: &str) -> String {
    let id = tree
        .rsplit('/')
        .next()
        .unwrap_or(tree)
        .replace("%3A", ":")
        .replace("%2F", "/")
        .replace("%20", " ");
    let name = id.rsplit(['/', ':']).find(|s| !s.is_empty()).unwrap_or("");
    if name.is_empty() || name == "primary" {
        w("hl_phone_storage")
    } else {
        name.to_string()
    }
}

/// Settings › Permissions, grouped (handover §7.11). Health never asks for location, contacts, microphone or files.
pub fn permissions_page(phone: &dyn AppPhone) -> Page {
    use plenty_ui::settings::{permissions_grouped, Need, NeedGroup};
    let hc = if phone.hc_status() == crate::HcStatus::Ready {
        vec![
            Need {
                id: "health_connect",
                title: w("hl_perm_hc"),
                why: w("hl_perm_hc_why"),
                allowed: phone.allowed("health_connect"),
            },
            Need {
                id: "hc_history",
                title: w("hl_history"),
                why: w("hl_perm_history_why"),
                allowed: phone.hc_history(),
            },
        ]
    } else {
        Vec::new()
    };
    permissions_grouped(
        &[
            NeedGroup {
                label: w("hl_perm_watch"),
                needs: hc,
            },
            NeedGroup {
                label: w("hl_perm_extras"),
                needs: vec![
                    Need {
                        id: "activity",
                        title: w("hl_perm_activity"),
                        why: w("hl_perm_activity_why"),
                        allowed: phone.allowed("activity"),
                    },
                    Need {
                        id: "camera",
                        title: w("plenty_perm_camera"),
                        why: w("hl_perm_camera_why"),
                        allowed: phone.allowed("camera"),
                    },
                    Need {
                        id: "notifications",
                        title: w("plenty_perm_notifications"),
                        why: w("hl_perm_notify_why"),
                        allowed: phone.notifications_allowed(),
                    },
                    Need {
                        id: "exact_alarms",
                        title: w("hl_perm_alarms"),
                        why: w("hl_perm_alarms_why"),
                        allowed: phone.allowed("exact_alarms"),
                    },
                ],
            },
        ],
        Some(w("hl_perm_never")),
    )
}

// ---------------------------------------------------------------- Sync with another device

/// Pairing: stops the code being shown, and the person's answer to "Check the code".
#[derive(Default)]
pub struct Pairing {
    pub stop: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    pub answer: Option<std::sync::mpsc::Sender<bool>>,
    pub running: bool,
}

thread_local! {
    static PAIRING: std::cell::RefCell<Pairing> = std::cell::RefCell::new(Pairing::default());
}

fn pairing<R>(f: impl FnOnce(&mut Pairing) -> R) -> R {
    PAIRING.with(|p| f(&mut p.borrow_mut()))
}

/// Other ways to sync's pages (Plenty Core's), or None.
pub fn other_sync_page(phone: &dyn AppPhone, id: &str) -> Option<Page> {
    use plenty_ui::settings::{self, ids};
    if ![ids::OTHER_SYNC, settings::PHONE, "pair"].contains(&id) {
        return None;
    }
    let mut o = phone.other_sync_status()?;
    o.running = o.running || pairing(|p| p.running);
    Some(match id {
        ids::OTHER_SYNC => settings::other_sync(&o),
        settings::PHONE => settings::phone_sync(&o),
        _ => settings::pair_page(&w("app_name")),
    })
}

/// Other ways to sync's actions; true when it was one of them.
pub fn other_sync_action(
    win: &HealthWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
    row: usize,
) -> bool {
    match id {
        "phone_sync_now" => sync_now(win, st, phone),
        "pair" => {
            st.nav.open("pair");
            crate::show_settings(win, st, phone);
        }
        "pair_show" => pair(phone, None),
        "pair_scan" => {
            phone.scan_code(
                &w("plenty_sync_scan_prompt"),
                Box::new(move |code| {
                    let Some(code) = code else { return };
                    crate::later(move |win, _st, phone| {
                        crate::say(win, &w("plenty_sync_connecting"), false);
                        pair(phone, Some(code));
                    });
                }),
            );
        }
        "unpair" => {
            phone.unpair(row);
            crate::show_settings(win, st, phone);
        }
        _ => return false,
    }
    true
}

/// Sync now with the paired phones.
pub fn sync_now(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if pairing(|p| p.running) {
        return;
    }
    pairing(|p| p.running = true);
    crate::say(win, &w("plenty_sync_syncing"), false);
    crate::show_settings(win, st, phone);
    phone.other_sync(
        true,
        Box::new(move |problem| {
            crate::later(move |win, st, phone| {
                pairing(|p| p.running = false);
                crate::say(
                    win,
                    &problem.unwrap_or_else(|| w("plenty_sync_done")),
                    false,
                );
                if win.get_screen() == 1 {
                    crate::show_settings(win, st, phone);
                }
            });
        }),
    );
}

fn pair(phone: &dyn AppPhone, scanned: Option<String>) {
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    if scanned.is_none() {
        if let Some(old) = pairing(|p| p.stop.replace(stop.clone())) {
            old.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    let check: Box<dyn Fn(String, String) -> bool + Send + Sync> = Box::new(|name, code| {
        let (tx, rx) = std::sync::mpsc::channel::<bool>();
        crate::later(move |win, st, _phone| {
            pairing(|p| p.answer = Some(tx));
            win.set_dialog(0);
            let (title, body, yes, no) = plenty_ui::settings::pair_check(&name, &code);
            crate::ask(win, st, "pair", &title, &body, &yes, false);
            win.set_ask_no(no.into());
        });
        rx.recv_timeout(std::time::Duration::from_secs(180))
            .unwrap_or(false)
    });
    phone.pair(
        scanned,
        Box::new(|link| {
            crate::later(move |win, _st, _phone| {
                win.set_qr_title(w("plenty_sync_pair_title").into());
                if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&link, 6) {
                    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                        &px, wd, ht,
                    );
                    win.set_qr_code(slint::Image::from_rgba8(buf));
                }
                win.set_qr_hint(fill("plenty_sync_qr_hint", &[&w("app_name")]).into());
                win.set_dialog(12);
            });
        }),
        check,
        stop,
        Box::new(|r| {
            crate::later(move |win, st, phone| {
                pairing(|p| {
                    p.stop = None;
                    p.answer = None;
                });
                if win.get_dialog() == 12 {
                    win.set_dialog(0);
                }
                match r {
                    Ok(name) => {
                        if st.nav.stack.last().map(String::as_str) == Some("pair") {
                            st.nav.stack.pop();
                        }
                        crate::say(win, &fill("plenty_sync_paired_with", &[&name]), false);
                        crate::show_settings(win, st, phone);
                        sync_now(win, st, phone);
                    }
                    Err(problem) if problem.is_empty() => {}
                    Err(problem) => crate::say(win, &problem, false),
                }
            });
        }),
    );
}

/// The code was closed: nobody can use it any more.
pub fn code_closed() {
    if let Some(stop) = pairing(|p| p.stop.take()) {
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The answer to "Check the code".
pub fn pair_answered(yes: bool) {
    if let Some(tx) = pairing(|p| p.answer.take()) {
        let _ = tx.send(yes);
    }
}
