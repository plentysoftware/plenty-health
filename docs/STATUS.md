# Plenty Health: status

_Branch `rust`. Plenty Health 0.1.0 (beta), a new app in Rust on Plenty Core. Outline: `docs/outlines/20261217 Plenty Health Rust outline 1.0.0.md`. Design: `docs/handovers/20261214 Plenty Health design handover 1.0.0.md`._

## Where it's at (17 December 2026)

- Part A (laptop), pass 1: the outline, the handover and the pictures. **Done.**
- Pass 2: the engine (`crates/health`) with tests: records (with the new `reading` kind), days, units, food maths and search order, steps by priority, move minutes, streaks, MET energy, water, sleep and naps, fasting, cycle estimates, settings, the Health file and CSV, imports (weights CSV, openScale, Apple Health streamed). 69 tests. **Done.**
- Pass 3 (next): Plenty Core's `hconnect` shell part and `plenty-nutrition` (`health-core`).
- Pass 4: the app, `android/`, build.yml and release.yml.
- Pass 5: Plenty Connect's `health` and `cycle` collections (`health-connect`, draft PR).
- Part B (the Pixel) after that.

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
