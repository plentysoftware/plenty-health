//! On Android: the app's start, the shell's hooks (reminders' buttons, background sync and Health Connect reads, the
//! widgets and the Add water tile) and the phone's side of the logic's `Phone` and the screens' [`crate::AppPhone`],
//! all through Plenty Core's shell.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use health_logic::hc::Got;
use health_logic::keep::Kept;
use health_logic::phone::{jobs, HcWrite, Notice, Phone, Planned};
use health_logic::{act, sync, w};
use plenty_shell::hconnect::{self, Kind};
use plenty_shell::phone::Phone as ShellPhone;
use plenty_sync::{AppInfo, Client, SystemClock};

use crate::{HcStatus, HealthWindow};

/// Plenty Connect's client, made once.
static CLIENT: OnceLock<Option<Arc<Client>>> = OnceLock::new();
/// The live channel's thread is running.
static LISTENING: AtomicBool = AtomicBool::new(false);
/// Asks the live channel's thread to stop.
static STOP: AtomicBool = AtomicBool::new(false);
/// Reading older than 30 days was allowed at the last read.
static HISTORY: AtomicBool = AtomicBool::new(false);
/// One change at a time from the hooks (the notification's buttons, background sync, a Health Connect read).
static HOOKS: Mutex<()> = Mutex::new(());

/// The client: its details in a store in the app's own folder (`connect`), signing with a Keystore key.
fn client(p: &ShellPhone) -> Option<Arc<Client>> {
    CLIENT
        .get_or_init(|| {
            let files = p.files()?;
            let store = Arc::new(plenty_store::Store::open(&files.join("connect")).ok()?);
            let key = plenty_shell::android::KeystoreKey::for_phone(
                p,
                &plenty_shell::key_alias(health_logic::APP),
            )
            .ok()?;
            let info = AppInfo {
                app: health_logic::APP.into(),
                version: health_logic::VERSION.into(),
                group: plenty_shell::phone::group(p),
                install: plenty_shell::phone::install(p),
            };
            Some(Arc::new(Client::new(
                info,
                Arc::new(plenty_sync::http::UreqHttp::new()),
                Arc::new(key),
                store,
                Arc::new(SystemClock),
            )))
        })
        .clone()
}

/// The widgets' providers (one-line stubs of plenty-shell's `PlentyWidget`).
const TODAY_WIDGET: &str = "org.plentysoftware.health.TodayWidget";
const WATER_WIDGET: &str = "org.plentysoftware.health.WaterWidget";
const STEPS_WIDGET: &str = "org.plentysoftware.health.StepsWidget";

/// Health's channels (handover §8.12), made once each start.
fn channels(p: &ShellPhone) {
    use plenty_shell::notify::{make_channel, Channel, Importance};
    for (id, name) in health_logic::notes::CHANNELS {
        let _ = make_channel(p, &Channel::new(id, &w(name), Importance::Default));
    }
}

/// The shell's phone, as the logic and the screens ask of it.
struct Android<'a>(&'a ShellPhone);

fn random() -> u64 {
    use std::io::Read;
    let mut b = [0u8; 8];
    let ok = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut b))
        .is_ok();
    if ok {
        u64::from_le_bytes(b)
    } else {
        crate::now_ms() as u64
    }
}

fn kind_of(key: &str) -> Option<Kind> {
    Kind::from_key(key)
}

impl Phone for Android<'_> {
    fn now(&self) -> i64 {
        crate::now_ms()
    }
    fn zone(&self) -> String {
        use plenty_sync::calendar_bridge::Zone;
        plenty_shell::zone::PhoneZone::new(self.0).id()
    }
    fn seed(&self) -> u64 {
        random()
    }
    fn data_dir(&self) -> Option<PathBuf> {
        self.0.files().map(|f| f.join("rust"))
    }
    fn show(&self, n: &Notice) {
        let note = plenty_shell::notify::Notice {
            id: n.id,
            channel: n.channel.clone(),
            title: n.title.clone(),
            text: n.text.clone(),
            actions: n.actions.clone(),
            open: n.open.clone(),
            ..plenty_shell::notify::Notice::default()
        };
        let _ = plenty_shell::notify::show_notice(self.0, &note);
    }
    fn hide(&self, id: i32) {
        let _ = plenty_shell::notify::cancel(self.0, id);
    }
    fn plan(&self, reminders: &[Planned]) {
        use plenty_shell::remind::{Button, Reminder};
        let list: Vec<Reminder> = reminders
            .iter()
            .map(|r| {
                let mut x = Reminder::new(&r.id, r.at, r.note);
                x.title = r.title.clone();
                x.text = r.text.clone();
                x.channel = r.channel.clone();
                x.open = r.open.clone();
                x.buttons = r.buttons.iter().map(|(id, l)| Button::new(id, l)).collect();
                x
            })
            .collect();
        let _ = plenty_shell::remind::plan(self.0, &list);
    }
    fn run_job(&self, job: &str, network: bool) {
        // a sync 5 seconds after a change, so a run of taps goes in one
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(5),
            network,
        );
    }
    fn every(&self, job: &str, minutes: i64) {
        let name = format!("{job}_every");
        if minutes > 0 {
            let _ = plenty_shell::background::schedule(
                self.0,
                &name,
                plenty_shell::background::When::Every(minutes.max(15)),
                true,
            );
        } else {
            let _ = plenty_shell::background::cancel(self.0, &name);
        }
    }
    fn widgets_changed(&self) {
        let _ = plenty_shell::widget::refresh_all(self.0);
    }
    fn hc_write(&self, records: &[HcWrite]) {
        if hconnect::status(self.0) != hconnect::Status::Ready {
            return;
        }
        let list: Vec<hconnect::Write> = records
            .iter()
            .map(|r| hconnect::Write {
                kind: r.kind.clone(),
                client: r.client.clone(),
                version: r.version,
                start: r.start,
                end: r.end,
                value: r.value,
                what: hconnect::exercise_code(&r.what),
                title: r.title.clone(),
            })
            .collect();
        let _ = hconnect::write(self.0, &list);
    }
    fn hc_delete(&self, kind: &str, client: &str) {
        if let Some(k) = kind_of(kind) {
            if hconnect::status(self.0) == hconnect::Status::Ready {
                let _ = hconnect::delete(self.0, k, client);
            }
        }
    }
    fn device(&self) -> String {
        client(self.0)
            .and_then(|c| c.device_id())
            .unwrap_or_default()
    }
    fn device_name(&self) -> String {
        plenty_shell::phone::device_name(self.0)
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
}

/// The permissions the screens ask for by a short name.
fn permission(name: &str) -> Option<&'static str> {
    Some(match name {
        "notifications" => plenty_shell::permission::NOTIFICATIONS,
        "camera" => plenty_shell::permission::CAMERA,
        "activity" => "android.permission.ACTIVITY_RECOGNITION",
        _ => return None,
    })
}

/// Waits for Health Connect's answer to a ticket (up to 30 seconds).
fn answer(p: &ShellPhone, ticket: i32) -> Option<hconnect::Answer> {
    for _ in 0..300 {
        if let Some(a) = hconnect::answer(p, ticket) {
            return Some(a);
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    None
}

/// One Health Connect read of every kind turned on, kept as `reading` records. The problem, if every kind failed.
fn hc_round(p: &ShellPhone) -> Option<String> {
    if hconnect::status(p) != hconnect::Status::Ready {
        return None;
    }
    let Ok(_one) = HOOKS.lock() else { return None };
    let mut k = kept(p)?;
    let android = Android(p);
    let (from, to) = health_logic::hc::window(&k, &android);
    let kinds = health_logic::hc::kinds(&k.settings);
    let mut problems = 0;
    let mut last_problem = None;
    for key in &kinds {
        let Some(kind) = kind_of(key) else { continue };
        let mut got: Vec<Got> = Vec::new();
        let mut page: Option<String> = None;
        let mut failed = false;
        loop {
            let Some(t) = hconnect::read(p, kind, from, to, page.as_deref()) else {
                failed = true;
                break;
            };
            let Some(a) = answer(p, t) else {
                failed = true;
                break;
            };
            if let Some(pr) = a.problem {
                p.log(&format!("hc: {key} {pr}"));
                last_problem = Some(pr);
                failed = true;
                break;
            }
            got.extend(a.records.into_iter().map(|r| {
                Got {
                    start: r.start,
                    end: r.end,
                    value: r.value,
                    value2: r.value2,
                    what: match (kind, r.what) {
                        (Kind::Exercise, Some(c)) => hconnect::exercise_kind(c).to_string(),
                        _ => String::new(),
                    },
                    source: r.source,
                    client: r.client,
                    stages: r
                        .stages
                        .into_iter()
                        .filter_map(|(a, b, c)| hconnect::stage(c).map(|s| (a, b, s.to_string())))
                        .collect(),
                }
            }));
            page = a.next;
            if page.is_none() || got.len() > 200_000 {
                break;
            }
        }
        if failed {
            problems += 1;
        } else {
            health_logic::hc::take_in(&mut k, &android, key, &got, from, to);
        }
    }
    if let Some(t) = hconnect::granted(p) {
        if let Some(a) = answer(p, t) {
            HISTORY.store(
                a.granted.iter().any(|g| g == hconnect::HISTORY),
                Ordering::Relaxed,
            );
        }
    }
    let all_failed = !kinds.is_empty() && problems == kinds.len();
    let problem = if all_failed {
        last_problem.or_else(|| Some(w("hl_n_problem")))
    } else {
        None
    };
    health_logic::hc::done(&mut k, &android, problem.as_deref());
    problem
}

impl crate::AppPhone for Android<'static> {
    fn pick_date(&self, at: (i32, u32, u32), then: crate::DateThen) {
        let _ = plenty_shell::pickers::date(self.0, at, then);
    }
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(self.0, url);
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn ask(&self, name: &str) {
        if name == "exact_alarms" {
            let _ = plenty_shell::alarm::open_exact_page(self.0);
            return;
        }
        if name == "notifications" && plenty_shell::notify::allowed(self.0) {
            return;
        }
        // Physical activity is asked for from Android 10; before that the step counter needs nothing
        if name == "activity"
            && !plenty_shell::steps::needs_permission(plenty_shell::phone::sdk(self.0))
        {
            return;
        }
        if let Some(p) = permission(name) {
            if !plenty_shell::permission::has(self.0, p) {
                let _ = plenty_shell::permission::ask(self.0, &[p]);
            }
        }
    }
    fn allowed(&self, name: &str) -> bool {
        match name {
            "exact_alarms" => plenty_shell::remind::exact_allowed(self.0),
            "activity"
                if !plenty_shell::steps::needs_permission(plenty_shell::phone::sdk(self.0)) =>
            {
                true
            }
            "health_connect" => {
                self.0.files().is_some() && hconnect::status(self.0) == hconnect::Status::Ready
            }
            other => permission(other).is_some_and(|p| plenty_shell::permission::has(self.0, p)),
        }
    }
    fn start_live(&self) {
        start_listening(self.0);
    }
    fn backup_to_folder(&self, k: &Kept, tree: &str) -> Result<(), String> {
        backup_to_tree(self.0, k, tree)
    }
    fn notifications_allowed(&self) -> bool {
        plenty_shell::notify::allowed(self.0)
    }
    fn country(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_else(|| "AU".into())
    }
    fn client(&self) -> Option<Arc<Client>> {
        client(self.0)
    }
    fn join_host(
        &self,
        syncs: Vec<String>,
        join: crate::JoinThen,
    ) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        let p: &'static ShellPhone = self.0;
        Some(Rc::new(
            plenty_shell::join::ShellJoin::new(
                p,
                &w("app_name"),
                move || client(p).is_some_and(|c| c.is_joined() && !c.needs_rejoin()),
                join,
            )
            .with_syncs(syncs),
        ))
    }
    fn join_link_opened(&self) -> Option<String> {
        plenty_shell::widget::opened_link(self.0, "plentyconnect")
    }
    fn feedback_details(&self) -> String {
        let a = plenty_shell::crash::about(self.0);
        plenty_ui::feedback::details(
            &a.name,
            Some(&a.version),
            None,
            &a.android,
            a.api,
            &a.maker,
            &a.model,
        )
    }
    fn privacy_apply(&self, shared: &plenty_ui::shared::Shared) -> Option<String> {
        plenty_shell::privacy_round::start(self.0.files(), crate::privacy_pieces());
        plenty_shell::privacy_round::apply(shared)
    }
    fn privacy(&self, now: i64) -> plenty_ui::privacy::Privacy {
        let offset = health_logic::phone::tz(self)
            .to_offset(jiff::Timestamp::now())
            .seconds();
        plenty_shell::privacy_round::privacy(
            crate::privacy_pieces(),
            plenty_shell::privacy_round::genuine(self.0),
            now,
            i64::from(offset) * 1000,
        )
    }
    fn privacy_action(&self, id: &str) -> bool {
        plenty_shell::privacy_round::action(id)
    }
    fn set_lock_screen(&self, id: &str) {
        plenty_shell::lockscreen::set_lock_screen(plenty_shell::lockscreen::from_setting(
            id,
            &w("app_name"),
            &w("hl_n_private"),
        ));
    }
    fn request_tile(&self, then: Box<dyn FnOnce(Option<bool>) + Send>) {
        use plenty_shell::widget::TileAnswer;
        let _ = plenty_shell::widget::request_tile(self.0, "", move |a| {
            then(match a {
                TileAnswer::Added | TileAnswer::AlreadyAdded => Some(true),
                TileAnswer::NotAdded => Some(false),
                TileAnswer::Unsupported | TileAnswer::Failed => None,
            })
        });
    }
    fn phone_dark(&self) -> bool {
        plenty_shell::screen::phone_dark(self.0)
    }
    fn share_files(&self, files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        let mut paths = Vec::new();
        for (name, mime, bytes) in files {
            let path = plenty_shell::files::shared_file(self.0, name)
                .ok_or_else(|| w("plenty_move_failed"))?;
            std::fs::write(&path, bytes).map_err(|_| w("plenty_move_failed"))?;
            paths.push((path, mime.clone()));
        }
        plenty_shell::files::share_files(self.0, &paths, "Plenty Health")
    }
    fn save_file(
        &self,
        name: &str,
        mime: &str,
        bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        let p: &'static ShellPhone = self.0;
        let _ =
            plenty_shell::files::pick(
                p,
                &plenty_shell::files::Pick::Create(mime.into(), name.into()),
                move |got| {
                    then(got.is_some_and(|address| {
                        plenty_shell::files::write(p, &address, &bytes).is_ok()
                    }))
                },
            );
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn pick_file(&self, mime: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        let p: &'static ShellPhone = self.0;
        let _ = plenty_shell::files::pick(
            p,
            &plenty_shell::files::Pick::Open(mime.into()),
            move |got| {
                then(
                    got.and_then(|address| plenty_shell::files::read(p, &address).ok())
                        .filter(|b| b.len() < 512 * 1024 * 1024),
                );
            },
        );
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(bool) + Send>) {
        let title = plenty_ui::words::word("plenty_core_lock_fingerprint").to_string();
        let cancel = plenty_ui::words::word("cancel").to_string();
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(matches!(a, plenty_shell::biometric::Answer::Yes))
        });
    }
    fn add_widget(&self, which: &str) -> bool {
        let class = match which {
            "water" => WATER_WIDGET,
            "steps" => STEPS_WIDGET,
            _ => TODAY_WIDGET,
        };
        plenty_shell::widget::can_pin(self.0) && plenty_shell::widget::request_pin(self.0, class)
    }
    fn opened_at(&self) -> Option<String> {
        static FIRST: AtomicBool = AtomicBool::new(true);
        if !FIRST.swap(false, Ordering::SeqCst) && !plenty_shell::widget::took_new_intent(self.0) {
            return None;
        }
        plenty_shell::widget::opened_at(self.0, &[])
    }
    fn set_shortcuts(&self, fasting: bool) {
        let mut list = vec![
            (
                "add_water",
                w("hl_tile_add_water"),
                "plenty_notification",
                "add_water",
            ),
            (
                "log_food",
                w("hl_sc_log_food"),
                "plenty_notification",
                "log_food",
            ),
            ("scan", w("hl_sc_scan"), "plenty_notification", "scan"),
        ];
        if fasting {
            list.push((
                "start_fast",
                w("hl_start_fast"),
                "plenty_notification",
                "start_fast",
            ));
        }
        let refs: Vec<(&str, &str, &str, &str)> = list
            .iter()
            .map(|(a, b, c, d)| (*a, b.as_str(), *c, *d))
            .collect();
        let _ = plenty_shell::widget::set_shortcuts(self.0, &refs);
    }
    fn pick_photo(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        let p: &'static ShellPhone = self.0;
        let _ = plenty_shell::files::pick(p, &plenty_shell::files::Pick::Image, move |got| {
            then(
                got.and_then(|address| plenty_shell::files::read(p, &address).ok())
                    .filter(|b| b.len() < 64 * 1024 * 1024),
            );
        });
    }
    fn scan_barcode(&self, prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Barcode(prompt.into()),
            move |got| {
                then(plenty_shell::scan::Scanned::from_answer(got.as_deref()).map(|s| s.text));
            },
        );
    }
    fn scan_code(&self, prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn other_sync_status(&self) -> Option<plenty_ui::settings::OtherSync> {
        let keep = sync_keep(self.0)?;
        let now = crate::now_ms();
        let s = keep.status();
        let paired = keep
            .pairs(now)
            .into_iter()
            .map(|p| plenty_ui::settings::Paired {
                last: s.pair_sync.get(&p.id).copied().unwrap_or(0),
                problem: s.pair_problem.get(&p.id).cloned(),
                name: p.name,
            })
            .collect();
        Some(plenty_ui::settings::OtherSync {
            app: w("app_name"),
            phone: true,
            folder: false,
            paired,
            running: plenty_sync::phone::runner::running(&keep),
            folder_name: None,
            lock: keep.lock().name().into(),
            folder_last: 0,
            folder_problem: None,
            every: 60,
            now,
        })
    }
    fn pair(
        &self,
        scanned: Option<String>,
        show: Box<dyn Fn(String) + Send + Sync>,
        check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        stop: Arc<AtomicBool>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        use plenty_sync::phone::runner::{pair_scan, pair_show, PairProblem};
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
                then(Err(w("plenty_sync_no_wifi")));
                return;
            };
            let name = plenty_shell::phone::device_name(p);
            let ask = |n: &str, c: &str| check(n.to_string(), c.to_string());
            let now = crate::now_ms;
            let r = match scanned {
                Some(text) => pair_scan(
                    &keep,
                    health_logic::devices::APP,
                    &name,
                    &wifi,
                    &text,
                    &ask,
                    &now,
                ),
                None => pair_show(
                    &keep,
                    health_logic::devices::APP,
                    &name,
                    &wifi,
                    &|l| show(l.to_string()),
                    &ask,
                    &stop,
                    &now,
                ),
            };
            then(
                r.map(|n| {
                    if n.is_empty() {
                        w("plenty_sync_phone")
                    } else {
                        n
                    }
                })
                .map_err(|e| match e {
                    PairProblem::NoWifi => w("plenty_sync_no_wifi"),
                    PairProblem::NotACode => w("plenty_sync_not_a_code"),
                    PairProblem::OtherApp(a) => health_logic::fill("plenty_sync_other_app", &[&a]),
                    PairProblem::CantConnect => w("plenty_sync_cant_connect"),
                    PairProblem::Itself => w("plenty_sync_itself"),
                    PairProblem::Stopped => String::new(),
                    PairProblem::NotPaired => w("plenty_sync_not_paired"),
                }),
            );
        });
    }
    fn other_sync(&self, manual: bool, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            let ran = other_sync_here(
                p,
                if manual {
                    plenty_sync::phone::runner::NOW_MS
                } else {
                    plenty_sync::phone::runner::BACKGROUND_MS
                },
                manual,
            );
            then(ran.problem);
        });
    }
    fn unpair(&self, row: usize) {
        if let Some(keep) = sync_keep(self.0) {
            if let Some(p) = keep.pairs(crate::now_ms()).into_iter().nth(row) {
                keep.remove_pair(&p.id, true, crate::now_ms());
            }
        }
    }
    fn pick_folder(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Folder, move |got| {
            then(got)
        });
    }
    fn hc_status(&self) -> HcStatus {
        match hconnect::status(self.0) {
            hconnect::Status::Missing => HcStatus::Missing,
            hconnect::Status::NeedsInstall => HcStatus::NeedsInstall,
            hconnect::Status::Ready => HcStatus::Ready,
        }
    }
    fn hc_ask(&self, reads: &[&str], writes: &[&str], background: bool, history: bool) {
        let mut perms: Vec<String> = reads
            .iter()
            .filter_map(|k| kind_of(k))
            .map(|k| k.read())
            .collect();
        perms.extend(writes.iter().filter_map(|k| kind_of(k)).map(|k| k.write()));
        if background {
            perms.push(hconnect::BACKGROUND.into());
        }
        if history {
            perms.push(hconnect::HISTORY.into());
        }
        if !perms.is_empty() {
            let _ = hconnect::ask(self.0, &perms);
        }
    }
    fn hc_history(&self) -> bool {
        HISTORY.load(Ordering::Relaxed)
    }
    fn hc_read(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || then(hc_round(p)));
    }
    fn hc_open(&self) {
        let _ = hconnect::open(self.0);
    }
    fn counts_steps(&self) -> bool {
        (26..34).contains(&plenty_shell::phone::sdk(self.0)) && plenty_shell::steps::has(self.0)
    }
    fn count_steps(&self, then: Box<dyn FnOnce(i64) + Send>) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || then(step_round(p)));
    }
    fn off_product(
        &self,
        barcode: &str,
        then: Box<
            dyn FnOnce(Result<plenty_nutrition::Product, plenty_nutrition::off::Problem>) + Send,
        >,
    ) {
        let p: &'static ShellPhone = self.0;
        let barcode = barcode.to_string();
        std::thread::spawn(move || {
            let agent = plenty_nutrition::off::user_agent("Plenty Health", health_logic::VERSION);
            let http = plenty_sync::http::UreqHttp::new();
            let got = match p.files().and_then(|f| {
                rusqlite::Connection::open(f.join("rust").join("off-cache.sqlite")).ok()
            }) {
                Some(conn) => {
                    let cache = plenty_nutrition::off::Cache::new(&conn);
                    plenty_nutrition::off::look_up(
                        &cache,
                        Some(&http),
                        &barcode,
                        &agent,
                        crate::now_ms(),
                    )
                }
                None => plenty_nutrition::off::fetch_product(&http, &barcode, &agent),
            };
            then(got);
        });
    }
    fn off_search(
        &self,
        words: &str,
        then: Box<dyn FnOnce(Vec<plenty_nutrition::Product>) + Send>,
    ) {
        let words = words.to_string();
        std::thread::spawn(move || {
            let agent = plenty_nutrition::off::user_agent("Plenty Health", health_logic::VERSION);
            let http = plenty_sync::http::UreqHttp::new();
            then(plenty_nutrition::off::search(&http, &words, 1, &agent).unwrap_or_default());
        });
    }
    fn afcd(&self, words: &str) -> Vec<plenty_nutrition::Product> {
        afcd_list(self.0)
            .map(|l| l.search(words, 30))
            .unwrap_or_default()
    }
    fn afcd_get(&self, key: &str) -> Option<plenty_nutrition::Product> {
        afcd_list(self.0)?.get(key.trim_start_matches("afcd:"))
    }
}

/// The Australian food list: the bundled file (`assets/afcd.sqlite`, built in CI from FSANZ's files) copied once into
/// the app's own folder so SQLite can read it. Missing until it's built in: then nothing is found here.
fn afcd_list(p: &ShellPhone) -> Option<plenty_nutrition::afcd::List> {
    let path = p.files()?.join("afcd.sqlite");
    if !path.exists() {
        let bytes = plenty_shell::files::asset(p, "afcd.sqlite", 64 * 1024 * 1024).ok()?;
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, bytes).ok()?;
        std::fs::rename(&tmp, &path).ok()?;
    }
    let list = plenty_nutrition::afcd::List::open(&path);
    (!list.is_empty()).then_some(list)
}

fn kept(p: &ShellPhone) -> Option<Kept> {
    Kept::open(&p.files()?.join("rust")).ok()
}

/// The live channel, on its own thread while the app is open: a change pulls at once. An older server (no `live`)
/// ends it; syncing every 15 minutes carries on.
fn start_listening(p: &ShellPhone) {
    let Some(c) = client(p).filter(|c| c.is_joined()) else {
        return;
    };
    if LISTENING.swap(true, Ordering::SeqCst) {
        return;
    }
    STOP.store(false, Ordering::Relaxed);
    let Ok(phone) = p.without_screen() else {
        LISTENING.store(false, Ordering::SeqCst);
        return;
    };
    std::thread::spawn(move || {
        let _ = plenty_sync::live::listen(
            &c,
            &[health::COLLECTION, health::CYCLE],
            0,
            &STOP,
            |_heard| {
                let Ok(_one) = HOOKS.lock() else { return };
                if let Some(mut k) = kept(&phone) {
                    let _ = sync::round(&c, &mut k, &Android(&phone));
                }
            },
        );
        LISTENING.store(false, Ordering::SeqCst);
    });
}

/// A backup into the folder the person picked (Android's document tree), keeping the newest 7 there.
fn backup_to_tree(p: &ShellPhone, k: &Kept, tree: &str) -> Result<(), String> {
    use plenty_sync::phone::folder::Folder;
    use std::io::Write;
    let android = Android(p);
    let bytes = health_logic::data::backup(k, false)?;
    let folder = plenty_shell::files::TreeFolder::new(p, tree);
    let name = health_logic::data::backup_name(&android);
    let mut out = folder.write(None, &name).map_err(|e| e.to_string())?;
    out.write_all(&bytes).map_err(|e| e.to_string())?;
    drop(out);
    let mut names: Vec<String> = folder
        .list(None)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|l| l.name)
        .filter(|n| n.starts_with("plenty-health-"))
        .collect();
    names.sort();
    while names.len() > 7 {
        let old = names.remove(0);
        let _ = folder.remove(None, &old);
    }
    Ok(())
}

/// Other ways to sync's place (`<no-backup>/plenty_sync`), made once.
fn sync_keep(p: &ShellPhone) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
    static KEEP: OnceLock<Arc<plenty_sync::phone::keep::Keep>> = OnceLock::new();
    if let Some(k) = KEEP.get() {
        return Some(k.clone());
    }
    let dir = p.no_backup()?.join("plenty_sync");
    let sealer = plenty_shell::secret::KeystoreSealer::sync(p).ok()?;
    let keep = plenty_sync::phone::keep::Keep::new(dir, Box::new(sealer));
    Some(KEEP.get_or_init(|| Arc::new(keep)).clone())
}

/// One sync with the paired phones, here and now; then the next one is set.
fn other_sync_here(
    p: &ShellPhone,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    use plenty_sync::phone::runner::{self, App};
    let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
        return runner::Ran::default();
    };
    let Ok(_one) = HOOKS.lock() else {
        return runner::Ran::default();
    };
    let Some(k) = kept(p) else {
        return runner::Ran::default();
    };
    let joined = client(p).is_some_and(|c| c.is_joined());
    let store = health_logic::devices::Phones {
        store: &k.store,
        joined,
        cycle_here: k.settings.bool("cycle.phone_only"),
    };
    let name = plenty_shell::phone::device_name(p);
    let app = App {
        app: health_logic::devices::APP,
        name: &name,
        collections: vec![health::COLLECTION.to_string(), health::CYCLE.to_string()],
        store: &store,
        phone: true,
        folder: false,
        files: false,
    };
    let open = |_: &str| -> Option<Box<dyn plenty_sync::phone::folder::Folder>> { None };
    let ran = runner::run(
        &keep,
        &app,
        &wifi,
        &open,
        &|| None,
        listen_ms,
        manual,
        &crate::now_ms,
    );
    if keep.is_set_up(crate::now_ms()) {
        let _ = plenty_shell::background::schedule(
            p,
            health_logic::devices::JOB,
            plenty_shell::background::When::Once(health_logic::devices::next_in(
                crate::now_ms(),
                60,
            )),
            false,
        );
    }
    ran
}

/// This phone's own steps (Android 8 to 13): one reading of the step counter, kept by the logic. The steps added.
fn step_round(p: &ShellPhone) -> i64 {
    let sdk = plenty_shell::phone::sdk(p);
    if sdk >= 34 {
        return 0;
    }
    if plenty_shell::steps::needs_permission(sdk)
        && !plenty_shell::permission::has(p, plenty_shell::steps::PERMISSION)
    {
        return 0;
    }
    let up = plenty_shell::phone::since_boot_ms(p);
    if up <= 0 {
        return 0;
    }
    let Some(count) = plenty_shell::steps::count(p, 3_000) else {
        return 0;
    };
    let boot = crate::now_ms() - up;
    let Ok(_one) = HOOKS.lock() else { return 0 };
    let Some(mut k) = kept(p) else { return 0 };
    health_logic::counter::take(&mut k, &Android(p), count, boot)
}

/// Background jobs: a sync, a Health Connect read, this phone's steps, Sync with another device, and a backup a day.
fn background_hook(job: &str, p: &ShellPhone) -> bool {
    // the privacy round (offline mode, the proxy, What this app sent) and the lock screen's words, before anything
    // goes online or shows
    if let Some(k) = kept(p) {
        plenty_shell::privacy_round::start(p.files(), crate::privacy_pieces());
        let _ = plenty_shell::privacy_round::apply(&plenty_ui::shared::Shared::from_prefs(
            &k.state.shared,
        ));
        plenty_shell::lockscreen::set_lock_screen(plenty_shell::lockscreen::from_setting(
            &k.settings.text("notify.lock"),
            &w("app_name"),
            &w("hl_n_private"),
        ));
    }
    if job == health_logic::devices::JOB {
        let _ = other_sync_here(p, plenty_sync::phone::runner::BACKGROUND_MS, false);
        return true;
    }
    if job.starts_with(jobs::READ) {
        let _ = hc_round(p);
    }
    if job.starts_with(jobs::STEPS) {
        let _ = step_round(p);
    }
    if job.starts_with(jobs::SYNC) {
        let Ok(_one) = HOOKS.lock() else { return false };
        let Some(c) = client(p).filter(|c| c.is_joined()) else {
            return true;
        };
        if let Some(mut k) = kept(p) {
            let _ = sync::round(&c, &mut k, &Android(p));
        }
    }
    // a backup a day into the app's own backups folder, the newest 7 kept
    if let (Some(k), Some(files)) = (kept(p), p.files()) {
        let dir = files.join("rust").join("backups");
        let last = std::fs::read_dir(&dir)
            .ok()
            .and_then(|d| {
                d.filter_map(|e| e.ok()?.metadata().ok()?.modified().ok())
                    .max()
            })
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        if health_logic::data::backup_due(last, crate::now_ms()) {
            let _ = health_logic::data::daily_backup(&k, &Android(p), &dir);
            if !k.state.backup_tree.is_empty() {
                let _ = backup_to_tree(p, &k, &k.state.backup_tree);
            }
        }
    }
    true
}

/// A reminder's buttons, without opening the app: Add 250 mL, End fast, Taken.
fn notification_hook(action: &str, note: i32, p: &ShellPhone) {
    let Ok(_one) = HOOKS.lock() else { return };
    let Some(mut k) = kept(p) else { return };
    let android = Android(p);
    match action {
        "water:add" => {
            let _ = act::first_drink(&mut k, &android);
        }
        "fast:end" => {
            let _ = act::end_fast(&mut k, &android);
        }
        "pill:taken" => {
            let zone = health_logic::phone::tz(&android);
            let date = health::day::key(health::day::day_of(
                android.now(),
                &zone,
                k.settings.day_start(),
            ));
            let me = k.me();
            let mut day = match k.record(&health::model::ids::cycle_day(&me, &date)) {
                Some(health::model::Record::CycleDay(c)) => c,
                _ => health::model::CycleDay {
                    date,
                    ..health::model::CycleDay::default()
                },
            };
            day.pill_taken = Some(true);
            let _ = act::cycle_day(&mut k, &android, day);
        }
        _ => return,
    }
    android.hide(note);
}

/// A reminder came due (or the phone restarted): plan the next ones.
fn reminder_hook(_event: &plenty_shell::remind::Event, p: &ShellPhone) {
    let Ok(_one) = HOOKS.lock() else { return };
    if let Some(k) = kept(p) {
        health_logic::notes::replan(&k, &Android(p));
    }
}

/// The widgets (Today, Water, Steps) and the Add water tile.
fn widget_hook(
    widget: i32,
    tap: Option<&str>,
    p: &ShellPhone,
) -> Option<plenty_shell::widget::WidgetView> {
    use plenty_shell::widget::{WidgetView, TILE};
    let mut k = kept(p)?;
    let android = Android(p);
    if widget == TILE || tap == Some("water:add") {
        let _one = HOOKS.lock();
        if let Ok((_, ml)) = act::first_drink(&mut k, &android) {
            let _ = plenty_shell::widget::set_tile(
                p,
                &health_logic::fill("hl_added_ml", &[&ml.to_string()]),
            );
        }
        if widget == TILE {
            return None;
        }
    }
    let provider = plenty_shell::widget::provider_of(p, widget).unwrap_or_default();
    let (layout, which) = if provider == WATER_WIDGET {
        ("hl_widget_water", "water")
    } else if provider == STEPS_WIDGET {
        ("hl_widget_steps", "steps")
    } else {
        ("hl_widget_today", "today")
    };
    let said = health_logic::widgets::said(&k, &android, which);
    let mut v = WidgetView::new(layout)
        .text("hl_w_title", &said.title)
        .open("hl_w_title", if which == "steps" { "move" } else { which });
    for (i, view) in ["hl_w_line1", "hl_w_line2", "hl_w_line3"]
        .iter()
        .enumerate()
    {
        let line = said.lines.get(i).cloned().unwrap_or_default();
        v = v.shown(view, !line.is_empty()).text(view, &line);
    }
    for (i, view) in ["hl_w_bar1", "hl_w_bar2", "hl_w_bar3"].iter().enumerate() {
        match said.bars.get(i) {
            Some(b) => v = v.shown(view, true).progress(view, *b),
            None => v = v.shown(view, false),
        }
    }
    if !said.button.is_empty() {
        v = v
            .text("hl_w_add", &said.button)
            .tap("hl_w_add", "water:add");
    }
    Some(v)
}

fn door_hook(_p: &ShellPhone) -> Option<Box<dyn plenty_sync::family::Door + '_>> {
    None
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    if slint::android::init(app).is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    channels(phone);
    if let Ok(win) = HealthWindow::new() {
        crate::run(&win, Rc::new(Android(phone)));
        start_listening(phone);
        let _ = slint::ComponentHandle::run(&win);
    }
}

plenty_shell::app_hooks! {
    background: background_hook,
    door: door_hook,
    notification: notification_hook,
    widget: widget_hook,
    reminder: reminder_hook,
}
