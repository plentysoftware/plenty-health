# Plenty Health: status

_Branch `rust`. Plenty Health 0.1.0 (beta), a new app in Rust on Plenty Core. Outline: `docs/outlines/20261217 Plenty Health Rust outline 1.0.0.md`. Design: `docs/handovers/20261214 Plenty Health design handover 1.0.0.md`._

## Where it's at (17 December 2026)

- Part A (laptop), pass 1: the outline, the handover and the pictures. **Done.**
- Pass 2: the engine (`crates/health`) with tests: records (with the new `reading` kind), days, units, food maths and search order, steps by priority, move minutes, streaks, MET energy, water, sleep and naps, fasting, cycle estimates, settings, the Health file and CSV, imports (weights CSV, openScale, Apple Health streamed). 69 tests. **Done.**
- Pass 3: Plenty Core on `health-core` (854ccef, worktree `~/plenty/plenty-core-health`): `plenty-shell::hconnect` with `PlentyHealthConnect` (Jetpack client 1.1.0) and `PlentyHealthRationale`, a tile that acts (`widget::TILE`), and the new crate `plenty-nutrition` (Australian food list reader, Open Food Facts with its cache). The engine now uses its `Nutrients`; the submodule follows `health-core`. **Done** (Check on GitHub).
- Pass 4 (started): `android/` (manifest with Health Connect's permissions, rationale activity and alias, three widgets, the Add water tile; `proguard-rules.pro`), `gradle.properties` (0.1.0, code 10), `release.yml` (signed APKs, tells `plenty-fdroid`). **Next:** `crates/logic` and `crates/app` (shape: Little Joey's `crates/logic` and `crates/app`), the widgets' layouts, then build.yml gains the app's jobs (copy Little Joey's), green Build.
- Pass 5: Plenty Connect, `health-connect`, draft PR plentysoftware/plenty-connect#6: `health` and `cycle` private-only, Health in the apps list, black-box `test/health.test.mjs`. **Done** (checks on GitHub).
- Part B (the Pixel) after pass 4.

## Rules for whoever carries on

- **Don't compile the app, Core or the server on the laptop at all** (not even `cargo check`; a server check heated the drive 11°C, 17 Dec). Push and read GitHub's results. Locally only `cargo test -p health` when it has few dependencies (it now pulls `plenty-nutrition`'s SQLite, so leave that to GitHub too).

## Decisions made for Declan

- 17 Dec: **Everything syncs by default (answer H1 "No").** The handover's "Health Connect data never leaves the phone" and "Keep cycle data on this phone only: on" are overridden: what a phone reads from Health Connect is kept as `reading` records in `health` and synced; `cycle.phone_only` starts **off**. The switch stays, still protected.
- 17 Dec: First open's promise changed to match (it no longer says "stay on this phone").
- 17 Dec: Open Food Facts is a switch under Privacy and security › Going online (answer 27), on to start, the same switch as Settings › Food.
- 17 Dec: Published to the Plenty Apps F-Droid repo (`plenty-fdroid`), like the family's other apps.

## Held

- The MET table (`crates/health/src/energy.rs`) is to be checked against the 2024 Compendium's published values before 1.0.0. Suggest: the next helper with the paper open checks each row.
- Samsung Health CSV and OpenNutriTracker imports: part B (the formats need real sample files). Suggest: build them from sample exports on the Pixel.

## Open questions (new; the build carries on with the suggestion)

1. The FSANZ food list is built in CI from FSANZ's files (pinned by SHA-256, never committed). Suggest yes.
2. Readings from another phone say where they came from ("from Garmin · on Declan's Pixel"). Suggest yes.
