20261217 · Plenty Health Rust outline · 1.0.0

# Plenty Health 0.1.0 in Rust: the outline

**For:** Declan, and the next helper. **From:** the Health helper, 17 December 2026, after reading the design handover 1.0.0 (all of it) and its pictures, the family review answers (14 Dec), the new apps and privacy answers 1.2.0 (16 Dec) and the rebuild playbook 1.0.0. **Builds:** Plenty Health 0.1.0 (beta), a new app on Plenty Core. Every answer already given is reused; truly new questions are in §11 and don't stop the build.

## 1. What changes from the handover (answers already given)

| Handover said | Now | Why |
|---|---|---|
| §12.1 approval 1: Google's Jetpack Health Connect client for Android 9 to 13 | **Yes.** A new shell part `hconnect` in Plenty Core: Android 14+ through the framework's `HealthConnectManager`, 9 to 13 through `androidx.health.connect:connect-client` | Answer 1 (A1) |
| §12.1 approval 2: `health` and `cycle` collections on Plenty Connect, private-only | **Yes**, both private-only (on `health-connect`, a draft PR on the Rust server) | Answer 1 and the handover's own recommendation |
| Health Connect data stays on each phone (§8.13, §9.4, 15 Q2) | **Everything syncs by default.** What a phone reads from Health Connect is kept as records in `health` (one record per kind, source app, phone and day, hourly values inside) and goes to Plenty Connect and its backup like everything else. A second phone shows what the first phone read; source priority (§8.4) stops anything counting twice | Answer 6 (H1: "No: sync everything by default") |
| "Keep cycle data on this phone only": **on** by default; cycle never in the server backup | **Off** by default: cycle data syncs and is in the Plenty Connect backup. The switch stays for anyone who wants it on (it's still protected: an import can only turn it on) | Answer 6 |
| First open's promise: "stay on this phone" | "…stay yours. Health reads your watch through Health Connect only if you allow it; with Plenty Connect they're sent encrypted to your household's own server, private to you. No ads, no tracking, no account." | Answer 6 (the old words would no longer be true) |
| Open Food Facts switch | Under Privacy and security › **Going online** (one switch per outside service), the same switch as Settings › Food › Open Food Facts; on to start | Answer 27, answer 14 (P4) |
| Energy kJ or Cal | Plenty Core's **Format** (Energy: kJ / Cal), never Health's own | Answer 50 and the handover §12.1 item 4 |
| Notifications | All eight kinds can be turned off; none forced | Answer 26 |
| Hide from screenshots | On from the start | Answer 23 |
| Privacy pieces | Only those that fit: App lock, Hide from screenshots, Going online (Open Food Facts), What leaves this phone, Our promise, and Cycle's own lock. No link cleaner, no scam checks | Answer 11 (P1) |
| Plenty Connect's web page | Health shows only that its data is there (counts, last sync, backup) with **Download**. Nothing is shared with family or publicly, so nothing else shows | Answer 2 (revised 16 Dec) |
| Delete | Straight to the bin with Undo, no question; "Delete all cycle data" keeps its question (it can't come back once the bin is emptied) | Answer 36 |
| Pictures | Only through Android's photo picker (Core's `files::Pick::Image`): "Read a barcode from a photo" on the barcode screen | Family rule, 16 Dec |

## 2. Takeover

None: a new app. App ID `org.plentysoftware.health` (debug `org.plentysoftware.health.debug`), app key `health`, version **0.1.0**, version code 10 (× 10 + 1/2/3 per processor), the family's release key, published to the **Plenty Apps F-Droid repo** (`plentysoftware/plenty-fdroid`) like the other family apps.

## 3. The repo

`plentysoftware/plenty-health` (public, GPL-3.0), branch `rust`, the Little Joey shape:

- `crates/health`: **the engine**, plain Rust, no screens (§5), every rule in handover §8 with tests.
- `crates/logic`: the app logic through a `Phone` trait, testable on a computer: what each screen shows, saving with Undo and the bin, Health Connect rounds, notifications, the Settings pages as data.
- `crates/app`: the screens (Slint through `plenty-ui` only) and the shell hooks; its own workspace (Slint's screen-reader branch).
- `android/`: the manifest (`org.plentysoftware.shell.PlentyActivity`, Health Connect's rationale activity and alias, the three widgets, the Add water tile), `proguard-rules.pro` (keeps `org.plentysoftware.shell.**` and `org.plentysoftware.health.**`, `-dontwarn androidx.activity.result.contract.ActivityResultContract`).
- `plenty-core` as a submodule on `health-core` until Plenty Core is released.
- `.github/workflows/build.yml` (engine and logic tests, licences, three debug APKs) and `release.yml` (signed APKs, GitHub release, tells `plenty-fdroid`).

## 4. The screens (handover §5)

1. First open (Core `FirstOpen`, whole-colour logo; Use Plenty Connect? with Health's three lines), **About you** (step 1 of 2), **Your goals** (step 2 of 2).
2. **Today**: up to three rings, the cards (Water, Food, Sleep, Weight, Resting heart rate, Cycle, Fasting, Workouts, Caffeine, Blood oxygen, Blood pressure), Edit Today, the + menu.
3. **Food** (day, summary, meals), **Add food** (Recent, Favourites, My foods, Meals; Australian food list; Open Food Facts while on), **Food detail**, Make a food, Quick add energy, saved meals, barcode (Core's live scan, and a photo through the photo picker).
4. **Water**, **Move**, **Log a workout**, a workout's own page, **Sleep**, Log sleep, **Trends** (Week, Month grid, Year), **You**, Weight history, Add weight.
5. **Cycle**, **Log a cycle day**, **Fasting** with its first-time note.
6. Settings in the family order (handover §7.1): Plenty Connect, Other ways to sync, Your data, Backups, Recycle bin; Your health (You, Goals, Today); Tracking (Food, Water, Move and workouts, Sleep, Cycle); Watches (Watches and Health Connect); Notifications; Permissions; Make it yours, Accessibility, Language and region, Format; Privacy and security; Help, Send feedback, About, Plenty Software.
7. Widgets (Today, Water, Steps), the Add water tile, four shortcuts (Add water, Log food, Scan a barcode, Start a fast).

## 5. The engine (`crates/health`), with tests

- **Records** (§9.2, §9.3): `health` kinds `you`, `goals`, `food`, `meal`, `entry`, `drink`, `water`, `workout`, `weight`, `sleep`, `fast`, `favourite`, plus **`reading`** (new, answer 6: what a phone read from Health Connect, per kind, source, phone and day); `cycle` kinds `day` and `cyclesettings`. Unknown fields kept; `null` clears; whole numbers only.
- **Days** (§8.1): Day starts at, in the phone's zone (`jiff`); sleep on the day it ends, fasts on the day they start.
- **Units** (§8.2): kJ ↔ Cal, nutrient rounding, sodium mg; through Format for the words.
- **Food** (§8.3): per 100 g maths, servings, entry copies, search order and de-duplication by barcode, "–" for missing.
- **Steps** (§8.4): per hour from the highest-priority source, never added; distance from steps (height × 0.415), marked estimate.
- **Move minutes** (§8.5), **streaks and the month grid** (§8.6), **MET energy** (§8.7, the 2024 Compendium table), **water and caffeine** (§8.8), **sleep main and naps** (§8.9), **fasting** (§8.10), **cycle estimates** (§8.11: starts, means of the last six, fertile days, peak test, pause, irregular ranges, never "safe days").
- **Settings** (§7): every key, its default, phone-only and protected keys.
- **Health file** (`.plentyhealth`, zip of JSON with `manifest.json`, `format: 1`), CSV with the formula guard, and the five imports (Apple Health streamed, openScale, OpenNutriTracker, Samsung Health, plain weights).
- **Words** (`words/en.json`), Australian English.

## 6. Plenty Core pieces (branch `health-core`, worktree `~/plenty/plenty-core-health`, from 0.28.0)

1. **`plenty-shell::hconnect`** (new shell part, answer 1): availability (missing, needs install, ready), permissions per kind (read and write, background, history), read by kind and time with a changes token, write and delete Health's own records by client id, aggregate steps. Java `PlentyHealthConnect` picks the framework on 14+ and Jetpack on 9 to 13. The rationale activity and the 14+ alias. Kinds as handover §12.1.
2. **`plenty-nutrition`** (new crate, shared; Recipes later): nutrient types, per-amount maths, the Australian food list reader (a bundled SQLite file, word search), the Open Food Facts client (Core's network piece, the agreed User-Agent, product and search only) and its phone-only cache.
3. Charts: the existing `chart` (bars, lines, meters) and `calendar` (month grid) pieces are reused; Health's rings are drawn from `chart::meter`. A shared `RingStack` and `StageBar` only if the Pixel check shows they're needed.
4. Format: Energy (kJ / Cal) if missing.
5. **Step counter** (Android 8 to 13 without a watch): `TYPE_STEP_COUNTER` through the `ndk`, hourly deltas. Held to part B if part A runs out of room (Android 14+ counts steps through Health Connect).

Module names checked against `main` and the open branches (talk-core, bookmarks-core, refuel-core, codes-core): `hconnect` and `plenty-nutrition` are free.

## 7. Plenty Connect (branch `health-connect`, draft PR, Rust `server/`)

`health` and `cycle` in the fixed list, both private-only; Health in the apps list (both collections under one switch, "Cycle (if the person syncs it)"); both in Download data; nothing on the web page beyond the row; black-box tests (household or shared writes refused; old apps unaffected), run on GitHub only.

## 8. Order of work (part A, laptop only)

1. This outline. 2. The engine with tests. 3. Core: `hconnect` and `plenty-nutrition`. 4. The app: screens, Settings pages, widgets, tile, shortcuts, `android/`, build.yml and release.yml, green Build. 5. Plenty Connect's pieces.
Part B (the Pixel): every screen, Health Connect with its toolbox's test data, screenshots, STATUS, the release note, the card and the log. The main session releases Plenty Core, Plenty Connect and Health.

## 9. Licences and data

FSANZ Australian Food Composition Database Release 3 (credited; the bundled list stays under FSANZ's licence), Open Food Facts (ODbL; attribution on Food detail and in About), the 2024 Adult Compendium of Physical Activities (MET values, cited). Crates as handover §11; `deny.toml` checks them.

## 10. Checks

Engine unit tests (handover §14's list), logic tests through the fake phone, `cargo deny`, the debug APKs on GitHub. Nothing heavier on the laptop.

## 11. New questions (the build carries on with the suggestion)

1. **The FSANZ list in the APK.** FSANZ's Excel files are fetched and turned into the bundled SQLite in CI (pinned by SHA-256, never committed), as the text reader's models are. *Suggest yes.* Until it's wired, Add food shows Recent, your own foods and Open Food Facts; nothing is typed in by hand.
2. **Health Connect readings on a phone that didn't read them** (answer 6): shown with "from Garmin · on Declan's Pixel" so it's clear where they came from. *Suggest yes.*
