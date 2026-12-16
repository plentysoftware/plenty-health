# Plenty Health: status

_Branch `rust`. Plenty Health 0.1.0 (beta), a new app in Rust on Plenty Core. Outline: `docs/outlines/20261217 Plenty Health Rust outline 1.0.0.md`. Design: `docs/handovers/20261214 Plenty Health design handover 1.0.0.md`._

## Where it's at (17 December 2026)

- Part A (laptop), pass 1: the outline, the handover and the pictures. **Done.**
- Pass 2: the engine (`crates/health`) with tests: records (with the new `reading` kind), days, units, food maths and search order, steps by priority, move minutes, streaks, MET energy, water, sleep and naps, fasting, cycle estimates, settings, the Health file and CSV, imports (weights CSV, openScale, Apple Health streamed). 69 tests. **Done.**
- Pass 3: Plenty Core on `health-core` (854ccef, worktree `~/plenty/plenty-core-health`): `plenty-shell::hconnect` with `PlentyHealthConnect` (Jetpack client 1.1.0) and `PlentyHealthRationale`, a tile that acts (`widget::TILE`), and the new crate `plenty-nutrition` (Australian food list reader, Open Food Facts with its cache). The engine now uses its `Nutrients`; the submodule follows `health-core`. **Done** (Check on GitHub).
- Pass 4: `android/` (manifest with Health Connect's permissions, rationale activity and alias, three widgets and their layouts, the Add water tile, the reminders' receiver; `proguard-rules.pro`), `gradle.properties` (0.1.0, code 10), `release.yml` (signed APKs, tells `plenty-fdroid`). **The app half (16–17 Dec, second helper):**
  - `crates/logic` (`health-logic`): every screen as data (`view`: Today with up to three rings and the cards, Water, Food with its day, Add food, Food detail, Move, Sleep, Trends week, month grid and year, You, Weight history, Cycle with its month, Fasting, Edit Today, a record's own page, histories, drinks), the forms (`forms`: About you and Your goals for first open, Add weight, Log a workout, Log sleep, other water, a drink, Quick add, Make a food, Log a cycle day, a goal's number, meals, your own fasting plan, changing anything logged), Health Connect readings (`hc`: one `reading` record per kind, source and day, replaced on each read; heart rate as hourly averages; Health's own records never read back), the reminders' plan (`notes`, exact times through Plenty Core's `remind`), Plenty Connect's round (`sync`, `cycle` stays home while phone-only is on), Sync with another device (`devices`), Your data (`data`: the Health file, food CSV, Apple Health, openScale and weights), the widgets' words (`widgets`) and Health's own Settings pages (`pages`). Tests through a fake phone.
  - `crates/app`: one Slint piece draws every screen's items (`ui/health.slint`), the tabs Today · Food · Move · Sleep · Trends, pages, forms, first open (About you, Your goals), Settings and the bin, the ⋮ and + menus; `android.rs`: Health Connect reads (on open, Read now, every 30 minutes in the background), writes and deletes, Open Food Facts (with its phone-only cache), the Australian food list from the APK's assets, barcode by camera and by a photo through Android's photo picker (`files::Pick::Image`), the widgets and the tile (`widget_hook`), reminders' buttons (Add 250 mL, End fast, Taken), shortcuts (Add water, Log food, Scan a barcode, Start a fast while Fasting is on).
  - `build.yml`: Little Joey's app jobs (licences, the app's tests, clippy for Android, three debug APKs) and the Australian food list step.
- **Build green (17 Dec): run 49824581065 on `rust` 9c8f861, with the three debug APKs** (artifact `plenty-health-debug`). The app half's first Builds needed only small fixes: clippy in `crates/logic` (6a057ae), the food search and barcode lookups keeping their own copy of what was asked, and `content-width` for the chip row (ffba704), the phone's zone through plenty-sync's `Zone` (4a4a823), Edit Today's draft type (9c8f861). Every feature as written; no cuts. The food list step was also checked on the laptop: the pinned file's SHA-256 matches, 1,588 foods.
- Pass 5: Plenty Connect, `health-connect`, draft PR plentysoftware/plenty-connect#6: `health` and `cycle` private-only, Health in the apps list, black-box `test/health.test.mjs`. **Done** (checks on GitHub).
- Part B (the Pixel) after pass 4.
- **Plenty Software row (17 Dec):** Settings › Help's Plenty Software row opens plentysoftware.org (it only logged "not here yet"); `rust` 9bc8c56, Build 49861722111 green. Core's `housekeeping-core` makes it work without the case (`Tapped::Open`); add `Tapped::Open(url) => phone.open_link(&url)` when this app takes that Core.

## Rules for whoever carries on

- **Don't compile the app, Core or the server on the laptop at all** (not even `cargo check`; a server check heated the drive 11°C, 17 Dec). Push and read GitHub's results. Locally only `cargo test -p health` when it has few dependencies (it now pulls `plenty-nutrition`'s SQLite, so leave that to GitHub too).

## Decisions made for Declan

- **Records made before joining Plenty Connect take this phone's ids (17 Dec):** on joining, before the first push, what's on the server comes down first, then every record this phone made before joining moves to its new id: `h<8 hex>.…` records (this phone's or a paired phone's) become `<device prefix><old id>`, and the person's records (`p<8 hex>.you`, goals, favourites, cycle days, cycle settings) become the person's (`per_….you`), in both collections (`health`, `cycle`); references between records follow (anywhere in a record, whole values or keys). It runs once per server (the prefix it ran for is kept in the ledger) and only for records the server has never had (rev 0), so anything already sent keeps its id. A copy a paired phone sent across (Sync with another device) goes onto the record that phone already sent under its own prefix, this phone's fields on top, not beside it. Written in the app's logic (`crates/logic/src/rekey.rs`, the same file in every new app) rather than in Plenty Core for now: each app pins Core on its own branch, so a Core helper would have meant seven Core branches and pins moved before any app could use it; Core's STATUS says it moves into Plenty Core next. Test: `sync::tests::records_made_before_joining_*`.
- **Health Connect copies made before joining (17 Dec, held for 0.1.1):** Health writes its own records to Health Connect with Health's id as the client id; a record made before joining and edited after it gets a second copy there, as its id changed. Rare (a workout or weight edited after joining); suggested: keep the old id as the client id when one is known.
- 17 Dec: **Everything syncs by default (answer H1 "No").** The handover's "Health Connect data never leaves the phone" and "Keep cycle data on this phone only: on" are overridden: what a phone reads from Health Connect is kept as `reading` records in `health` and synced; `cycle.phone_only` starts **off**. The switch stays, still protected.
- 17 Dec: First open's promise changed to match (it no longer says "stay on this phone").
- 17 Dec: Open Food Facts is a switch under Privacy and security › Going online (answer 27), on to start, the same switch as Settings › Food.
- 17 Dec: Published to the Plenty Apps F-Droid repo (`plenty-fdroid`), like the family's other apps.

- 17 Dec: Cycle reminders' title is only "Health reminder" with no cycle words at all (Plenty Core's notifications have no separate lock-screen version yet; handover §8.12 wants cycle words hidden on the lock screen). Suggest a `public` text in Core's `notify`/`remind` later; then the words can show when unlocked.
- 17 Dec: The energy unit is read from the shared setting `plenty_format_energy` ("cal" for Cal); Plenty Core's Format page has no Energy row yet (outline §6.4), so everyone sees kJ until Core adds it.
- 17 Dec: Health Connect is read again from the day before the last read (whole days, records replaced) instead of with a changes token: Core's `hconnect` has no changes token yet. Same result, a little more reading.
- 17 Dec: Goals travel to the person's other phones in their Goals record; other Health settings stay per phone for 0.1.0.
- 17 Dec: "Where sleep comes from" and the other source priorities: each tap moves the next source to the top (no drag list yet).
- 17 Dec: Edit Today moves cards with Move earlier / Move later buttons (the handover's screen-reader actions), no hold-and-drag yet.
- 17 Dec: Times in forms step by 5 minutes and by the hour (−1 h, −5 min, +5 min, +1 h) with Today, Yesterday or 2 days ago.

## Held

- The MET table (`crates/health/src/energy.rs`) is to be checked against the 2024 Compendium's published values before 1.0.0. Suggest: the next helper with the paper open checks each row.
- Make a cycle report (PDF): says "comes in the next version" for now. Suggest building it in part B with plenty-pdf.
- Rings are drawn as filled arcs (Slint paths); check sizes on the Pixel.
- Step counter on the phone (Android 8 to 13, `move.phone_steps`): the switch is there, the counting isn't (outline §6.5 held to part B).
- Samsung Health CSV and OpenNutriTracker imports: part B (the formats need real sample files). Suggest: build them from sample exports on the Pixel.

## Open questions (new; the build carries on with the suggestion)

1. The FSANZ food list is built in CI from FSANZ's files (pinned by SHA-256, never committed). Suggest yes. **Built:** FSANZ's terms are Creative Commons Attribution 4.0 ("© Food Standards Australia New Zealand", foodstandards.gov.au/legal-policies/copyright); the file is "AFCD Release 3 - Nutrient profiles.xlsx" from foodstandards.gov.au/sites/default/files/2025-12/ (SHA-256 in `tools/afcd.sha256`); `tools/afcd.py` (Python standard library only) makes `assets/afcd.sqlite` (1,588 foods, 213 drinks per 100 mL) in Build and Release. Never committed.
2. Readings from another phone say where they came from ("from Garmin · on Declan's Pixel"). Suggest yes. **Built** (`view::from_words`, tested).
