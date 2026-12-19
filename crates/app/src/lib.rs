//! Plenty Health in Rust (design handover 1.0.0): the screens wired to the app logic (`health-logic`), the engine
//! (`health`) and Plenty Core's pieces. The phone is reached only through [`AppPhone`] (the shell on Android).
//! Every screen is a list of items from `health_logic::view`, drawn by one Slint piece, so this file only turns
//! taps into changes and changes into screens.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use health::model::{Food, Record};
use health::units::Energy;
use health_logic::forms::{self, Answers, FieldKind};
use health_logic::keep::Kept;
use health_logic::phone::{jobs, tz, Phone};
use health_logic::snap::Snap;
use health_logic::view::{self, Ctx, Screen};
use health_logic::{act, fill, pages, w, ACCENT, BAR};
use plenty_ui::settings::{ids, Page, Value};
use plenty_ui::shared::{Nav, Shared, Tapped};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

// Slint's generated code isn't held to the app's lints
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
}
pub use ui::*;

plenty_ui::slint_glue!(HealthWindow, app_icon);
plenty_ui::colour_glue!(HealthWindow, 11);
plenty_ui::lock_glue!(HealthWindow);
plenty_ui::join_glue!(HealthWindow);

#[cfg(target_os = "android")]
mod android;
mod more;

/// Health's own icons (`ui/icons`, from the design's Icons).
fn app_icon(name: &str) -> Option<&'static [u8]> {
    match name {
        "you" => Some(include_bytes!("../ui/icons/you.svg")),
        "goals" => Some(include_bytes!("../ui/icons/goals.svg")),
        "edit-today" => Some(include_bytes!("../ui/icons/edit-today.svg")),
        "food" => Some(include_bytes!("../ui/icons/food.svg")),
        "water" => Some(include_bytes!("../ui/icons/water.svg")),
        "move" => Some(include_bytes!("../ui/icons/move.svg")),
        "sleep" => Some(include_bytes!("../ui/icons/sleep.svg")),
        "cycle" => Some(include_bytes!("../ui/icons/cycle.svg")),
        "watch" => Some(include_bytes!("../ui/icons/watch.svg")),
        "today" => Some(include_bytes!("../ui/icons/today.svg")),
        "trends" => Some(include_bytes!("../ui/icons/trends.svg")),
        "barcode" => Some(include_bytes!("../ui/icons/barcode.svg")),
        "weight" => Some(include_bytes!("../ui/icons/weight.svg")),
        _ => None,
    }
}

/// The app's own icon, for the Settings header card.
const APP_ICON: &[u8] = include_bytes!("../ui/logo.svg");

/// Health Connect as the phone has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HcStatus {
    /// Android 8.
    Missing,
    /// Android 9 to 13 without it.
    NeedsInstall,
    /// Ready.
    Ready,
}

/// What a date picker hands back: (year, month, day), or nothing.
pub type DateThen = Box<dyn FnOnce(Option<(i32, u32, u32)>) + Send>;

/// What the screens need from the phone besides what the logic needs (the shell on Android).
pub trait AppPhone: Phone {
    /// Opens a link.
    fn open_link(&self, _url: &str) {}
    /// A file to make where the person chooses (Transfer between devices' Save to a folder); `then` hears
    /// whether it was written.
    fn save_file(
        &self,
        _name: &str,
        _mime: &str,
        _bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        then(false);
    }
    /// This phone's address on the Wi-Fi and the app's package (Send to a device nearby); None off the Wi-Fi.
    fn nearby(&self) -> Option<(String, String)> {
        None
    }
    /// Android's date picker (Plenty Core's `pickers::date`), starting at (year, month, day); `then` gets the day
    /// picked, or nothing.
    fn pick_date(&self, _at: (i32, u32, u32), then: crate::DateThen) {
        then(None);
    }
    /// One of Android's own settings pages (`notifications`, `app`).
    fn open_system(&self, _page: &str) {}
    /// Hide from screenshots.
    fn secure_screen(&self, _on: bool) {}
    /// Asks for a permission (`notifications`, `camera`, `activity`, `exact_alarms`).
    fn ask(&self, _permission: &str) {}
    /// Whether a permission is allowed.
    fn allowed(&self, _permission: &str) -> bool {
        false
    }
    /// Starts the live channel now that this phone has joined.
    fn start_live(&self) {}
    /// Writes a backup into the folder the person picked (its address).
    fn backup_to_folder(&self, _k: &Kept, _tree: &str) -> Result<(), String> {
        Ok(())
    }
    /// Notifications are allowed.
    fn notifications_allowed(&self) -> bool {
        true
    }
    /// The phone's own dark mode is on.
    fn phone_dark(&self) -> bool {
        true
    }
    /// The phone's region.
    fn country(&self) -> String {
        "AU".into()
    }
    /// Plenty Connect's client, when the shell has one.
    fn client(&self) -> Option<Arc<plenty_sync::Client>> {
        None
    }
    /// Android's share sheet with files: (name, type, bytes) each.
    fn share_files(&self, _files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// Opens one file the person picks: its bytes.
    fn pick_file(&self, _mime: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    /// Android's fingerprint prompt (App lock, the Cycle lock).
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(bool) + Send>) {
        then(false);
    }
    /// Asks the home screen to place a widget (`today`, `water`, `steps`).
    fn add_widget(&self, _which: &str) -> bool {
        false
    }
    /// Where the app was opened (a tile, a shortcut, a widget, a notification), once.
    fn opened_at(&self) -> Option<String> {
        None
    }
    /// Sets the icon's shortcuts (Start a fast only while Fasting is on).
    fn set_shortcuts(&self, _fasting: bool) {}
    /// One photo through Android's photo picker (never the file picker): its bytes.
    fn pick_photo(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    /// Scans a barcode with the camera: its number.
    fn scan_barcode(&self, _prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Scans a QR code with the camera: its text.
    fn scan_code(&self, _prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Other ways to sync's state, for its pages.
    fn other_sync_status(&self) -> Option<plenty_ui::settings::OtherSync> {
        None
    }
    /// Pairs with another phone (see Plenty Core's runner).
    fn pair(
        &self,
        _scanned: Option<String>,
        _show: Box<dyn Fn(String) + Send + Sync>,
        _check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        _stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        then(Err(w("plenty_sync_no_wifi")));
    }
    /// A sync with the paired phones now; `then` hears the problem in words, if any.
    fn other_sync(&self, _manual: bool, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Unpairs the paired phone at `row`.
    fn unpair(&self, _row: usize) {}
    /// Picks a folder (kept across restarts): its address.
    fn pick_folder(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Health Connect on this phone.
    fn hc_status(&self) -> HcStatus {
        HcStatus::Missing
    }
    /// Asks Health Connect's own permissions for what's turned on.
    fn hc_ask(&self, _reads: &[&str], _writes: &[&str], _background: bool, _history: bool) {}
    /// Reading older than 30 days is allowed.
    fn hc_history(&self) -> bool {
        false
    }
    /// Reads Health Connect now (away from the screen); `then` hears the problem, if any.
    fn hc_read(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Opens Health Connect (or its store page).
    fn hc_open(&self) {}
    /// Whether this phone counts its own steps here (Android 8 to 13 with a step counter; Health Connect counts them
    /// on 14 and newer).
    fn counts_steps(&self) -> bool {
        false
    }
    /// Reads this phone's step counter and keeps the steps since the last reading, off the screen's thread; `then`
    /// gets the steps added.
    fn count_steps(&self, then: Box<dyn FnOnce(i64) + Send>) {
        then(0);
    }
    /// Looks up a barcode on Open Food Facts (and its cache); `then` hears the product or the problem.
    fn off_product(
        &self,
        _barcode: &str,
        then: Box<
            dyn FnOnce(Result<plenty_nutrition::Product, plenty_nutrition::off::Problem>) + Send,
        >,
    ) {
        then(Err(plenty_nutrition::off::Problem::Offline));
    }
    /// Searches Open Food Facts.
    fn off_search(
        &self,
        _words: &str,
        then: Box<dyn FnOnce(Vec<plenty_nutrition::Product>) + Send>,
    ) {
        then(Vec::new());
    }
    /// The Australian food list (bundled; empty until it's built in).
    fn afcd(&self, _words: &str) -> Vec<plenty_nutrition::Product> {
        Vec::new()
    }
    /// One food from the Australian food list by its key.
    fn afcd_get(&self, _key: &str) -> Option<plenty_nutrition::Product> {
        None
    }
    /// Plenty Core 0.33.0's one Join Plenty Connect flow on this phone (Use Plenty Connect, or scan or paste), with
    /// what Health syncs; `join` joins with a link (straight away when it's true). None on a computer.
    fn join_host(
        &self,
        _syncs: Vec<String>,
        _join: JoinThen,
    ) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        None
    }
    /// The plentyconnect://join link the app was opened with (the server's QR code, opened by the camera).
    fn join_link_opened(&self) -> Option<String> {
        None
    }
    /// Send feedback's details: the app's version, Android's and the phone's model.
    fn feedback_details(&self) -> String {
        String::new()
    }
    /// The privacy round (Plenty Core 0.33.0): offline mode, the proxy, What this app sent's list and the sharing
    /// switches, from the settings. A proxy that can't be used: its problem, in plain words.
    fn privacy_apply(&self, _shared: &Shared) -> Option<String> {
        None
    }
    /// What Settings › Privacy and security shows of the privacy round.
    fn privacy(&self, now: i64) -> plenty_ui::privacy::Privacy {
        plenty_ui::privacy::Privacy {
            pieces: privacy_pieces(),
            genuine: None,
            sent: Vec::new(),
            now: (now, 0),
        }
    }
    /// The privacy round's own Settings actions (Clear this list): true when it was one.
    fn privacy_action(&self, _id: &str) -> bool {
        false
    }
    /// What Health's notifications show on the lock screen (`everything`, `words` or `nothing`).
    fn set_lock_screen(&self, _id: &str) {}
    /// Asks Android to add the Water tile: Some(true) added, Some(false) not, None when it can't ask (Android 12 and
    /// older: added by editing Quick Settings).
    fn request_tile(&self, then: Box<dyn FnOnce(Option<bool>) + Send>) {
        then(None);
    }
}

/// Joins with a join link (true: straight away, "Yes, use Plenty Connect").
pub type JoinThen = Box<dyn Fn(plenty_sync::link::JoinLink, bool) -> Result<(), String>>;

/// The privacy round's pieces Health turns on: offline mode, a proxy or Tor, What this app sent, and Share privately
/// and plain file names for what it shares (exports, the cycle report).
pub(crate) fn privacy_pieces() -> plenty_ui::privacy::Pieces {
    plenty_ui::privacy::Pieces {
        offline: true,
        proxy: true,
        sent: true,
        share_privately: true,
        plain_names: true,
        ..plenty_ui::privacy::Pieces::default()
    }
}

thread_local! {
    /// The window, for answers that come back later on the screen's thread.
    static WINDOW: RefCell<Option<slint::Weak<HealthWindow>>> = const { RefCell::new(None) };
    /// The state and the phone, for answers that come back later on the screen's thread.
    static STATE: RefCell<Option<(St, Rc<dyn AppPhone>)>> = const { RefCell::new(None) };
}

/// The window, while the app is open.
pub(crate) fn window() -> Option<HealthWindow> {
    WINDOW.with(|w| w.borrow().as_ref().and_then(|w| w.upgrade()))
}

/// Runs `f` with the state and the phone (on the screen's thread), unless something else has the state.
pub(crate) fn with_state(f: impl FnOnce(&mut Ui, &dyn AppPhone)) {
    let got = STATE.with(|s| s.borrow().as_ref().map(|(st, p)| (st.clone(), p.clone())));
    if let Some((st, phone)) = got {
        if let Ok(mut s) = st.try_borrow_mut() {
            f(&mut s, phone.as_ref());
        }
    }
}

/// Later on the screen's thread, with the window and the state.
pub(crate) fn later(f: impl FnOnce(&HealthWindow, &mut Ui, &dyn AppPhone) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        let Some(win) = window() else { return };
        with_state(|st, phone| f(&win, st, phone));
    });
}

/// The person on this phone as Plenty Connect knows them: (person id, name).
pub(crate) fn joined(phone: &dyn AppPhone) -> Option<(String, String)> {
    let c = phone.client().filter(|c| c.is_joined())?;
    Some((c.person_id()?, c.person_name().unwrap_or_default()))
}

/// What Undo does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Undo {
    /// Take a new record away.
    Forget(String),
    /// Bring a deleted one back.
    PutBack(String),
}

/// Add food's state.
#[derive(Debug, Clone, Default)]
pub struct AddFood {
    /// The meal it adds to.
    pub meal: usize,
    /// What's typed.
    pub typed: String,
    /// Recent · Favourites · My foods · Meals.
    pub chip: usize,
    /// Open Food Facts' and the Australian food list's results for `typed`.
    pub found: Vec<health::food::Found>,
}

/// Food detail's state.
#[derive(Debug, Clone, Default)]
pub struct Detail {
    /// The food's key.
    pub key: String,
    /// The food.
    pub food: Food,
    /// The unit (a serving, or grams after the last).
    pub unit: usize,
    /// Thousandths of a serving, or grams.
    pub amount: i64,
    /// The meal.
    pub meal: usize,
}

/// Edit Today's draft: the rings, and the cards as (card, large, on).
type Draft = (Vec<String>, Vec<(String, bool, bool)>);

/// Everything the screens keep while the app is open.
pub struct Ui {
    k: Kept,
    nav: Nav,
    shared: Shared,
    undo: Option<Undo>,
    /// The pages open over the tabs, newest last.
    pages: Vec<String>,
    /// The form open: its id, answers, whether anything changed, and where Back goes (`settings` or "").
    form: Option<(String, Answers, bool, String)>,
    /// Food's day (days back from today), Trends' range, goal and month, Cycle's month (months from now).
    food_back: i64,
    range: usize,
    pick: usize,
    trends_month: i64,
    cycle_month: i64,
    add: AddFood,
    detail: Detail,
    /// Edit Today's draft: rings and cards.
    draft: Option<Draft>,
    /// The menu showing: (id, words).
    menu: Vec<(String, String)>,
    /// What the question is for.
    asking: String,
    /// A join link the app was opened with, while Join is asked.
    join_link: Option<plenty_sync::link::JoinLink>,
    /// The phone's region (Format's choices start from it).
    country: String,
    /// Choose what to export's ticks: your records, cycle data, your settings.
    export: [bool; 3],
}

type St = Rc<RefCell<Ui>>;

pub(crate) fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

pub(crate) fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    model(v.into_iter().map(SharedString::from).collect())
}

fn rgb(c: u32) -> slint::Color {
    slint::Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

impl Ui {
    fn ctx(&self, phone: &dyn AppPhone) -> plenty_ui::shared::Ctx {
        plenty_ui::shared::Ctx {
            app: pages::app(),
            bar: BAR,
            accent: ACCENT,
            phone_country: phone.country(),
            phone_first_day: None,
            today: {
                let d = health::day::day_of(phone.now(), &tz(phone), 0);
                (i32::from(d.year()), d.month() as u32, d.day() as u32)
            },
            licence: "GPL-3.0".into(),
            credits: pages::credits(),
            internet: true,
            your_data: more::your_data(),
            lock: {
                let l = self.lock();
                (l.on, l.after_ms)
            },
            online: vec![plenty_ui::settings::make::toggle(
                &w("hl_going_online_off"),
                Some(&w("hl_going_online_off_line")),
                "online.off",
                self.k.settings.bool("online.off"),
                None,
            )],
            privacy: phone.privacy(phone.now()),
        }
    }

    /// kJ or Cal: Format's Energy row, else the region's (kJ in Australia and New Zealand).
    fn energy(&self) -> Energy {
        let r =
            plenty_ui::region::Region::new(self.shared.region.clone(), &self.country, None, None);
        if r.kilojoules() {
            Energy::Kj
        } else {
            Energy::Cal
        }
    }

    fn extra(&self, phone: &dyn AppPhone) -> pages::Extra {
        let me = self.k.me();
        let snap = Snap::read(&self.k, &me);
        let y = &snap.you;
        let step = health::steps::step_length_mm(y.height_mm, y.step_length_mm.filter(|v| *v > 0));
        pages::Extra {
            you: [
                y.name.clone(),
                y.birthday.clone().unwrap_or_default(),
                y.sex
                    .clone()
                    .map(|s| view::words_of(&s))
                    .unwrap_or_default(),
                y.gender
                    .clone()
                    .map(|s| view::words_of(&s))
                    .unwrap_or_default(),
                y.height_mm
                    .map(|h| format!("{} cm", (h + 5) / 10))
                    .unwrap_or_default(),
                step.map(|s| format!("{} cm", (s + 5) / 10))
                    .unwrap_or_default(),
            ],
            hc: pages::HcState {
                status: match phone.hc_status() {
                    HcStatus::Missing => 0,
                    HcStatus::NeedsInstall => 1,
                    HcStatus::Ready => 2,
                },
                sources: self.k.state.sources.clone(),
                last: self.k.state.hc_last,
                now: phone.now(),
                problem: self.k.state.hc_problem.clone(),
                history: phone.hc_history(),
            },
            energy: match self.energy() {
                Energy::Kj => "kJ".into(),
                Energy::Cal => "Cal".into(),
            },
        }
    }

    fn page(&self, phone: &dyn AppPhone) -> Page {
        let s = &self.k.settings;
        let x = self.extra(phone);
        let mine = more::make_it_yours(self);
        self.nav.page(&self.shared, &self.ctx(phone), &|id| {
            match id {
                ids::MAKE_IT_YOURS => return Some(mine.clone()),
                ids::CONNECT => return Some(more::connect_page(phone)),
                ids::BACKUPS => return Some(more::backups_page(self, phone)),
                ids::PERMISSIONS => return Some(more::permissions_page(phone)),
                _ => {}
            }
            if let Some(p) = more::other_sync_page(phone, id) {
                return Some(p);
            }
            if id == more::EXPORT {
                return Some(more::export_page(self.export));
            }
            pages::own_page(id, s, &x)
        })
    }

    /// App lock, kept beside the shared settings.
    fn lock(&self) -> plenty_ui::lock::Lock {
        plenty_ui::lock::Lock::from_prefs(&self.k.state.shared)
    }

    /// Keeps the shared settings and App lock.
    fn keep_prefs(&mut self, lock: Option<&plenty_ui::lock::Lock>) {
        let l = lock.cloned().unwrap_or_else(|| self.lock());
        let mut m = self.shared.to_prefs();
        m.extend(l.to_prefs());
        self.k.state.shared = m;
        let _ = self.k.save();
    }
}

fn tabs() -> ModelRc<Tab> {
    let icon = |n: &str| {
        app_icon(n)
            .or_else(|| plenty_ui::icons::svg(n))
            .and_then(|b| slint::Image::load_from_svg_data(b).ok())
            .unwrap_or_default()
    };
    model(
        [
            ("hl_today", "today"),
            ("hl_food", "food"),
            ("hl_move", "move"),
            ("hl_sleep", "sleep"),
            ("hl_trends", "trends"),
        ]
        .iter()
        .map(|(word, i)| Tab {
            label: w(word).into(),
            icon: icon(i),
            action: false,
        })
        .collect(),
    )
}

/// The chart palette's colour number `i`, for this look.
fn colour(phone: &dyn AppPhone, i: i32) -> slint::Color {
    rgb(plenty_ui::chart::colour(
        phone.phone_dark(),
        i.max(0) as usize,
    ))
}

/// A screen's items as the Slint piece takes them.
fn items(phone: &dyn AppPhone, list: Vec<view::Item>) -> ModelRc<ItemData> {
    model(
        list.into_iter()
            .map(|i| {
                let rows = i.cells.len().div_ceil(7).max(1) as i32;
                ItemData {
                    kind: i.kind.code(),
                    id: i.id.into(),
                    title: i.title.into(),
                    line: i.line.into(),
                    value: i.value.into(),
                    fraction: i.fraction,
                    colour: colour(phone, i.colour),
                    labels: strings(i.labels),
                    ids: strings(i.ids),
                    heights: model(i.heights),
                    rows,
                    cells: model(
                        i.cells
                            .iter()
                            .enumerate()
                            .filter(|(_, c)| !c.text.is_empty())
                            .map(|(n, c)| CellData {
                                text: c.text.clone().into(),
                                level: c.level,
                                today: c.today,
                                spoken: c.spoken.clone().into(),
                                id: c.id.clone().into(),
                                col: (n % 7) as i32,
                                row: (n / 7) as i32,
                            })
                            .collect(),
                    ),
                    paths: model(
                        i.paths
                            .into_iter()
                            .map(|(path, c, track)| PathData {
                                path: path.into(),
                                colour: colour(phone, c),
                                track,
                            })
                            .collect(),
                    ),
                    chosen: i.chosen,
                    ticked: i.ticked,
                    ticks: model(i.ticks),
                }
            })
            .collect(),
    )
}

/// The look: the person's theme.
fn apply_look(win: &HealthWindow, st: &Ui, phone: &dyn AppPhone) {
    apply_theme(win, &st.shared.choices, phone.phone_dark(), BAR, ACCENT);
}

/// Works out a screen with the records read once.
fn with_ctx<R>(st: &Ui, phone: &dyn AppPhone, f: impl FnOnce(&Ctx<'_>) -> R) -> R {
    let me = st.k.me();
    let snap = Snap::read(&st.k, &me);
    let zone = tz(phone);
    let device = act_device(st, phone);
    let cx = Ctx {
        snap: &snap,
        s: &st.k.settings,
        now: phone.now(),
        tz: &zone,
        energy: st.energy(),
        device: &device,
        marks: st.shared.region.thousands != "off",
    };
    f(&cx)
}

fn act_device(st: &Ui, phone: &dyn AppPhone) -> String {
    let d = phone.device();
    if d.is_empty() {
        st.k.state.device.clone()
    } else {
        d
    }
}

fn month_from(today: jiff::civil::Date, months: i64) -> jiff::civil::Date {
    today
        .first_of_month()
        .checked_add(jiff::Span::new().months(months))
        .unwrap_or(today)
}

/// The tab showing.
fn tab_screen(st: &Ui, phone: &dyn AppPhone, tab: i32) -> Screen {
    with_ctx(st, phone, |cx| {
        let today = cx.today();
        match tab {
            1 => view::food(cx, health::day::add_days(today, -st.food_back)),
            2 => view::move_screen(cx, today),
            3 => view::sleep_screen(cx),
            4 => view::trends(cx, st.range, st.pick, month_from(today, st.trends_month)),
            _ => view::today(cx),
        }
    })
}

/// A page's screen.
fn page_screen(st: &Ui, phone: &dyn AppPhone, id: &str) -> Screen {
    let joined_name = joined(phone).map(|(_, n)| n);
    with_ctx(st, phone, |cx| {
        let today = cx.today();
        match id {
            "water" => view::water_screen(cx),
            "you" => view::you(cx, joined_name.as_deref()),
            "weight" => view::weights(cx),
            "cycle" => view::cycle(cx, month_from(today, st.cycle_month)),
            "fasting" => view::fasting(cx),
            "drinks" => view::drinks(cx),
            "workouts" | "sleeps" | "my_foods" => view::history(cx, id),
            "edit_today" => {
                let (r, c) = st.draft.clone().unwrap_or_else(|| {
                    (
                        st.k.settings.list("today.rings"),
                        view::today_cards(&st.k.settings),
                    )
                });
                view::edit_today(cx, &r, &c)
            }
            "add_food" => {
                let mut found = view::found_here(cx, &st.add.typed, st.add.chip);
                if st.add.chip == 0 && !st.add.typed.trim().is_empty() {
                    found.extend(st.add.found.iter().cloned());
                }
                let found = health::food::merge(found);
                view::add_food(
                    cx,
                    st.add.meal,
                    &st.add.typed,
                    st.add.chip,
                    &found,
                    st.k.settings.bool("online.off"),
                )
            }
            d if d.starts_with("food:") => view::food_detail(
                cx,
                &st.detail.food,
                &st.detail.key,
                st.detail.unit,
                st.detail.amount,
                st.detail.meal,
                false,
            ),
            r if r.starts_with("item:") => {
                let rid = r.trim_start_matches("item:");
                match st.k.record(rid) {
                    Some(rec) => view::record(cx, rid, &rec),
                    None => Screen::default(),
                }
            }
            _ => Screen::default(),
        }
    })
}

/// Everything on the tab showing, again.
pub(crate) fn refresh(win: &HealthWindow, st: &Ui, phone: &dyn AppPhone) {
    apply_look(win, st, phone);
    if win.get_screen() == 3 {
        show_page(win, st, phone);
        return;
    }
    let s = tab_screen(st, phone, win.get_tab());
    win.set_tab_title(s.title.into());
    win.set_tab_line(s.line.into());
    win.set_tab_add(!s.add.is_empty());
    win.set_tab_menu(!s.menu.is_empty() && s.add != "menu");
    win.set_tab_items(items(phone, s.items));
}

/// The page on top, drawn again (or the tabs, when none).
pub(crate) fn show_page(win: &HealthWindow, st: &Ui, phone: &dyn AppPhone) {
    let Some(id) = st.pages.last().cloned() else {
        win.set_screen(0);
        refresh(win, st, phone);
        return;
    };
    let s = page_screen(st, phone, &id);
    win.set_pg_title(s.title.into());
    win.set_pg_line(s.line.into());
    win.set_pg_add(!s.add.is_empty());
    win.set_pg_menu(!s.menu.is_empty());
    win.set_pg_pinned(s.pinned.map(|(l, _)| l).unwrap_or_default().into());
    // the page shown last, so a page drawn again over itself is filled in place (a new page starts at its top)
    thread_local! {
        static SHOWN: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    }
    let same = win.get_screen() == 3 && SHOWN.with(|x| *x.borrow() == id);
    SHOWN.with(|x| *x.borrow_mut() = id.clone());
    let new = items(phone, s.items);
    // the same page again (a letter typed in Search foods): its rows filled in place, so the search box isn't made
    // again and keeps the keyboard (it lost it after every letter)
    if !(same && refill(&win.get_pg_items(), &new)) {
        win.set_pg_items(new);
    }
    win.set_screen(3);
}

/// Puts `new`'s rows into the list on screen, keeping the rows' pieces; false when the list isn't one to fill.
fn refill(cur: &ModelRc<ItemData>, new: &ModelRc<ItemData>) -> bool {
    let Some(v) = cur.as_any().downcast_ref::<VecModel<ItemData>>() else {
        return false;
    };
    let n = new.row_count();
    for i in 0..n {
        let Some(row) = new.row_data(i) else {
            continue;
        };
        if i < v.row_count() {
            v.set_row_data(i, row);
        } else {
            v.push(row);
        }
    }
    while v.row_count() > n {
        v.remove(v.row_count() - 1);
    }
    true
}

fn open_page(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if id == "edit_today" {
        st.draft = Some((
            st.k.settings.list("today.rings"),
            view::today_cards(&st.k.settings),
        ));
    }
    st.pages.push(id.to_string());
    show_page(win, st, phone);
}

fn page_back(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.pages.last().map(String::as_str) == Some("edit_today") {
        let now = (
            st.k.settings.list("today.rings"),
            view::today_cards(&st.k.settings),
        );
        if st.draft.as_ref().is_some_and(|d| *d != now) {
            ask(
                win,
                st,
                "edit_today",
                &w("hl_save_changes"),
                "",
                &w("save"),
                false,
            );
            win.set_ask_other(w("hl_dont_save").into());
            return;
        }
    }
    st.pages.pop();
    // opened from Settings (Settings › Today › Edit Today): Back goes back there, not to the tabs
    if st.pages.is_empty() && st.nav.depth() > 0 {
        win.set_screen(1);
        show_settings(win, st, phone);
        return;
    }
    show_page(win, st, phone);
}

pub(crate) fn show_settings(win: &HealthWindow, st: &Ui, phone: &dyn AppPhone) {
    let p = st.page(phone);
    let main = st.nav.depth() == 0;
    win.set_settings_title(p.title.clone().into());
    win.set_settings_header(if main {
        w("app_home_name").into()
    } else {
        p.title.clone().into()
    });
    win.set_settings_line(p.description.clone().into());
    let s = &st.k.settings;
    let x = st.extra(phone);
    let icon = st
        .nav
        .header_icon(&st.shared, &st.ctx(phone), &|id| pages::own_page(id, s, &x));
    let (img, has, is_app) = settings_header_icon(&icon, APP_ICON);
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&p));
}

fn open_settings_at(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone, page: &str) {
    st.nav = Nav::default();
    if !page.is_empty() {
        st.nav.open(page);
    }
    win.set_screen(1);
    show_settings(win, st, phone);
}

pub(crate) fn say(win: &HealthWindow, text: &str, undo: bool) {
    win.set_message_undo(undo);
    win.set_message(text.into());
}

pub(crate) fn ask(
    win: &HealthWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    text: &str,
    yes: &str,
    danger: bool,
) {
    st.asking = what.to_string();
    win.set_ask_title(title.into());
    win.set_ask_text(text.into());
    win.set_ask_link(SharedString::new());
    win.set_ask_yes(yes.into());
    win.set_ask_no(w("cancel").into());
    win.set_ask_other(SharedString::new());
    win.set_ask_danger(danger);
    win.set_dialog(9);
}

/// Something new was kept: the words with Undo.
fn saved(win: &HealthWindow, st: &mut Ui, id: String, words: &str) {
    st.undo = Some(Undo::Forget(id));
    say(win, words, true);
}

// ---------------------------------------------------------------- forms

fn ask_of<'a>(st: &'a Ui, phone: &dyn AppPhone) -> forms::Ask<'a> {
    forms::Ask {
        k: &st.k,
        energy: st.energy(),
        joined_name: joined(phone).map(|(_, n)| n),
    }
}

pub(crate) fn open_form(
    win: &HealthWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
    back: &str,
) {
    let (fid, mut a) = if let Some(rid) = id.strip_prefix("edit:") {
        match forms::start_edit(rid, &st.k, phone, st.energy()) {
            Some(x) => x,
            None => return,
        }
    } else {
        (id.to_string(), forms::start(id, &st.k, phone, st.energy()))
    };
    if (fid == "about" || fid == "you") && a.get("name").is_none_or(|n| n.is_empty()) {
        if let Some((_, name)) = joined(phone) {
            a.insert("name".into(), name);
        }
    }
    st.form = Some((fid, a, false, back.to_string()));
    win.set_fm_problem(SharedString::new());
    show_form(win, st, phone);
    win.set_screen(4);
}

fn show_form(win: &HealthWindow, st: &Ui, phone: &dyn AppPhone) {
    let Some((id, a, _, _)) = &st.form else {
        return;
    };
    let f = forms::form(id, a, &ask_of(st, phone));
    win.set_fm_title(f.title.into());
    win.set_fm_save(f.save.into());
    win.set_fm_skip(f.skip.into());
    win.set_fm_fields(model(
        f.fields
            .iter()
            .map(|x| {
                let value = a.get(&x.key).cloned().unwrap_or_default();
                let m: i32 = value.parse().unwrap_or(12 * 60);
                let picked: Vec<&str> = value.split(',').collect();
                FormField {
                    kind: x.kind.code(),
                    key: x.key.clone().into(),
                    label: x.label.clone().into(),
                    hint: x.hint.clone().into(),
                    options: strings(x.options.iter().map(|(_, l)| l.clone()).collect()),
                    chosen: x
                        .options
                        .iter()
                        .position(|(v, _)| *v == value)
                        .map(|i| i as i32)
                        .unwrap_or(-1),
                    ticks: model(
                        x.options
                            .iter()
                            .map(|(v, _)| picked.contains(&v.as_str()))
                            .collect(),
                    ),
                    hour: (if m / 60 % 12 == 0 { 12 } else { m / 60 % 12 })
                        .to_string()
                        .into(),
                    minute: format!("{:02}", m % 60).into(),
                    pm: m >= 720,
                    words: view::clock_of(m).into(),
                    value: value.into(),
                }
            })
            .collect(),
    ));
}

fn form_set(
    win: &HealthWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    i: usize,
    value: Option<String>,
    chip: Option<usize>,
) {
    let Some((id, a, _, _)) = st.form.clone() else {
        return;
    };
    let f = forms::form(&id, &a, &ask_of(st, phone));
    let Some(field) = f.fields.get(i) else { return };
    let v = match (field.kind, value, chip) {
        (FieldKind::Choice, _, Some(j)) => field
            .options
            .get(j)
            .map(|(v, _)| v.clone())
            .unwrap_or_default(),
        (FieldKind::Multi, _, Some(j)) => {
            let Some((v, _)) = field.options.get(j) else {
                return;
            };
            let mut now: Vec<String> = a
                .get(&field.key)
                .cloned()
                .unwrap_or_default()
                .split(',')
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
            if let Some(p) = now.iter().position(|x| x == v) {
                now.remove(p);
            } else {
                now.push(v.clone());
            }
            now.join(",")
        }
        (_, Some(v), _) => v,
        _ => return,
    };
    let redraw = field.kind != FieldKind::Text && field.kind != FieldKind::Number;
    if let Some((_, a, edited, _)) = st.form.as_mut() {
        a.insert(field.key.clone(), v);
        *edited = true;
    }
    if redraw {
        show_form(win, st, phone);
    }
}

fn form_time(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize, which: i32, by: i32) {
    let Some((id, a, _, _)) = st.form.clone() else {
        return;
    };
    let f = forms::form(&id, &a, &ask_of(st, phone));
    let Some(field) = f.fields.get(i) else { return };
    let m: i32 = a
        .get(&field.key)
        .and_then(|v| v.parse().ok())
        .unwrap_or(12 * 60);
    let step = if which == 0 { 60 } else { 5 };
    let next = (m + by * step).rem_euclid(24 * 60);
    form_set(win, st, phone, i, Some(next.to_string()), None);
    show_form(win, st, phone);
}

/// Whether form field `i` is a day (today, yesterday, two days ago, or one picked).
fn is_day_field(st: &Ui, phone: &dyn AppPhone, i: usize) -> bool {
    let Some((id, a, _, _)) = st.form.clone() else {
        return false;
    };
    let f = forms::form(&id, &a, &ask_of(st, phone));
    f.fields
        .get(i)
        .is_some_and(|x| x.options.len() == 4 && x.options.first().is_some_and(|o| o.0 == "0"))
}

/// A day from Android's date picker into form field `i`, as days before today.
fn pick_form_day(phone: &dyn AppPhone, i: usize) {
    let zone = health_logic::phone::tz(phone);
    let today = health::day::day_of(phone.now(), &zone, 0);
    phone.pick_date(
        (
            i32::from(today.year()),
            today.month() as u32,
            today.day() as u32,
        ),
        Box::new(move |got| {
            let Some((y, m, d)) = got else { return };
            later(move |win, st, phone| {
                let Ok(picked) = jiff::civil::Date::new(y as i16, m as i8, d as i8) else {
                    return;
                };
                let back = health::day::days_between(picked, today).max(0);
                form_set(win, st, phone, i, Some(back.to_string()), None);
                show_form(win, st, phone);
            });
        }),
    );
}

/// A time field moved to the morning or the afternoon (the time picker's am and pm).
fn form_half(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize, pm: bool) {
    let Some((id, a, _, _)) = st.form.clone() else {
        return;
    };
    let f = forms::form(&id, &a, &ask_of(st, phone));
    let Some(field) = f.fields.get(i) else { return };
    let m: i32 = a
        .get(&field.key)
        .and_then(|v| v.parse().ok())
        .unwrap_or(12 * 60);
    let next = match (pm, m >= 720) {
        (true, false) => m + 720,
        (false, true) => m - 720,
        _ => m,
    };
    form_set(win, st, phone, i, Some(next.to_string()), None);
    show_form(win, st, phone);
}

fn form_done(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone, back: &str) {
    st.form = None;
    if back == "settings" {
        win.set_screen(1);
        show_settings(win, st, phone);
    } else if !st.pages.is_empty() {
        show_page(win, st, phone);
    } else {
        win.set_screen(0);
        refresh(win, st, phone);
    }
}

fn save_form(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((id, a, _, back)) = st.form.clone() else {
        return;
    };
    if id == "cycle_report" {
        make_cycle_report(win, st, phone, &a, &back);
        return;
    }
    let energy = st.energy();
    match forms::save(&id, &a, &mut st.k, phone, energy) {
        Ok(made) => {
            if id == "about" {
                open_form(win, st, phone, "goals", "");
                return;
            }
            if id == "goals" {
                first_open_done(win, st, phone);
                return;
            }
            form_done(win, st, phone, &back);
            if id == "make_food" {
                if let Some(fid) = made.clone() {
                    open_food(win, st, phone, &format!("own:{fid}"));
                    return;
                }
            }
            // a setting's own form (a goal, the bedtime reminder's time): its row shows the new value, so no
            // "Saved" over the page's lower rows (it covered the row the screens walk tapped next)
            if back == "settings" && (id.starts_with("num:") || id.starts_with("clock:")) {
                return;
            }
            match made {
                Some(nid) => saved(win, st, nid, &w("hl_saved")),
                None => say(win, &w("hl_saved"), false),
            }
        }
        Err(problem) => win.set_fm_problem(problem.into()),
    }
}

/// The cycle report: made on the phone, handed to the share sheet (handover §7.9).
fn make_cycle_report(
    win: &HealthWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    a: &Answers,
    back: &str,
) {
    let me = st.k.me();
    let snap = Snap::read(&st.k, &me);
    let days: Vec<health::model::CycleDay> = snap.cycle.into_iter().map(|(_, c)| c).collect();
    let today = health::day::day_of(phone.now(), &tz(phone), st.k.settings.day_start());
    match health_logic::report::pdf(&days, forms::report_choice(a), today) {
        Ok(pdf) => {
            form_done(win, st, phone, back);
            if let Err(e) = phone.share_files(&[(
                health_logic::report::file_name(today),
                "application/pdf".into(),
                pdf,
            )]) {
                say(win, &e, false);
            }
        }
        Err(problem) => win.set_fm_problem(problem.into()),
    }
}

fn form_back(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((id, _, edited, back)) = st.form.clone() else {
        return;
    };
    if id == "about" {
        st.form = None;
        win.set_screen(2);
        return;
    }
    if id == "goals" {
        open_form(win, st, phone, "about", "");
        return;
    }
    if edited {
        ask(
            win,
            st,
            "form",
            &w("hl_save_changes"),
            "",
            &w("save"),
            false,
        );
        win.set_ask_other(w("hl_dont_save").into());
    } else {
        form_done(win, st, phone, &back);
    }
}

fn first_open_done(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.form = None;
    act::welcomed(&mut st.k);
    win.set_tab(0);
    win.set_screen(0);
    refresh(win, st, phone);
    ask_hc(st, phone);
    // Health Connect isn't ready: say where watches and other apps are connected (first open said nothing)
    if phone.hc_status() != HcStatus::Ready {
        say(win, &w("hl_hc_hint"), false);
    }
    if phone.hc_status() != HcStatus::Ready
        && st.k.settings.bool("move.phone_steps")
        && phone.counts_steps()
    {
        // Health Connect's own question isn't showing: ask for Physical activity now (Android 10 to 13)
        phone.ask("activity");
        phone.every(jobs::STEPS, 30);
    }
}

/// Asks Health Connect's permissions for what's turned on (each asked when first needed).
fn ask_hc(st: &Ui, phone: &dyn AppPhone) {
    if phone.hc_status() != HcStatus::Ready {
        return;
    }
    let s = &st.k.settings;
    phone.hc_ask(
        &health_logic::hc::kinds(s),
        &health_logic::hc::writes(s),
        s.bool("hc.background"),
        false,
    );
}

// ---------------------------------------------------------------- food

/// A food by its key: `own:<id>`, `entry:<id>`, `meal:<id>`, `afcd:<id>`, `off:<barcode>`, or a favourite's key.
fn food_of(st: &Ui, phone: &dyn AppPhone, key: &str) -> Option<Food> {
    let me = st.k.me();
    let snap = Snap::read(&st.k, &me);
    if let Some(id) = key.strip_prefix("own:") {
        return snap
            .foods
            .iter()
            .find(|(i, _)| i == id)
            .map(|(_, f)| f.clone());
    }
    if let Some(id) = key.strip_prefix("entry:") {
        return snap
            .entries
            .iter()
            .find(|(i, _)| i == id)
            .map(|(_, e)| view::entry_food(e));
    }
    if let Some(f) = snap.favourites.iter().find(|(_, f)| f.key == key) {
        return Some(f.1.food.clone());
    }
    if let Some((_, e)) = snap.entries.iter().rev().find(|(_, e)| e.food == key) {
        if !key.starts_with("afcd:") {
            return Some(view::entry_food(e));
        }
    }
    if let Some(f) = st.add.found.iter().find(|f| f.key == key) {
        return Some(f.food.clone());
    }
    if key.starts_with("afcd:") {
        return phone.afcd_get(key).map(|p| product_food(&p, "afcd"));
    }
    None
}

/// A list's product as a food.
pub(crate) fn product_food(p: &plenty_nutrition::Product, source: &str) -> Food {
    Food {
        name: p.name.clone(),
        brand: p.brand.clone(),
        barcode: p.barcode.clone(),
        per100: p.per100.clone(),
        per: if p.per.is_empty() {
            "g".into()
        } else {
            p.per.clone()
        },
        servings: p.servings.clone(),
        source: source.into(),
        ..Food::default()
    }
}

fn open_food(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str) {
    let Some(food) = food_of(st, phone, key) else {
        return;
    };
    let unit = if food.servings.is_empty() || st.k.settings.bool("food.grams_first") {
        food.servings.len()
    } else {
        0
    };
    st.detail = Detail {
        key: key.to_string(),
        amount: if unit >= food.servings.len() {
            100
        } else {
            1000
        },
        unit,
        meal: st.add.meal,
        food,
    };
    st.pages.push(format!("food:{key}"));
    show_page(win, st, phone);
}

fn eat_detail(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let d = st.detail.clone();
    let amount = if d.unit >= d.food.servings.len() {
        health::food::Amount::Grams(d.amount)
    } else {
        health::food::Amount::Serving(
            d.food
                .servings
                .get(d.unit)
                .map(|s| s.name.clone())
                .unwrap_or_default(),
            d.amount,
        )
    };
    let e = health::food::entry(&d.food, &d.key, &amount, phone.now(), d.meal as u8);
    if let Ok(id) = act::eat(&mut st.k, phone, e) {
        let words = forms::added_words(&st.k, d.meal as u8);
        st.pages
            .retain(|p| !p.starts_with("food:") && p != "add_food");
        show_page(win, st, phone);
        saved(win, st, id, &words);
    }
}

fn search_food(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let typed = st.add.typed.trim().to_string();
    st.add.found = phone
        .afcd(&typed)
        .into_iter()
        .map(|p| health::food::Found {
            group: health::food::Group::Australian,
            key: p.key.clone(),
            food: product_food(&p, "afcd"),
        })
        .collect();
    show_page(win, st, phone);
    if typed.chars().count() < 3 || !st.k.settings.bool("online.off") {
        return;
    }
    let asked = typed.clone();
    phone.off_search(
        &asked,
        Box::new(move |found| {
            later(move |win, st, phone| {
                if st.add.typed.trim() != typed {
                    return;
                }
                st.add
                    .found
                    .extend(found.into_iter().map(|p| health::food::Found {
                        group: health::food::Group::Online,
                        key: if p.key.is_empty() {
                            format!("off:{}", p.barcode)
                        } else {
                            p.key.clone()
                        },
                        food: product_food(&p, "off"),
                    }));
                if st.pages.last().map(String::as_str) == Some("add_food") {
                    show_page(win, st, phone);
                }
            });
        }),
    );
}

/// A barcode read: the food found (here, or on Open Food Facts), or Make a food.
fn barcode(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone, code: &str) {
    let code: String = code.chars().filter(char::is_ascii_digit).take(20).collect();
    if code.is_empty() {
        say(win, &w("hl_barcode_not_found"), false);
        return;
    }
    let me = st.k.me();
    let snap = Snap::read(&st.k, &me);
    if let Some((id, _)) = snap.foods.iter().find(|(_, f)| f.barcode == code) {
        let key = format!("own:{id}");
        open_food(win, st, phone, &key);
        return;
    }
    if !st.k.settings.bool("online.off") {
        open_form(win, st, phone, &format!("make_food:{code}"), "");
        return;
    }
    say(win, &w("hl_looking_up"), false);
    let asked = code.clone();
    phone.off_product(
        &asked,
        Box::new(move |got| {
            later(move |win, st, phone| match got {
                Ok(p) => {
                    let key = format!("off:{}", p.barcode);
                    st.add.found.retain(|f| f.key != key);
                    st.add.found.push(health::food::Found {
                        group: health::food::Group::Online,
                        key: key.clone(),
                        food: product_food(&p, "off"),
                    });
                    open_food(win, st, phone, &key);
                }
                Err(plenty_nutrition::off::Problem::Offline) => {
                    say(win, &w("hl_offline"), false);
                    open_form(win, st, phone, &format!("make_food:{code}"), "");
                }
                Err(_) => {
                    say(win, &w("hl_barcode_not_found"), false);
                    open_form(win, st, phone, &format!("make_food:{code}"), "");
                }
            });
        }),
    );
}

fn copy_yesterday(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let copies = with_ctx(st, phone, |cx| {
        let shown = health::day::add_days(cx.today(), -st.food_back);
        let (a, b) = cx.bounds(health::day::add_days(shown, -1));
        cx.snap
            .entries
            .iter()
            .filter(|(_, e)| e.time >= a && e.time < b)
            .map(|(_, e)| e.clone())
            .collect::<Vec<health::model::Entry>>()
    });
    let n = copies.len();
    for mut e in copies {
        e.time += health::DAY;
        let _ = act::eat(&mut st.k, phone, e);
    }
    say(win, &fill("hl_copied", &[&n.to_string()]), false);
    refresh(win, st, phone);
}

// ---------------------------------------------------------------- taps

/// Everything tapped on a screen: `what:detail`.
pub(crate) fn tapped(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let (what, rest) = id.split_once(':').unwrap_or((id, ""));
    match what {
        "tab" => {
            st.pages.clear();
            win.set_screen(0);
            win.set_tab(rest.parse().unwrap_or(0));
            refresh(win, st, phone);
        }
        "open" | "page" => open_page(win, st, phone, rest),
        "settings" => {
            let page = match rest {
                "water" => pages::WATER,
                "sleep" => pages::SLEEP,
                "cycle" => pages::CYCLE,
                "food" => pages::FOOD,
                "watches" => pages::WATCHES,
                _ => "",
            };
            open_settings_at(win, st, phone, page);
        }
        "form" => {
            if rest == "food" {
                let meal = with_ctx(st, phone, |cx| {
                    let z = health::day::zoned(cx.now, cx.tz);
                    health::food::meal_for(
                        i32::from(z.hour()) * 60 + i32::from(z.minute()),
                        cx.s.meals().len(),
                    )
                });
                st.add = AddFood {
                    meal: usize::from(meal),
                    ..AddFood::default()
                };
                open_page(win, st, phone, "add_food");
            } else {
                open_form(win, st, phone, rest, "");
            }
        }
        "drink" => {
            let me = st.k.me();
            let snap = Snap::read(&st.k, &me);
            if let Some((_, d)) = snap.drinks.get(rest.parse::<usize>().unwrap_or(0)) {
                let ml = d.default_ml;
                if let Ok(nid) = act::drink(&mut st.k, phone, d, ml) {
                    saved(win, st, nid, &fill("hl_added_ml", &[&ml.to_string()]));
                }
            }
            refresh(win, st, phone);
        }
        "fast" => {
            match rest {
                "start" => {
                    if act::start_fast(&mut st.k, phone).is_some() {
                        phone.ask("notifications");
                    }
                }
                "end" => {
                    let _ = act::end_fast(&mut st.k, phone);
                }
                _ => {
                    let on = !st.k.settings.bool("fast.tell_done");
                    act::set(&mut st.k, phone, "fast.tell_done", serde_json::json!(on));
                }
            }
            refresh(win, st, phone);
        }
        "add_food" => {
            st.add = AddFood {
                meal: rest.parse().unwrap_or(0),
                ..AddFood::default()
            };
            open_page(win, st, phone, "add_food");
        }
        "chip" => {
            st.add.chip = rest.parse().unwrap_or(0);
            show_page(win, st, phone);
        }
        "food" => open_food(win, st, phone, rest),
        "eat" => {
            let Some(food) = food_of(st, phone, rest) else {
                return;
            };
            let meal = st.add.meal as u8;
            let e = forms::one_serving(&food, rest, meal, phone.now());
            if let Ok(nid) = act::eat(&mut st.k, phone, e) {
                let words = forms::added_words(&st.k, meal);
                saved(win, st, nid, &words);
            }
        }
        "unit" => {
            let u: usize = rest.parse().unwrap_or(0);
            st.detail.amount = if u >= st.detail.food.servings.len() {
                100
            } else {
                1000
            };
            st.detail.unit = u;
            show_page(win, st, phone);
        }
        "meal" => {
            st.detail.meal = rest.parse().unwrap_or(0);
            show_page(win, st, phone);
        }
        "amt" => {
            let grams = st.detail.unit >= st.detail.food.servings.len();
            let step = if grams { 10 } else { 500 };
            let lo = if grams { 1 } else { 250 };
            st.detail.amount = if rest == "-" {
                (st.detail.amount - step).max(lo)
            } else {
                (st.detail.amount + step).min(if grams { 5000 } else { 20_000 })
            };
            show_page(win, st, phone);
        }
        "fav" => {
            let key = rest.to_string();
            let me = st.k.me();
            let fid = health::model::ids::favourite(&me, &key);
            if st.k.record(&fid).is_some() {
                act::delete(&mut st.k, phone, &fid);
            } else {
                let fav = health::model::Favourite {
                    key: key.clone(),
                    food: st.detail.food.clone(),
                    ..health::model::Favourite::default()
                };
                let _ = act::keep(&mut st.k, phone, &fid, Record::Favourite(fav));
                say(win, &w("hl_favourited"), false);
            }
            show_page(win, st, phone);
        }
        "report" => phone.open_link(&format!("https://world.openfoodfacts.org/product/{rest}")),
        "day" => {
            if let Some(d) = health::day::parse_key(rest) {
                // a day in Trends' month grid opens that day's food
                let back = with_ctx(st, phone, |cx| health::day::days_between(d, cx.today()));
                st.food_back = back.max(0);
                win.set_tab(1);
            } else {
                let by: i64 = rest.parse().unwrap_or(0);
                st.food_back = if by == 0 {
                    0
                } else {
                    (st.food_back - by).max(0)
                };
            }
            refresh(win, st, phone);
        }
        "range" => {
            st.range = rest.parse().unwrap_or(0);
            refresh(win, st, phone);
        }
        "pick" => {
            st.pick = rest.parse().unwrap_or(0);
            refresh(win, st, phone);
        }
        "month" => {
            let by: i64 = rest.parse().unwrap_or(0);
            if st.pages.last().map(String::as_str) == Some("cycle") {
                st.cycle_month = if by == 0 {
                    0
                } else {
                    (st.cycle_month + by).min(0)
                };
                show_page(win, st, phone);
            } else {
                st.trends_month = if by == 0 {
                    0
                } else {
                    (st.trends_month + by).min(0)
                };
                refresh(win, st, phone);
            }
        }
        "item" => open_page(win, st, phone, id),
        "edit" => open_form(win, st, phone, id, ""),
        "delete" => {
            act::delete(&mut st.k, phone, rest);
            st.undo = Some(Undo::PutBack(rest.to_string()));
            st.pages.pop();
            show_page(win, st, phone);
            say(win, &w("hl_moved_to_bin"), true);
        }
        "copy_yesterday" => copy_yesterday(win, st, phone),
        "scan" => {
            phone.scan_barcode(
                &w("hl_sc_scan"),
                Box::new(move |code| {
                    let Some(code) = code else { return };
                    later(move |win, st, phone| barcode(win, st, phone, &code));
                }),
            );
        }
        "scan_photo" => phone.pick_photo(Box::new(move |bytes| {
            let Some(bytes) = bytes else { return };
            let read = plenty_ui::picture::Read {
                max_side: 2000,
                upright: true,
            };
            let code = plenty_ui::picture::decode(&bytes, &read)
                .ok()
                .and_then(|pic| {
                    plenty_codes::find_argb(&pic.pixels, pic.width as usize, pic.height as usize)
                        .into_iter()
                        .next()
                })
                .map(|c| c.text);
            later(move |win, st, phone| match code {
                Some(c) => barcode(win, st, phone, &c),
                None => say(win, &w("hl_barcode_not_found"), false),
            });
        })),
        "ring" => {
            if let Some((rings, _)) = st.draft.as_mut() {
                if let Some(p) = rings.iter().position(|r| r == rest) {
                    rings.remove(p);
                } else if rings.len() >= 3 {
                    say(win, &w("hl_three_rings"), false);
                } else {
                    rings.push(rest.to_string());
                }
            }
            show_page(win, st, phone);
        }
        "card_size" | "card_up" | "card_down" => {
            let i: usize = rest.parse().unwrap_or(0);
            if let Some((_, cards)) = st.draft.as_mut() {
                match what {
                    "card_size" => {
                        if let Some(c) = cards.get_mut(i) {
                            c.1 = !c.1;
                        }
                    }
                    "card_up" if i > 0 && i < cards.len() => cards.swap(i, i - 1),
                    "card_down" if i + 1 < cards.len() => cards.swap(i, i + 1),
                    _ => {}
                }
            }
            show_page(win, st, phone);
        }
        "edit_today" => save_edit_today(win, st, phone),
        "cycle_day" => open_form(win, st, phone, id, ""),
        "cycle_report" => open_form(win, st, phone, "cycle_report", ""),
        "session" => say(win, &w("hl_lives_elsewhere"), false),
        "menu" => {
            let s = tab_screen(st, phone, 0);
            open_menu(win, st, s.menu, true);
        }
        _ => phone.log(&format!("tap: {what} not here")),
    }
}

fn save_edit_today(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if let Some((rings, cards)) = st.draft.take() {
        let cards: Vec<serde_json::Value> = cards
            .into_iter()
            .map(|(c, large, on)| serde_json::json!({"card": c, "large": large, "on": on}))
            .collect();
        act::set(&mut st.k, phone, "today.rings", serde_json::json!(rings));
        act::set(
            &mut st.k,
            phone,
            "today.cards",
            serde_json::Value::Array(cards),
        );
    }
    st.pages.retain(|p| p != "edit_today");
    if win.get_screen() == 3 && st.pages.is_empty() && st.nav.depth() > 0 {
        win.set_screen(1);
        show_settings(win, st, phone);
        return;
    }
    show_page(win, st, phone);
    say(win, &w("hl_saved"), false);
}

fn open_menu(win: &HealthWindow, st: &mut Ui, menu: Vec<(String, String)>, at_action: bool) {
    win.set_menu_items(model(
        menu.iter()
            .map(|(_, t)| MenuItem {
                title: t.clone().into(),
                line: SharedString::new(),
                ticked: false,
                danger: false,
            })
            .collect(),
    ));
    st.menu = menu;
    win.set_menu_at_action(at_action);
    win.set_menu_open(true);
}

// ---------------------------------------------------------------- Settings

fn settings_tapped(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone, s: usize, r: usize) {
    let Some(row) = st
        .page(phone)
        .sections
        .get(s)
        .and_then(|x| x.rows.get(r))
        .cloned()
    else {
        return;
    };
    match st.nav.tap(&row) {
        Tapped::Opened => show_settings(win, st, phone),
        Tapped::Choose {
            title,
            options,
            chosen,
        } => {
            win.set_choice_title(title.into());
            win.set_choice_options(strings(options));
            win.set_choice_index(chosen as i32);
            win.set_dialog(1);
        }
        Tapped::Set(key, v) => set_value(win, st, phone, &key, &v),
        Tapped::Action(id) if more::other_sync_action(win, st, phone, &id, r) => {}
        Tapped::Action(id) => settings_action(win, st, phone, &id),
        // Transfer between devices' buttons and What's stored (Plenty Core 0.32.0)
        Tapped::Move(m) => settings_action(win, st, phone, m.id()),
        Tapped::Colour => {
            if let plenty_ui::settings::Row::Colour {
                title,
                key,
                palette,
                chosen,
                ..
            } = row.base().clone()
            {
                open_colour(win, &title, key, &palette, chosen);
            }
        }
        Tapped::Open(url) => phone.open_link(&url),
        // Settings › Plenty Connect's Join Plenty Connect (Plenty Core 0.33.0's one flow)
        Tapped::Join => open_join(win, phone),
        Tapped::Nothing => {}
    }
}

fn set_value(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str, v: &Value) {
    if more::export_tick(st, key, matches!(v, Value::Bool(true))) {
        show_settings(win, st, phone);
        return;
    }
    if key == "sync_minutes" {
        if let Value::Int(m) = v {
            if let Some(d) = phone.data_dir() {
                health_logic::keep::SyncInfo::change(&d, |i| i.minutes = *m);
            }
            phone.every(jobs::SYNC, *m);
        }
        show_settings(win, st, phone);
        return;
    }
    if st.shared.set(key, v) {
        st.keep_prefs(None);
        // offline mode and the proxy go through the privacy round at once (a proxy that can't be used says why)
        if matches!(
            key,
            "plenty_offline" | "plenty_proxy" | "plenty_share_privately" | "plenty_plain_names"
        ) {
            if let Some(problem) = phone.privacy_apply(&st.shared) {
                say(win, &problem, false);
            }
        }
        if key == "plenty_secure_screen" {
            phone.secure_screen(matches!(v, Value::Bool(true)));
        }
        apply_look(win, st, phone);
        show_settings(win, st, phone);
        return;
    }
    let Some(json) = pages::value(key, v) else {
        show_settings(win, st, phone);
        return;
    };
    let on = json.as_bool() == Some(true);
    if key == "notify.lock" {
        phone.set_lock_screen(json.as_str().unwrap_or("words"));
    }
    match key {
        // the first time: Before you turn on fasting
        "fast.on" if on && !st.k.settings.bool("fast.asked") => {
            ask(
                win,
                st,
                "fasting",
                &w("hl_fast_note_title"),
                &w("hl_fast_note"),
                &w("hl_turn_on"),
                false,
            );
            win.set_ask_no(w("hl_not_for_me").into());
            win.set_ask_link(w("hl_fast_help").into());
            return;
        }
        "cycle.on" if !on && st.k.settings.bool("cycle.on") => {
            ask(
                win,
                st,
                "cycle_off",
                &w("hl_turn_off"),
                &w("hl_turn_off_cycle"),
                &w("hl_turn_off"),
                false,
            );
            return;
        }
        "fast.plan" if json.as_str() == Some("own") => {
            open_form(win, st, phone, "fast_own", "settings");
            return;
        }
        "cycle.lock" | "cycle.phone_only" if !on && st.k.settings.bool(key) => {
            // protected: turning it off asks for the fingerprint first
            let key = key.to_string();
            phone.ask_fingerprint(Box::new(move |yes| {
                if yes {
                    later(move |win, st, phone| {
                        act::set(&mut st.k, phone, &key, serde_json::json!(false));
                        show_settings(win, st, phone);
                    });
                }
            }));
            return;
        }
        _ => {}
    }
    act::set(&mut st.k, phone, key, json);
    if on && (key.starts_with("hc.read.") || key.starts_with("hc.write.") || key == "hc.background")
    {
        ask_hc(st, phone);
    }
    if on
        && (key == "water.remind_on"
            || key == "sleep.bed_remind"
            || key == "notify.goals"
            || key == "fast.tell_done")
    {
        phone.ask("notifications");
    }
    if key == "fast.on" {
        phone.set_shortcuts(on);
    }
    if key == "move.phone_steps" && phone.counts_steps() {
        if on {
            phone.ask("activity");
            phone.every(jobs::STEPS, 30);
            count_steps(phone);
        } else {
            phone.every(jobs::STEPS, 0);
        }
    }
    show_settings(win, st, phone);
}

/// This phone's own steps (Android 8 to 13): read the step counter now, then show what changed.
fn count_steps(phone: &dyn AppPhone) {
    phone.count_steps(Box::new(|added| {
        if added <= 0 {
            return;
        }
        later(move |win, st, phone| {
            // the count was kept in its own copy: read it again
            if let Some(d) = phone.data_dir() {
                if let Ok(k) = Kept::open(&d) {
                    st.k = k;
                }
            }
            if win.get_screen() == 0 {
                refresh(win, st, phone);
            }
        });
    }));
}

fn settings_action(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let (what, rest) = id.split_once(':').unwrap_or((id, ""));
    match what {
        "form" => return open_form(win, st, phone, rest, "settings"),
        "num" => return open_form(win, st, phone, id, "settings"),
        "page" => {
            win.set_screen(3);
            open_page(win, st, phone, rest);
            return;
        }
        "settings" => {
            st.nav.open(pages::CYCLE);
            return show_settings(win, st, phone);
        }
        "link" => {
            phone.open_link(if rest == "eat" {
                "https://www.eatforhealth.gov.au/"
            } else {
                "https://www.health.gov.au/topics/physical-activity-and-exercise/physical-activity-and-exercise-guidelines-for-all-australians"
            });
            return;
        }
        "priority" => {
            let key = match rest {
                "sleep" => "hc.priority.sleep",
                "heart" => "hc.priority.heart",
                "weight" => "hc.priority.weight",
                _ => "hc.priority.steps",
            };
            // each tap moves the next source to the top
            let mut list = st.k.settings.list(key);
            for s in &st.k.state.sources {
                if !list.contains(s) {
                    list.push(s.clone());
                }
            }
            if list.len() > 1 {
                list.rotate_left(1);
            }
            act::set(&mut st.k, phone, key, serde_json::json!(list));
            return show_settings(win, st, phone);
        }
        _ => {}
    }
    match id {
        "help" => open_help(win),
        "help_web" => {
            if let Some(plenty_ui::actions::Do::Open(url)) =
                plenty_ui::actions::action("help_web", &pages::app(), "")
            {
                phone.open_link(&url);
            }
        }
        "android_notifications" => phone.open_system("notifications"),
        "plenty_bin" | "bin" | "recycle_bin" => show_bin(win, st),
        "add_widget" | "add_widget_water" | "add_widget_steps" => {
            let which = match id {
                "add_widget_water" => "water",
                "add_widget_steps" => "steps",
                _ => "today",
            };
            if !phone.add_widget(which) {
                say(win, &w("hl_widgets_line"), false);
            }
        }
        "add_tile" => phone.request_tile(Box::new(|added| {
            later(move |win, _, _| match added {
                Some(true) => say(win, &w("hl_tile_added"), false),
                Some(false) => {}
                None => say(win, &w("hl_tile_line"), false),
            });
        })),
        "app_lock" => {
            let lock = st.lock();
            let purpose = if lock.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            open_lock(win, purpose, &lock);
        }
        "sync_now" => {
            say(win, &w("plenty_connect_syncing"), false);
            phone.run_job(jobs::SYNC, true);
        }
        "leave" | "leave_all" => more::leave_ask(win, st, id == "leave_all"),
        "notifications" => {
            if phone.notifications_allowed() {
                phone.open_system("notifications");
            } else {
                phone.ask("notifications");
            }
        }
        "camera" | "activity" | "exact_alarms" => phone.ask(id),
        "health_connect" => ask_hc(st, phone),
        "android_permissions" => phone.open_system("app"),
        "feedback" => {
            win.set_feedback_details(phone.feedback_details().into());
            win.set_feedback_from(win.get_screen());
            win.set_screen(14);
        }
        x if phone.privacy_action(x) => show_settings(win, st, phone),
        "privacy_link" => phone.open_link("https://apps.plentysoftware.org/privacy/"),
        // Help's Plenty Software row (Plenty Core before housekeeping-core passes it here)
        "plenty_software" => phone.open_link(plenty_ui::actions::WEBSITE),
        "made_by" | "source" => phone.open_link("https://github.com/plentysoftware/plenty-health"),
        "reset_settings" => {
            st.k.settings = health_logic::keep::Settings::default();
            let _ = st.k.save();
            show_settings(win, st, phone);
        }
        "backup_folder" | "choose_folder" => more::pick_backup_folder(win, phone),
        "open_format" => {
            st.nav.open(ids::FORMAT);
            show_settings(win, st, phone);
        }
        "afcd_info" => say(win, &w("hl_afcd_info"), false),
        "move_info" => say(win, &w("hl_move_count_info"), false),
        "read_now" => read_now(win, st, phone),
        "open_hc" | "get_hc" => phone.hc_open(),
        "hc_history" => {
            let s = &st.k.settings;
            phone.hc_ask(&health_logic::hc::kinds(s), &[], false, true);
        }
        "cycle_report" => open_form(win, st, phone, "cycle_report", "settings"),
        "delete_cycle" => ask(
            win,
            st,
            "delete_cycle",
            &w("hl_delete_cycle"),
            &w("hl_delete_cycle_q"),
            &w("delete"),
            true,
        ),
        other if more::data_action(win, st, phone, other) => {}
        _ => phone.log(&format!("settings: {id} not here yet")),
    }
}

/// Reads Health Connect now, then shows what came in.
fn read_now(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if phone.hc_status() != HcStatus::Ready {
        return;
    }
    say(win, &w("hl_reading_now"), false);
    let _ = st;
    phone.hc_read(Box::new(|problem| {
        later(move |win, st, phone| {
            // the read kept its records in its own copy: read them again
            if let Some(d) = phone.data_dir() {
                if let Ok(k) = Kept::open(&d) {
                    st.k = k;
                }
            }
            if let Some(p) = problem {
                say(win, &p, false);
            }
            if win.get_screen() == 1 {
                show_settings(win, st, phone);
            } else {
                refresh(win, st, phone);
            }
        });
    }));
}

fn show_bin(win: &HealthWindow, st: &Ui) {
    let items: Vec<BinItem> =
        st.k.bin()
            .into_iter()
            .map(|(_, r, _)| BinItem {
                title: bin_title(&r).into(),
                line: SharedString::new(),
            })
            .collect();
    win.set_bin_title(w("plenty_bin").into());
    win.set_bin_items(model(items));
    win.set_screen(6);
}

fn bin_title(r: &Record) -> String {
    match r {
        Record::Water(x) => format!("{} · {} mL", x.drink, x.ml),
        Record::Entry(e) => e.name.clone(),
        Record::Workout(x) => view::workout_name(x),
        Record::Weight(x) => x
            .weight_g
            .map(|g| format!("{} kg", health::units::kg_text(g)))
            .unwrap_or_else(|| w("hl_weight")),
        Record::Sleep(x) => format!(
            "{} · {}",
            w("hl_sleep"),
            view::hours_min((x.end - x.start) / 60_000)
        ),
        Record::Fast(_) => w("hl_fasting"),
        Record::Food(f) => f.name.clone(),
        Record::Meal(m) => m.name.clone(),
        Record::Drink(d) => d.name.clone(),
        Record::CycleDay(c) => format!("{} · {}", w("hl_cycle"), c.date),
        _ => r.kind().to_string(),
    }
}

/// Opens Plenty Core 0.33.0's one Join Plenty Connect flow (first open's Join Plenty Connect, Settings › Plenty
/// Connect's): Use Plenty Connect on this phone, or scan the QR code or paste a join link on one page.
pub(crate) fn open_join(win: &HealthWindow, phone: &dyn AppPhone) {
    let syncs: Vec<String> = ["hl_food", "hl_water", "hl_move", "hl_sleep", "hl_weight"]
        .into_iter()
        .map(w)
        .collect();
    let join: JoinThen = Box::new(|link, _now| {
        // Health has no join screen of its own: a scanned or pasted link joins as "Use Plenty Connect" does
        later(move |win, st, phone| join_with(win, st, phone, link));
        Ok(())
    });
    if let Some(host) = phone.join_host(syncs, join) {
        join_open(win, host);
    }
}

/// A plentyconnect://join link the app was opened with: asks first, with Join.
fn join_link_asked(win: &HealthWindow, st: &mut Ui, text: &str) {
    // a pasted message with words round the link reads too (Plenty Core 0.33.0's JoinLink::read)
    let Some(link) = plenty_sync::link::JoinLink::read(text) else {
        say(win, &w("plenty_connect_bad_link"), false);
        return;
    };
    st.join_link = Some(link);
    ask(
        win,
        st,
        "join_link",
        &w("hl_join"),
        &w("hl_join_link_q"),
        &w("plenty_connect_join"),
        false,
    );
}

/// Joins the household with `link`, then the first sync runs; first open goes on to About you.
fn join_with(
    win: &HealthWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    link: plenty_sync::link::JoinLink,
) {
    let Some(client) = phone.client() else {
        say(win, &w("plenty_connect_bad_link"), false);
        return;
    };
    match client.join(&link, &phone.device_name(), None) {
        Ok(_) => {
            let _ = client.hello();
            if let Some((me, _)) = joined(phone) {
                act::me(&mut st.k, phone, Some(&me));
            }
            phone.start_live();
            phone.every(jobs::SYNC, 15);
            phone.run_job(jobs::SYNC, true);
            if !st.k.state.welcomed {
                open_form(win, st, phone, "about", "");
            } else if win.get_screen() == 1 {
                show_settings(win, st, phone);
            } else {
                refresh(win, st, phone);
            }
        }
        Err(e) => say(win, &e.message, false),
    }
}

/// Help (Plenty Core 0.33.0's HelpScreen): Health's own questions, then the family's.
fn open_help(win: &HealthWindow) {
    let own = vec![
        (w("hl_help_q_watch"), w("hl_help_a_watch")),
        (w("hl_help_q_food"), w("hl_help_a_food")),
        (w("hl_help_q_private"), w("hl_help_a_private")),
        (w("hl_help_q_cycle"), w("hl_help_a_cycle")),
    ];
    let items: Vec<HelpItem> = plenty_ui::help::items(&own)
        .into_iter()
        .map(|(q, a)| HelpItem {
            question: q.into(),
            answer: a.into(),
        })
        .collect();
    win.set_help_items(model(items));
    win.set_screen(13);
}

fn asked(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone, answer: i32) {
    let what = std::mem::take(&mut st.asking);
    if what == "join_link" {
        if let Some(link) = st.join_link.take().filter(|_| answer == 1) {
            join_with(win, st, phone, link);
        }
        return;
    }
    if what == "pair" {
        more::pair_answered(answer == 1);
        return;
    }
    match (what.as_str(), answer) {
        ("form", 1) => save_form(win, st, phone),
        ("form", 2) => {
            let back = st.form.as_ref().map(|f| f.3.clone()).unwrap_or_default();
            form_done(win, st, phone, &back);
        }
        ("edit_today", 1) => save_edit_today(win, st, phone),
        ("edit_today", 2) => {
            st.draft = None;
            st.pages.pop();
            if st.pages.is_empty() && st.nav.depth() > 0 {
                win.set_screen(1);
                show_settings(win, st, phone);
            } else {
                show_page(win, st, phone);
            }
        }
        ("fasting", 1) => {
            act::set(&mut st.k, phone, "fast.asked", serde_json::json!(true));
            act::set(&mut st.k, phone, "fast.on", serde_json::json!(true));
            phone.set_shortcuts(true);
            show_settings(win, st, phone);
        }
        ("fasting", _) => {
            act::set(&mut st.k, phone, "fast.asked", serde_json::json!(true));
            show_settings(win, st, phone);
        }
        ("cycle_off", 1) => {
            act::set(&mut st.k, phone, "cycle.on", serde_json::json!(false));
            show_settings(win, st, phone);
        }
        ("delete_cycle", 1) => {
            let n = act::delete_cycle(&mut st.k, phone);
            say(win, &fill("hl_cycle_deleted", &[&n.to_string()]), false);
            show_settings(win, st, phone);
        }
        (d, 1) if d == "leave_one" || d == "leave_all" => more::leave(win, phone, d == "leave_all"),
        _ => {}
    }
}

// ---------------------------------------------------------------- start

/// Where the app was opened (a tile, a shortcut, a widget or a notification).
fn opened(win: &HealthWindow, st: &mut Ui, phone: &dyn AppPhone, place: &str) {
    if !st.k.state.welcomed {
        return;
    }
    match place {
        "water:add" | "add_water" => {
            if let Ok((nid, ml)) = act::first_drink(&mut st.k, phone) {
                saved(win, st, nid, &fill("hl_added_ml", &[&ml.to_string()]));
            }
            refresh(win, st, phone);
        }
        "water" => open_page(win, st, phone, "water"),
        "log_food" => tapped(win, st, phone, "form:food"),
        "scan" => tapped(win, st, phone, "scan"),
        "start_fast" | "fasting" => {
            if place == "start_fast" {
                let _ = act::start_fast(&mut st.k, phone);
            }
            open_page(win, st, phone, "fasting");
        }
        "cycle" => open_page(win, st, phone, "cycle"),
        "cycle_day" => open_form(win, st, phone, "cycle_day", ""),
        "sleep" => tapped(win, st, phone, "tab:3"),
        "move" => tapped(win, st, phone, "tab:2"),
        "watches" => open_settings_at(win, st, phone, pages::WATCHES),
        _ => {}
    }
}

fn words(win: &HealthWindow) {
    let fo = plenty_ui::first_open::one_screen_join(&w("app_name"), &w("hl_promise"));
    win.set_fo_title(fo.title.into());
    win.set_fo_body(fo.body.into());
    win.set_fo_main(w("hl_start_fresh").into());
    win.set_fo_second(w("hl_bring_backup").into());
    win.set_fo_third(w("hl_join").into());
    win.set_fo_link(w("hl_privacy_link").into());
    win.set_w_save(w("save").into());
    win.set_w_cancel(w("cancel").into());
    win.set_w_add(w("hl_add").into());
    win.set_w_you(w("hl_you").into());
    win.set_w_settings(w("settings").into());
    win.set_w_earlier(w("hl_minus_5").into());
    win.set_w_later(w("hl_plus_5").into());
    win.set_w_hour_back(w("hl_minus_hour").into());
    win.set_w_hour_on(w("hl_plus_hour").into());
    // Plenty Core's own words for the bin, with its days filled in
    let bin = plenty_ui::bin::words();
    win.set_bin_explain(bin.explain.into());
    win.set_bin_nothing(bin.nothing.into());
    win.set_bin_empty_label(bin.empty.into());
    win.set_bin_restore(bin.restore.into());
}

/// Starts the app on `win`.
pub fn run(win: &HealthWindow, phone: Rc<dyn AppPhone>) {
    let dir = phone
        .data_dir()
        .unwrap_or_else(|| std::env::temp_dir().join("health"));
    let Ok(mut k) = Kept::open(&dir) else {
        phone.log("start: the store couldn't open");
        return;
    };
    let joined_as = joined(phone.as_ref()).map(|(id, _)| id);
    act::me(&mut k, phone.as_ref(), joined_as.as_deref());
    let shared = Shared::from_prefs(&k.state.shared);
    let st: St = Rc::new(RefCell::new(Ui {
        k,
        nav: Nav::default(),
        shared,
        undo: None,
        pages: Vec::new(),
        form: None,
        food_back: 0,
        range: 0,
        pick: 0,
        trends_month: 0,
        cycle_month: 0,
        add: AddFood::default(),
        detail: Detail::default(),
        draft: None,
        menu: Vec::new(),
        asking: String::new(),
        join_link: None,
        country: phone.country(),
        export: [true; 3],
    }));
    words(win);
    win.set_tabs(tabs());
    {
        let s = st.borrow();
        health_logic::notes::replan(&s.k, phone.as_ref());
        phone.secure_screen(s.shared.hide_screens);
        // the privacy round (Plenty Core 0.33.0) and what the lock screen shows, before anything goes online
        if let Some(problem) = phone.privacy_apply(&s.shared) {
            win.set_message(problem.into());
        }
        phone.set_lock_screen(&s.k.settings.text("notify.lock"));
        win.set_screen(if s.k.state.welcomed { 0 } else { 2 });
        refresh(win, &s, phone.as_ref());
        phone.set_shortcuts(s.k.settings.bool("fast.on"));
    }
    if joined(phone.as_ref()).is_some() {
        phone.every(jobs::SYNC, 15);
        phone.run_job(jobs::SYNC, true);
    }
    wire(win, &st, &phone);
    STATE.with(|s| *s.borrow_mut() = Some((st.clone(), phone.clone())));
    WINDOW.with(|w| *w.borrow_mut() = Some(win.as_weak()));
    {
        let weak = win.as_weak();
        wire_colour(win, move |key, colour| {
            let Some(win) = weak.upgrade() else { return };
            with_state(|s, phone| {
                s.shared.set(key, &Value::Int(i64::from(colour)));
                s.keep_prefs(None);
                apply_look(&win, s, phone);
                show_settings(&win, s, phone);
            });
        });
    }
    {
        let (st_get, st_put, w2, p2) = (st.clone(), st.clone(), win.as_weak(), phone.clone());
        wire_lock(
            win,
            move || st_get.try_borrow().map(|s| s.lock()).unwrap_or_default(),
            move |lock, outcome| {
                let Ok(mut s) = st_put.try_borrow_mut() else {
                    return;
                };
                s.keep_prefs(Some(&lock));
                if let Some(win) = w2.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == 1 {
                        show_settings(&win, &s, p2.as_ref());
                    }
                }
            },
            {
                let p3 = phone.clone();
                move |then| p3.ask_fingerprint(then)
            },
        );
    }
    {
        let mut s = st.borrow_mut();
        let lock = s.lock();
        if lock.locks(phone.now()) {
            open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
        }
        if let Some(place) = phone.opened_at() {
            opened(win, &mut s, phone.as_ref(), &place);
        }
        // opened with a plentyconnect://join link (the server's QR code): Join asked first
        // (not once joined: the same opening is read again if Android starts the screen afresh)
        if let Some(link) = phone
            .join_link_opened()
            .filter(|_| joined(phone.as_ref()).is_none())
        {
            join_link_asked(win, &mut s, &link);
        }
        if s.k.state.welcomed && phone.hc_status() == HcStatus::Ready {
            read_now(win, &mut s, phone.as_ref());
            win.set_message(SharedString::new());
        }
        if s.k.settings.bool("hc.background") {
            phone.every(jobs::READ, 30);
        }
        if s.k.state.welcomed && s.k.settings.bool("move.phone_steps") && phone.counts_steps() {
            phone.every(jobs::STEPS, 30);
            count_steps(phone.as_ref());
        }
    }
    // the clocks (a fast's) move each 30 seconds while the app is open
    let timer = slint::Timer::default();
    {
        let (weak, st, phone) = (win.as_weak(), st.clone(), phone.clone());
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_secs(30),
            move || {
                let (Some(win), Ok(mut s)) = (weak.upgrade(), st.try_borrow_mut()) else {
                    return;
                };
                if let Some(place) = phone.opened_at() {
                    opened(&win, &mut s, phone.as_ref(), &place);
                }
                if win.get_screen() == 0
                    || (win.get_screen() == 3
                        && s.pages.last().map(String::as_str) == Some("fasting"))
                {
                    refresh(&win, &s, phone.as_ref());
                }
            },
        );
    }
    std::mem::forget(timer);
}

fn wire(win: &HealthWindow, st: &St, phone: &Rc<dyn AppPhone>) {
    macro_rules! on {
        ($name:ident, |$w:ident, $s:ident, $p:ident $(, $a:ident : $t:ty)*| $body:block) => {{
            let (weak, st, phone) = (win.as_weak(), st.clone(), phone.clone());
            win.$name(move |$($a: $t),*| {
                let Some($w) = weak.upgrade() else { return Default::default() };
                let Ok(mut guard) = st.try_borrow_mut() else { return Default::default() };
                let $s: &mut Ui = &mut guard;
                let $p: &dyn AppPhone = phone.as_ref();
                $body
            });
        }};
    }
    on!(on_refresh, |win, st, phone| {
        refresh(&win, st, phone);
    });
    on!(on_tab_chosen, |win, st, phone, i: i32| {
        st.pages.clear();
        if i == 1 && win.get_tab() != 1 {
            st.food_back = 0;
        }
        win.set_tab(i);
        win.set_screen(0);
        refresh(&win, st, phone);
    });
    on!(on_settings_opened, |win, st, phone| {
        open_settings_at(&win, st, phone, "");
    });
    on!(on_tapped, |win, st, phone, id: SharedString| {
        tapped(&win, st, phone, &id);
    });
    on!(on_typed, |win,
                   st,
                   phone,
                   id: SharedString,
                   text: SharedString| {
        if id.as_str() == "search" {
            st.add.typed = text.to_string();
            search_food(&win, st, phone);
        }
    });
    on!(on_toggled, |win, st, phone, id: SharedString, on: bool| {
        if let Some(i) = id
            .strip_prefix("card_on:")
            .and_then(|i| i.parse::<usize>().ok())
        {
            if let Some((_, cards)) = st.draft.as_mut() {
                if let Some(c) = cards.get_mut(i) {
                    c.2 = on;
                }
            }
            show_page(&win, st, phone);
        }
    });
    on!(on_add_tapped, |win, st, phone| {
        let s = if win.get_screen() == 3 {
            page_screen(st, phone, &st.pages.last().cloned().unwrap_or_default())
        } else {
            tab_screen(st, phone, win.get_tab())
        };
        if s.add == "menu" {
            open_menu(&win, st, s.menu, true);
        } else if !s.add.is_empty() {
            tapped(&win, st, phone, &s.add);
        }
    });
    on!(on_menu_tapped, |win, st, phone| {
        let s = if win.get_screen() == 3 {
            page_screen(st, phone, &st.pages.last().cloned().unwrap_or_default())
        } else {
            tab_screen(st, phone, win.get_tab())
        };
        open_menu(&win, st, s.menu, false);
    });
    on!(on_menu_picked, |win, st, phone, i: i32| {
        if let Some((id, _)) = st.menu.get(i.max(0) as usize).cloned() {
            tapped(&win, st, phone, &id);
        }
    });
    on!(on_you_tapped, |win, st, phone| {
        open_page(&win, st, phone, "you");
    });
    on!(on_pg_pinned_tapped, |win, st, phone| {
        let id = st.pages.last().cloned().unwrap_or_default();
        if id.starts_with("food:") {
            eat_detail(&win, st, phone);
        } else if id == "edit_today" {
            save_edit_today(&win, st, phone);
        } else if id == "add_food" {
            open_form(&win, st, phone, "quick", "");
        }
    });
    on!(on_page_back, |win, st, phone| {
        page_back(&win, st, phone);
    });
    on!(on_fm_text, |win, st, phone, i: i32, t: SharedString| {
        form_set(
            &win,
            st,
            phone,
            i.max(0) as usize,
            Some(t.to_string()),
            None,
        );
    });
    on!(on_fm_chip, |win, st, phone, i: i32, j: i32| {
        // a day's fourth chip: any day before, from Android's date picker
        if j == 3 && is_day_field(st, phone, i.max(0) as usize) {
            pick_form_day(phone, i.max(0) as usize);
            return;
        }
        form_set(
            &win,
            st,
            phone,
            i.max(0) as usize,
            None,
            Some(j.max(0) as usize),
        );
    });
    on!(on_fm_switch, |win, st, phone, i: i32, on: bool| {
        let v = if on { "on".to_string() } else { String::new() };
        form_set(&win, st, phone, i.max(0) as usize, Some(v), None);
    });
    on!(on_fm_time, |win, st, phone, i: i32, which: i32, by: i32| {
        form_time(&win, st, phone, i.max(0) as usize, which, by);
    });
    on!(on_fm_half, |win, st, phone, i: i32, pm: bool| {
        form_half(&win, st, phone, i.max(0) as usize, pm);
    });
    on!(on_fm_save_tapped, |win, st, phone| {
        save_form(&win, st, phone);
    });
    on!(on_fm_skip_tapped, |win, st, phone| {
        let id = st.form.as_ref().map(|f| f.0.clone()).unwrap_or_default();
        if id == "about" {
            open_form(&win, st, phone, "goals", "");
        } else {
            first_open_done(&win, st, phone);
        }
    });
    on!(on_form_back, |win, st, phone| {
        form_back(&win, st, phone);
    });
    on!(on_undo, |win, st, phone| {
        match st.undo.take() {
            Some(Undo::Forget(id)) => act::undo(&mut st.k, phone, &id),
            Some(Undo::PutBack(id)) => act::put_back(&mut st.k, phone, &id),
            None => {}
        }
        win.set_message(SharedString::new());
        refresh(&win, st, phone);
    });
    on!(on_fo_start, |win, st, phone| {
        open_form(&win, st, phone, "about", "");
    });
    on!(on_fo_backup, |win, st, phone| {
        // Bring in a backup: the file picker straight away (it opened Your data), then Today once it's in
        more::data_action(&win, st, phone, "choose_import");
    });
    on!(on_fo_join, |win, st, phone| {
        let _ = st;
        open_join(&win, phone);
    });
    on!(on_fo_privacy, |win, st, phone| {
        let _ = (win, st);
        phone.open_link("https://apps.plentysoftware.org/privacy/");
    });
    on!(on_help_web, |win, st, phone| {
        settings_action(&win, st, phone, "help_web");
    });
    on!(on_feedback_send, |win,
                           st,
                           phone,
                           email: bool,
                           message: SharedString,
                           details: bool| {
        let _ = st;
        let form = plenty_ui::feedback::Form::new(&pages::app(), &phone.feedback_details());
        let link = if email {
            form.email(message.as_str(), details)
        } else {
            form.github(message.as_str(), details)
        };
        match link {
            Some(l) => phone.open_link(&l),
            None => say(&win, &w("plenty_core_feedback_empty"), false),
        }
    });
    on!(on_settings_back, |win, st, phone| {
        if st.nav.back() {
            show_settings(&win, st, phone);
        } else if st.k.state.welcomed {
            win.set_screen(0);
            if !st.pages.is_empty() {
                show_page(&win, st, phone);
            } else {
                refresh(&win, st, phone);
            }
        } else {
            win.set_screen(2);
        }
    });
    on!(
        on_settings_searched,
        |win, st, phone, text: SharedString| {
            st.nav.query = text.to_string();
            show_settings(&win, st, phone);
        }
    );
    on!(on_settings_tapped, |win, st, phone, s: i32, r: i32| {
        settings_tapped(&win, st, phone, s.max(0) as usize, r.max(0) as usize);
    });
    on!(
        on_settings_toggled,
        |win, st, phone, s: i32, r: i32, _on: bool| {
            settings_tapped(&win, st, phone, s.max(0) as usize, r.max(0) as usize);
        }
    );
    on!(on_chose, |win, st, phone, i: i32| {
        let pick = (i >= 0).then_some(i as usize);
        if let Some((key, v)) = st.nav.chose(pick) {
            set_value(&win, st, phone, &key, &v);
        }
    });
    on!(on_bin_restored, |win, st, phone, i: i32| {
        if let Some((id, _, _)) = st.k.bin().get(i.max(0) as usize).cloned() {
            act::put_back(&mut st.k, phone, &id);
        }
        show_bin(&win, st);
    });
    on!(on_bin_empty, |win, st, phone| {
        let _ = st.k.store.empty_bin(phone.now(), true);
        show_bin(&win, st);
    });
    on!(on_asked, |win, st, phone, answer: i32| {
        asked(&win, st, phone, answer);
    });
    on!(on_ask_link_tapped, |win, st, phone| {
        let _ = (win, st);
        phone.open_link("tel:1800334673");
    });
    on!(on_qr_closed, |win, st, phone| {
        let _ = (win, st, phone);
        more::code_closed();
    });
}

/// Now, in ms since 1970.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
