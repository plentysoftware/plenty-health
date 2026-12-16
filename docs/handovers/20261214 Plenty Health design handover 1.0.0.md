20261214 · Plenty Health design handover · 1.0.0

# Plenty Health: design handover

**For:** Claude Code, building Plenty Health in Rust on Plenty Core. **From:** the Plenty Health design chat, 14 December 2026, after reading the Plenty Software Standard 3.2.0, the app layout sheet 2.2.0, the new-app starter 3.2.0, OpenNutriTracker's code, and the public pages for Chompass, HydroTracker, Gadgetbridge, Feeel, Google Health, Samsung Health, Flo and the Clearblue cycle tracker. **Replaces:** nothing (new app).

## Contents

1. Read this first
2. Decisions Declan made
3. The app: what stays the same
4. Today's app against the Standard (new app: skipped)
5. The screens
6. New in this release
7. Settings
8. Rules the engine must keep
9. Data
10. Inventory
11. Crates (and the shell)
12. For Plenty Core and Plenty Connect
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

- **The job:** build Plenty Health 0.1.0 (beta), a new app. It tracks steps and move goals, water, food, workouts, sleep, weight, fasting and (when turned on) the menstrual cycle, in one private app that looks like every other Plenty app. It reads watch data from Health Connect (Garmin, Samsung, Pixel Watch and Fitbit, G-Shock through CASIO WATCHES, and anything Gadgetbridge supports), and syncs privately through Plenty Connect.
- **It records and shows. It never gives medical, diet or fitness advice.** Goals are numbers the person types. Estimates (cycle dates, energy from workouts, distance from steps) are labelled as estimates. Links go to official Australian sources.
- **Health data is private:** both of its collections are private-only on Plenty Connect. Cycle data stays on the phone by default.
- **Don't change:** anything a person sees in the pictures and in §5, the Settings order (§7), the fixed words (Standard §7), the colours and logo (§3). A new screen, a changed screen or a new setting goes back to a design chat (write it in `docs/STATUS.md` under Open questions).
- **Where to ask:** `docs/STATUS.md` › Open questions, then the wrap-up to Declan. §15 lists what is still open, with my recommendation for each.
- **Before building:** two Standard changes need Declan's yes (§12.1): Google's Jetpack Health Connect library in the shell for Android 9 to 13, and the `health` and `cycle` collections on Plenty Connect.

## 2. Decisions Declan made

| Decision | Why (14 December 2026) |
|---|---|
| A health and wellbeing app: steps, move goals, water, food, exercise and sleep, kept simple, consistent with the family, with the everyday features people actually use | Declan's brief |
| Ideas from Chompass, OpenNutriTracker, HydroTracker, Gadgetbridge, Feeel, Google, Samsung and Apple (ideas only; no code copied) | Declan's brief |
| Watch data comes through **Health Connect** (Garmin, Samsung, Pixel Watch and Fitbit, G-Shock through CASIO WATCHES, Gadgetbridge devices) | No watch maker lets a small app read its watch directly |
| **Apple Watch:** no live data on Android. "Bring in an Apple Health export" under Your data; live Apple data waits for the iPhone version (after 1.0.0, Declan's go) | An Apple Watch only pairs with an iPhone |
| **Get as much as possible:** Health Connect on Android 9 to 13 as well as 14 and newer (Jetpack library in the shell, Standard §4.3 change). The app itself runs on Android 8; on 8 it works without watch data | Declan: "do what we can to get as much as possible" |
| Bottom bar **Today / Food / Move / Sleep / Trends**; water and weight live on Today | Declan accepted all recommendations |
| No GPS workout recording, no guided home workouts, no phone-on-the-bed sleep tracking in 0.1.0 | Accepted recommendations; keeps it simple |
| Blood pressure, blood glucose and blood oxygen are shown read-only when Health Connect has them; not logged in Health | Accepted recommendation |
| Food from a built-in **Australian food list (FSANZ AFCD)** plus **Open Food Facts** online (its own switch under Going online) | Accepted recommendation |
| Energy in **kJ by default**, Cal as a Format choice | Australian labels use kJ |
| Plenty Connect: a private-only `health` collection, never shared with the household | Accepted recommendation |
| First open: **About you** (step 1 of 2) then **Your goals** (step 2 of 2); every question can be skipped. Name comes from Plenty Connect when joined | Declan |
| About you asks **sex** and **gender**, each with the usual choices, **Write your own** and **Skip**; also birthday, height, weight and "Track your cycle" (off) | Declan: "all the default options plus a customise option" |
| The privacy note on About you and You: stays on this phone; with Plenty Connect it's sent encrypted to the household's own server and kept private to the person | Declan |
| Goals have plain defaults the person can change; Health never works a goal out for them (no "suggested kJ" calculator) | Accepted recommendation |
| **Day starts at** (for people who work nights) | Declan: yes |
| **Fasting timer**, off by default, with a one-time note before it's turned on | Declan: yes |
| **More nutrients** (calcium, iron, potassium, magnesium, vitamin D, B12): there, off by default | Declan: yes, off by default |
| **Month calendar** in Trends, coloured by how much of a goal each day reached | Declan: yes |
| **Naps count towards sleep:** on by default, can be turned off in Settings › Sleep | Declan |
| **Cycle tracking:** a feature, off by default, turned on in Settings › Cycle or on About you. Ideas from Flo and the Clearblue tracker (Clearblue "probably the best") | Declan |
| Cycle lives on **Today** (a card that opens the Cycle screen), not a tab | Declan; the bar already has five tabs |
| "Keep cycle data on this phone only" **on** by default; the person can switch it off to sync it | My recommendation; Declan left it with me ("whatever you reckon") |
| Today is customisable: pick up to three rings, turn cards on and off, Large or Small, hold and drag to reorder | Declan asked for more detail and customisation; ideas from Google Health, Samsung Health and Gadgetbridge |
| A card the person removes stays removed, and Today only offers cards for data the person has | Samsung's reviewed failings |
| Logo: **Joy on the rising steps inside a three-quarter progress ring**, off-white on the green | Declan picked Joy and Rising steps, then this combination, with more room under the legs |
| Colours: **app colour #0F7A6C (green-teal), accent #FF8A65 (coral)**, logo mark off-white #F3F6F4 | Declan: "stick with the green and the white, or the green and the off-white"; accent "whatever you reckon" |

## 3. The app: what stays the same

| | |
|---|---|
| Name | Plenty Health |
| Home-screen name | Health |
| App ID | `org.plentysoftware.health` (debug builds `org.plentysoftware.health.debug`) |
| Repo | `plentysoftware/plenty-health` (already created) |
| Signing | The family's one release key (`PLENTY_KEYSTORE_B64`, `PLENTY_KEYSTORE_PASSWORD`, `PLENTY_KEY_ALIAS`) |
| First version | 0.1.0 (beta) |
| Android | 8.0 or newer; Health Connect needs 9 or newer |
| App colour | `#0F7A6C`. White text on it is 5.2:1; the off-white mark is above 4.5:1 |
| Accent | `#FF8A65`. Text on it uses Plenty Core's dark text; as text on the dark card it is about 7.8:1. Plenty Core picks a darker tint for text in the Light theme |
| Neighbours checked (Standard §3) | Phone `#0E4A4A` is much darker; Plants `#2D6A45`, Maps `#37653F` and Recipes `#2E4A2A` are green rather than teal and darker. Easy to tell apart on a home screen |
| Icon | `Plenty Health.svg`: the three rising steps (the two lower ones at 60% and 80% strength), a person with arms up standing just above the top step, inside a progress ring that stops at three-quarters, off-white `#F3F6F4` on `#0F7A6C`, the family's rounded shape. Themed icon: the same mark in one colour |
| Bottom bar | Today / Food / Move / Sleep / Trends |
| Own Settings sections | Your health · Tracking · Watches (labels, as §7.1) |
| Collections | `health` (private-only), `cycle` (private-only) |
| Backups row | Yes |
| Built on | Plenty Core (pin the newest at build time, raised by the pieces in §12) |

## 4. Today's app against the Standard

New app: skipped.

## 5. The screens

Every screen follows the layout sheet. Pictures are in `Designs/` (names in §16). The mock-ups use stand-in numbers. Rings and charts in the pictures use stand-in colours; build them from `plenty-ui`'s chart palette in this order: steps, move, water, sleep, weight, energy, cycle. "Accent" means `#FF8A65` through `Theme`.

### 5.1 First open (`First open`)

One screen: the icon (104 dp), **Plenty Health**, then *"Your steps, water, food, workouts and sleep stay on this phone. Health reads your watch through Health Connect only if you allow it. No ads, no tracking, no account."* Buttons: **Start fresh** (main), **Bring in a backup**, **Join Plenty Connect** (with the one-colour Plenty Connect logo), link **Read the privacy policy**. When another Plenty app on the phone has joined, `FirstOpen` shows **Use Plenty Connect?** instead, listing what Health syncs: "Food, water and workouts · Weight, sleep and fasts · Goals and settings" (cycle only if the person later turns cycle syncing on).

### 5.2 About you, step 1 of 2 (`First open - About you`)

"Step 1 of 2" · **About you** · *"Health uses these to work out distance from your steps and energy from workouts. Every question can be skipped, and you can change any of it later."*
- **Your name** (filled from Plenty Connect, with "From Plenty Connect" under it).
- **Birthday** · **Height** · **Weight** (units from Format).
- **Sex:** Female · Male · Intersex · Write your own · Skip.
- **Gender:** Woman · Man · Non-binary · Write your own · Skip.
- Card: **Track your cycle** · *"Periods, symptoms and estimates. You can turn this on later."* · switch, off.
- Privacy card (lock icon): *"Everything here stays on this phone. If you use Plenty Connect, it's sent encrypted to your household's own server and kept private to you: nobody else in the household can see it. Nothing goes anywhere else."*
- Pinned at the bottom: **Skip** (outlined) and **Next** (main).

"Write your own" opens a one-line `TextBox` dialog (**Save**, Cancel). Sex and gender are kept only on the phone and in the person's private records. They are never used to work anything out, and they are never sent to Health Connect.

### 5.3 Your goals, step 2 of 2 (not drawn; build from the Goals page)

"Step 2 of 2" · **Your goals** · *"Change any of these now or later in Settings › Goals."* Rows as Settings › Goals' "Every day" group (§7.3) with their defaults, plus the ⓘ line *"Health doesn't work out goals for you. Read Australia's movement and eating guidelines"* (link to health.gov.au's physical activity and exercise guidelines). Pinned **Done**. Skippable (defaults stay).

### 5.4 Today (`Today`)

Top bar: title **Today**, line under it "Monday 14 December". Icons: **You** (the person's initial in an off-white circle, app's own icon), ⋮, cog.
- **Rings card:** up to three rings (default Steps, Move minutes, Water), each with a legend row "Steps 6,240 / 8,000", "Move 22 / 30 min", "Water 1.4 / 2.5 L". It speaks all three.
- **Water card:** "Water · 1,400 of 2,500 mL", buttons **+ 250 mL**, **+ 600 mL**, **+ Other** (the person's first two drinks, then Other). Tap the card for the Water screen.
- **Food card:** "Food · 5,320 of 8,700 kJ", progress bar, "3,380 kJ left · Protein 62 g · Carbs 141 g · Fat 38 g". Opens the Food tab.
- **Sleep card:** "Last night 7 h 12 min · 10:48 pm – 6:00 am · from Garmin". Opens the Sleep tab.
- **Weight card:** "82.4 kg · Down 0.6 kg this week" · **Add**.
- **Resting heart rate card:** "Resting heart rate 58 · beats a minute · from Garmin" (only with data).
- **Cycle card** (only while Cycle is on and "Show on Today" is on): "Cycle day 12 · Next period in about 17 days" · **Log**. The card opens the Cycle screen.
- **Fasting card** (only while Fasting is on): "Fasting 12:40 · 3 h 20 min to go · 16:8". Opens Fasting.
- Other cards the person can add (Edit Today): Workouts, Caffeine, Blood oxygen, Blood pressure (from Health Connect only).
- At the foot: **Edit Today** (tonal button with pencil).
- **+** (accent) opens a ⋮-style `PlentyMenu`: Food · Water · Workout · Weight · Sleep · Cycle day (when on) · Start a fast (when on).
- Empty Today (first day, no data): rings at zero; cards still show with their add buttons; no sad faces.

### 5.5 Edit Today (`Edit Today`; also Settings › Your health › Today)

Back · **Edit Today**. Label **"Rings at the top · up to three"**: chips Steps ✓, Move minutes ✓, Water ✓, Energy, Sleep, Active energy (a fourth tap says "Up to three rings. Turn one off first."). Label **"Cards · hold and drag to move"**: rows with a drag handle, name, size (**Large** / **Small**, tap to switch) and switch: Water, Food, Sleep, Weight, Resting heart rate, Workouts, Caffeine, Blood oxygen, Blood pressure, Cycle ("Only while Cycle is on"), Fasting ("Only while Fasting is on"). Cards for data the person doesn't have are greyed with "No data yet". Line: *"Tap a size to switch Large and Small. Screen readers get Move earlier and Move later."* Pinned **Save**. Leaving with changes asks "Save your changes?".

### 5.6 Water (`Water`)

Back · **Water** · ⋮ (Edit drinks, Reminders). Ring "1,400 of 2,500 mL", "1,100 mL to go", "Caffeine today 125 mg", "3 days in a row". Label **"Your drinks · tap to add"**: up to four drink buttons (Glass 250 mL, Bottle 600 mL, Coffee 200 mL, Tea 350 mL by default; the person edits names, amounts and caffeine). Card **Today** lists each drink with time, name, amount and caffeine ("9:30 am · Coffee · 80 mg caffeine · 200 mL"). Tap a row to change it; long-press selects; delete goes to the bin with Undo. Card **Reminders** · *"Every 2 hours, 8:00 am – 8:00 pm. Not while you're asleep, and they stop once you reach your goal."* **+** adds another drink (amount and kind).

### 5.7 Food (`Food`)

Title **Food**, line "Monday 14 December" (tap it for a `DatePicker` to see another day; "Today" chip-style link back). Icons: barcode (scan), ⋮ (Copy yesterday's meals, Quick add energy, My foods and meals), cog. Search bar **Search foods** (opens Add food).
- Summary card: big "3,380 kJ left", "5,320 eaten · 8,700 goal", bar, then Protein, Carbs and Fat each with "62 / 110 g" and a bar. More nutrients the person has turned on appear under them.
- Meal cards: **Breakfast**, **Lunch**, **Dinner**, **Snacks** (names and number set in Settings › Food › Meals), each with its total and rows "Weet-Bix with milk · 2 biscuits, 200 mL milk · 1,050". An empty meal shows **Add dinner**. Long-press selects (Move to another meal, Copy to another day, Delete).
- **+** adds food to the meal that fits the time of day.
- When fasting is on, the ⋮ also has **Fasting**.

### 5.8 Add food (`Add food`)

Back · **Add to lunch** · barcode icon. Search bar **Search foods**. Chips: **Recent** (chosen) · Favourites · My foods · Meals. Results in three labelled groups: **Recent**, **Australian food list**, **Open Food Facts · online** (only while that switch is on and the phone is online). Each row: name (★ for favourites), serving, kJ, and a round **+** (outlined accent) that adds one serving straight away with "Added to lunch · Undo". Tapping a row opens Food detail. Pinned **Quick add energy** (a form: name optional, kJ, optional protein, carbs, fat; **Save**). No result: *"Nothing found for "…". Make your own food"* with **Make a food** (form: name, brand, serving size, nutrients per 100 g or per serving, barcode; **Save**).

### 5.9 Food detail (`Food detail`)

Back · title is the food's name, line under it "Sanitarium · from Open Food Facts" (or "Australian food list" or "Your food") · ★ favourite · ⋮ (Edit, Share, Report on Open Food Facts). Amount card: **−** · "2 / biscuits · 30 g" · **+**, unit chips **biscuits** · **grams** · **serves**. Rows **Meal** (Breakfast) and **Time** (7:05 am). **Nutrition information** table with two columns, the amount and "per 100 g", in Australian label order: Energy, Protein, Fat total, – saturated, Carbohydrate, – sugars, Dietary fibre, Sodium (then any more nutrients turned on). Line: *"In the order Australian labels use. Something wrong? Fix it on Open Food Facts"* (link only for Open Food Facts foods). Pinned **Add to breakfast** (or **Save** when editing a logged entry).

### 5.10 Barcode scanning (not drawn; the shared camera preview)

Plenty Core's shared camera preview with live scanning. Found → Food detail. Not found → *"We couldn't find that barcode. Make it your own food and Health will know it next time."* · **Make a food** (barcode filled in) · Cancel. Offline → *"You're offline. Make it your own food, or try again when you're back online."*

### 5.11 Move (`Move`)

Title **Move**, line date. Icons ⋮ (Log a workout, Workouts history), cog. Card: steps ring with figure, "6,240 · of 8,000 steps · 5 days in a row". Three number cards: "4.6 km Distance", "22 min Move minutes", "6 Floors" (`NumbersRow`). Card **Steps through the day**: hourly bars (6am … 12pm labels), spoken summary. Card **Workouts**: rows "Walk · 6:40 am · 32 min · 3.1 km · Garmin", "Strength · Yesterday · 40 min · You". Card **Heart rate 64 · Resting 58 · from Garmin** (only with data). **+** = Log a workout.

### 5.12 Log a workout (`Log a workout`)

Back · **Log a workout**. Type tiles (4 across): Walk, Run, Cycle, Swim, Strength, Yoga, Pilates, Other (Other asks for a name). Rows: **Started** (Today, 6:40 am), **How long** (32 min), **Distance** (3.1 km; hidden for Strength, Yoga, Pilates), **Energy used** (590 kJ, *"Optional. Leave blank if you don't know"*; when blank, Health estimates it as §8.7 and marks it "estimate"). **How hard was it?** `Segmented`-style choice Easy · **Moderate** · Hard, with *"Moderate and hard count towards your move minutes."* Rows **Notes**, **Also save to Health Connect** (switch, on when write is allowed). Pinned **Save**. A workout's own screen (tap a workout) shows the same fields read-only with ⋮ Edit · Delete; workouts from a watch show "From Garmin" and can only be hidden here (with a note that they live in Garmin Connect).

### 5.13 Sleep (`Sleep`)

Title **Sleep**, line "Last night". Icons ⋮ (Log sleep, Sleep history), cog. Card: "7 h 12 min", "Asleep 10:48 pm · woke 6:00 am · goal 8 h · from Garmin", stage bar (Deep, Light, REM, Awake, each with time; only when the source records stages). Card **This week · Average 7 h 13 min**: bars with a dashed goal line. Naps appear as their own rows under last night ("Nap 2:10 pm · 35 min") when naps count. Card **Bedtime reminder · 10:15 pm, every night** with switch. Card for people without a watch: *"No watch? Log when you went to bed and woke up with +"* (hidden once any sleep exists). **+** = Log sleep (form: went to bed, woke up, "Was it a nap?" switch; **Save**).

### 5.14 Trends (`Trends`, `Trends - month`)

Title **Trends**, line the range ("8 – 14 December"), chips **Week** · Month · Year in the top bar. Week: cards Steps ("Average 7,420 a day", bars with goal line), Weight (line, "Down 0.6 kg", 7-day average), Water, Sleep, then Energy, Move minutes, Fasting and Cycle when they have data. Month: card **Goal reached each day** with a picker button "Steps ⏷" (Steps, Move minutes, Water, Sleep, Energy) and the month grid (Monday first, from Format): reached = filled with ✓, over half = medium, under half = light, today ringed; legend "Reached · Over half · Under half". Number cards "8 of 14 days reached", "5 days longest run · best 11". Year: monthly averages as bars. Every chart speaks its values. Tap a day in the month grid to see that day's Today.

### 5.15 You (`You`)

Back · **You** · ⋮. Card: initial in an app-colour circle, name, "Plenty Family · as Declan" (or nothing when not joined). Groups: **Details** (Name "From Plenty Connect", Birthday, Sex, Gender, Height), **Body** (Weight "Today, from your scale entry", Body fat "From Garmin", Waist), **Worked out for you** (Step length "From height", Resting heart rate "From Garmin"). The privacy card from §5.2 at the foot. Weight opens Weight history (list and line chart, **+** Add weight form: weight, date and time, note; **Save**).

### 5.16 Cycle (`Cycle`)

Back · **Cycle**, line date · calendar icon (jumps to the month view of past cycles) · ⋮ (Settings › Cycle, Make a cycle report). Card: ring "Day 12 of about 28"; "Next period · In about 17 days · Around 31 December"; "Fertile days · About 11 – 16 December" (only when "Show fertile days" is on). Month card with ‹ › and the grid: period days filled, expected days dashed, fertile days tinted, today ringed; legend **Period · Expected · Fertile (estimate)**. Card **Your last 6 cycles** (bars, "Average 28 days · period 5"). ⓘ card: *"Dates are estimates from what you've logged. Don't use them as contraception."* **+** = Log today. With fewer than one logged period: *"Log your last period to see estimates."* · **Log a period**. While estimates are paused: *"Estimates are paused."* and only logging shows.

### 5.17 Log a cycle day (`Log a cycle day`)

Back · title the date, line "Cycle day 12". Label **Period**: None · Spotting · Light · Medium · Heavy (drops show the amount; chosen one outlined). **How you feel**: Cramps, Headache, Bloating, Tender breasts, Backache, Tired, Acne, Cravings, Nausea, Trouble sleeping, Write your own (multi-choice chips). **Mood**: Calm, Happy, Energetic, Irritable, Anxious, Low, Mood swings. **Discharge**: None, Dry, Sticky, Creamy, Watery, Egg white. **More**: Ovulation test (Not taken / Negative / High / Peak), Temperature on waking (°C from Format), Pill taken (only with the pill reminder on), Sex (only when Settings › Cycle › Log sex is on: Protected / Unprotected / None), Notes. Pinned **Save**.

### 5.18 Fasting (`Fasting`, `Fasting - first time`)

Turning Fasting on (Settings › Food) the first time shows a Plenty `Dialog`: **Before you turn on fasting** · *"Fasting isn't right for everyone. If you've had trouble with eating, or you're pregnant, diabetic or taking medicine, talk to your doctor first."* · *"Need to talk to someone? Butterfly Foundation · 1800 33 4673"* (the number is a `tel:` link) · **Not for me** (outlined) · **Turn it on** (main). "Not for me" leaves it off and never asks again unless turned on later.
Fasting screen: back · **Fasting**, line "16:8 plan" · ⋮. Ring "Fasting for 12:40 · 3 h 20 min to go"; "Started 8:10 pm Sun" · "Ends 12:10 pm"; **End fast now** (outlined accent; with no fast running it's **Start a fast** filled). Card **This week · 5 of 7 reached 16 h** (bars, goal line). Rows **Plan** (12:12, 14:10, 16:8, 18:6 or your own) and **Tell me when it's done** (switch).

### 5.19 Settings screens

`Settings`, `Settings - Goals`, `Settings - Food`, `Settings - Sleep`, `Settings - Cycle`, `Settings - Watches and Health Connect`: as §7. The other own pages (Water, Move and workouts) are described in §7 and use the same `SettingsPage` look.

### 5.20 Widgets, tile and shortcuts (not drawn; Plenty Core's widget pieces)

- **Today widget** (rings plus the three numbers), **Water widget** (amount and goal, with a tap-to-add of the first drink), **Steps widget**. Widget style follows Make it yours.
- **Quick Settings tile:** "Add water" (adds the first drink, shows "Added 250 mL").
- **Shortcuts** (hold the Health icon): Add water · Log food · Scan a barcode · Start a fast (only when Fasting is on).

## 6. New in this release

Everything (new app). Approved in this chat: all of §5.

## 7. Settings

### 7.1 The main page (`Settings`)

Header card: the icon on an app-colour tile, **Health**, *"Goals, food, water, sleep and your watch"*.

1. **Plenty Connect** (one-colour Plenty Connect logo) · **Other ways to sync**
2. **Your data** · **Backups** · **Recycle bin**
3. The app's own rows, under three labels:
   - **Your health:** You · Goals · Today
   - **Tracking:** Food · Water · Move and workouts · Sleep · Cycle
   - **Watches:** Watches and Health Connect
4. **Notifications**
5. **Permissions**
6. **Look and feel:** Make it yours · Accessibility · Language and region · Format
7. **Privacy and security**
8. (No Advanced)
9. **Help and About:** Help · Send feedback · About · Plenty Software

Own row icons (§16 `Icons/`): you, goals, edit-today, food, water, move, sleep, cycle, watch.

In the tables, **Phone-only** means the setting never syncs or travels in Settings copy, Transfer or folder sync.

### 7.2 You (`You`)

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| Name | text · from Plenty Connect, else empty | `you.name` | no |
| Birthday | date · not set | `you.birthday` | no |
| Sex | Female, Male, Intersex, own words · not set | `you.sex` | no |
| Gender | Woman, Man, Non-binary, own words · not set | `you.gender` | no |
| Height | cm (Format) · not set | `you.height_mm` | no |
| Step length | From height, or a typed length · From height | `you.step_length_mm` (0 = from height) | no |

Weight, body fat and waist are records, not settings (§9).

### 7.3 Goals (`Settings - Goals`)

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| **Your day** › Day starts at | 12:00 am to 11:30 pm in 30-minute steps · 12:00 am | `day.start_min` (0) | no |
| Steps | 1,000 – 50,000 in 500s · 8,000 | `goal.steps` | no |
| Move minutes | a day 5 – 180, or a week 30 – 900 · 30 a day | `goal.move_min`, `goal.move_per` (`day`/`week`) | no |
| Water | 0.5 – 6 L in 0.1 · 2.5 L | `goal.water_ml` (2500) | no |
| Sleep | 4 – 12 h in 15 min · 8 h | `goal.sleep_min` (480) | no |
| Energy | typed kJ (or Cal) · 8,700 kJ | `goal.energy_kj` (8700) | no |
| Protein · Carbohydrate · Fat · Fibre | typed g · 110 · 230 · 70 · 30 | `goal.protein_g` etc. | no |
| Different goals on weekends | switch · off (on: a second set of the "Every day" rows for Saturday and Sunday) | `goal.weekend_on`, `goal.weekend.*` | no |
| Weight you're aiming for | kg · not set | `goal.weight_g` | no |

ⓘ card: *"Health doesn't work out goals for you. Read Australia's movement and eating guidelines"* (links: health.gov.au physical activity guidelines; eatforhealth.gov.au).

### 7.4 Today (the Edit Today screen, §5.5)

| Setting | Default | Key | Phone-only |
|---|---|---|---|
| Rings | steps, move, water | `today.rings` | no |
| Cards, order, size, on/off | Water L, Food L, Sleep S, Weight S, Resting heart rate S on; the rest off | `today.cards` | no |

### 7.5 Food (`Settings - Food`)

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| **Logging** › Meals | names and number (1–6) · Breakfast, Lunch, Dinner, Snacks | `food.meals` | no |
| Split energy across meals | Evenly · Standard (25/35/30/10) · Five small · Two meals · Your own · Evenly | `food.split` | no |
| Show amounts in grams first | switch · off | `food.grams_first` | no |
| **Nutrients** › Protein, fat, carbohydrate, sugars, fibre, sodium | switch · on (line: "As on Australian labels") | `food.n.label` | no |
| Saturated fat | switch · on | `food.n.satfat` | no |
| **More nutrients** › Calcium · Iron · Potassium · Magnesium · Vitamin D · Vitamin B12 | switches · off | `food.n.calcium` etc. | no |
| Caffeine | switch · on | `food.n.caffeine` | no |
| **Fasting** › Fasting | switch · off ("Off until you turn it on"; first time shows §5.18's dialog) | `fast.on` | no |
| Fasting plan | 12:12, 14:10, 16:8, 18:6, your own · 16:8 | `fast.plan` | no |
| **Where foods come from** › Australian food list | Built in (line "FSANZ, on this phone"); no switch | — | — |
| Open Food Facts | switch · on (line "Looks up barcodes and searches online"); the same switch as Privacy and security › Going online | `online.off` | no |

The energy unit is **not** here: it comes from Format (§12.1). The picture's "Energy · kJ" row is a link row to Format ("Energy · kJ · from Format ›").

### 7.6 Water (not drawn)

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| Your drinks | list of up to 8: name, amount, caffeine, icon · Glass 250 mL, Bottle 600 mL, Coffee 200 mL 80 mg, Tea 350 mL 45 mg | `water.drinks` | no |
| Reminders | switch · off | `water.remind_on` | no |
| Every | 30 min, 1, 1.5, 2, 3 h · 2 h | `water.remind_every` | no |
| From / Until | times · 8:00 am / 8:00 pm | `water.remind_from`, `water.remind_until` | no |
| Not while asleep | switch · on | `water.remind_skip_sleep` | no |
| Stop once I reach my goal | switch · on | `water.remind_stop_goal` | no |

### 7.7 Move and workouts (not drawn)

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| Count steps on this phone | switch · on (when no watch gives steps; Android 14+ uses Health Connect's own counting) | `move.phone_steps` | yes |
| Move minutes count | Moderate and hard workouts and brisk walking · (fixed text, ⓘ explains §8.5) | — | — |
| Workout types shown | tick list · Walk, Run, Cycle, Swim, Strength, Yoga, Pilates, Other | `move.types` | no |
| Goal reached notification | switch · off | (Notifications) | — |

### 7.8 Sleep (`Settings - Sleep`)

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| Sleep goal | as Goals · 8 h | `goal.sleep_min` | no |
| Naps count towards sleep | switch · on (line "Naps over 20 minutes") | `sleep.naps` | no |
| Show sleep stages | switch · on (line "Only when your watch records them") | `sleep.stages` | no |
| Bedtime reminder | time · 10:15 pm; switch off | `sleep.bed_remind`, `sleep.bed_time` | no |
| Remind me on | Every night, Weeknights, Choose days (`DayCircles`) · Every night | `sleep.bed_days` | no |
| Where sleep comes from | priority list · watch apps, then you | `hc.priority.sleep` | yes |

### 7.9 Cycle (`Settings - Cycle`)

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| Track my cycle | switch · **off** | `cycle.on` | no |
| What it's for | Know when my period's due · Trying for a baby · Just keep a record · first | `cycle.purpose` | no |
| Show fertile days | switch · on (when trying for a baby: always on) | `cycle.fertile` | no |
| Usual period length | 2 – 10 days · 5 | `cycle.period_len` | no |
| Usual cycle length | 15 – 60 days · 28 | `cycle.cycle_len` | no |
| Pause estimates | Off · Pregnant · Breastfeeding · After menopause · Other · Off | `cycle.pause` | no |
| What you can log | tick list · Period, How you feel, Mood, Discharge, Ovulation test, Temperature, Notes | `cycle.log_kinds` | no |
| Log sex | switch · off | `cycle.log_sex` | no |
| Period's due | Off, on the day, 1, 2, 3 days before · 2 days before | `cycle.remind_due` | no |
| Pill reminder | Off or a time · Off | `cycle.remind_pill` | no |
| Log today | Off or a time · Off | `cycle.remind_log` | no |
| Keep cycle data on this phone only | switch · **on** (line "Not sent to Plenty Connect or backups on the server") | `cycle.phone_only` (protected: an import can only turn it on) | yes |
| Lock Cycle with fingerprint or PIN | switch · off | `cycle.lock` (protected) | yes |
| Show on Today | switch · on | `cycle.on_today` | no |
| Read and write Health Connect | switch · off | `cycle.hc` | yes |
| Make a cycle report | opens: range (last 3, 6, 12 cycles) · **Make PDF** | — | — |

Turning **Track my cycle** off asks once: *"Turn off cycle tracking? Your cycle data stays on this phone until you delete it."* · **Turn off** · Cancel. A red **Delete all cycle data** row sits at the bottom of the page behind a dialog (gone for good: *"Delete all cycle data? This can't be undone."* · **Delete** · Cancel).

### 7.10 Watches and Health Connect (`Settings - Watches and Health Connect`)

Header *"Bring in what your watch and other apps record"*. Status card: **Connected** · "Reading from Garmin Connect and Samsung Health · last read 2 min ago" · **Read now** (outlined accent) · **Open Health Connect**. Not available: *"Health Connect isn't on this phone."* plus **Get Health Connect** (Android 9–13, opens the store page) or *"Needs Android 9 or newer."* on Android 8.

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| **What Health reads** › Steps, distance and floors | switch · on | `hc.read.steps` | yes |
| Workouts | switch · on | `hc.read.workouts` | yes |
| Sleep | switch · on | `hc.read.sleep` | yes |
| Heart rate | switch · on | `hc.read.heart` | yes |
| Weight and body fat | switch · on | `hc.read.body` | yes |
| Blood oxygen and blood pressure | switch · off | `hc.read.vitals` | yes |
| Water and food from other apps | switch · off | `hc.read.nutrition` | yes |
| **What Health writes** › Food and water | switch · on | `hc.write.nutrition` | yes |
| Weight | switch · on | `hc.write.weight` | yes |
| Workouts you log | switch · on | `hc.write.workouts` | yes |
| **When two apps record the same thing** › Steps · Sleep · Heart rate · Weight | ordered list per kind · watch apps in the order found, then this phone, then you | `hc.priority.*` | yes |
| **Reading** › Read in the background | switch · on (asks the background permission) | `hc.background` | yes |
| Read further back than 30 days | Allowed / Not allowed (opens the permission) | — | — |

Each switch turned on asks Health Connect's own permission for that type when first needed.

### 7.11 Shared pages, Health's own parts

- **Plenty Connect › What this app sends:** Food, water and workouts · Weight, sleep and fasts · Goals and you · Cycle (only shown when Cycle is on and "Keep cycle data on this phone only" is off) · Settings. **Stays on this phone:** *"Stays on this phone, never sent: what Health Connect reads from your watch, your Health Connect choices, which source wins, the Cycle lock and your Open Food Facts lookups"* (plus "and your cycle data" while phone-only is on).
- **Your data › Choose what to export / import:** Food diary · Your foods and meals · Water · Workouts · Weight and body · Sleep you logged · Fasts · Cycle (when on) · Goals and you · Settings · Plenty Connect details. Kind of file: **Health file** (all of it) or **CSV** (one file per kind, in a zip).
- **Your data › Other apps and files:** Bring in an Apple Health export · Bring in from openScale (CSV) · Bring in from OpenNutriTracker · Bring in from Samsung Health (CSV) · Bring in weights (CSV) · Export food diary as CSV.
- **Backups:** the family page; backups hold what Choose what to export holds, except cycle data while it's phone-only goes only into backups in the person's own folder, never the copy on Plenty Connect.
- **Notifications:** kinds in §8.12; then Android's notification settings.
- **Permissions:** grouped. **"So Health can read your watch"**: Health Connect (each kind, read and write), Read in the background, Read further back than 30 days. **"For the extras"**: Physical activity (counting steps on this phone, Android 10+), Camera (scanning barcodes), Notifications, Alarms and reminders (exact times for pill and bedtime reminders). Never asks for location, contacts, microphone or files.
- **Make it yours › Widgets:** Add the Today widget · Add the Water widget · Add the Steps widget · Add the Quick Settings tile · Widget style · "Hold the Health icon for Add water, Log food, Scan a barcode and Start a fast."
- **Privacy and security:** App lock · Hide from screenshots (on) · **Going online:** Open Food Facts (switch, on; "Barcode lookups and food searches") · What leaves this phone (*"Food searches and barcodes go to Open Food Facts when that's on. Everything else stays on this phone, or goes encrypted to your own Plenty Connect server."*) · Our promise.

## 8. Rules the engine must keep

### 8.1 Days
- A day runs from **Day starts at** to the same time the next day, in local time (`jiff`). Every daily total, ring, streak and month cell uses this. Changing it re-counts on the fly; nothing stored changes.
- A sleep session belongs to the day it **ends**. A fast belongs to the day it **starts**.

### 8.2 Units and numbers
- Store whole numbers only: energy in **kJ** (`i64`), mass in **mg** (nutrients) or **g** (body weight), volume in **mL**, length in **mm**, time in seconds or minutes. Never floating point in records.
- Cal = kJ ÷ 4.184, rounded to whole Cal for display only. Units come from Format (energy, mass, volume, length, temperature).
- Display rounding: kJ whole numbers with thousands marks per Format; nutrients < 10 g to 0.1 g, otherwise whole g; sodium mg whole.

### 8.3 Food
- A food holds nutrients **per 100 g** (or per 100 mL) plus named servings ("1 biscuit = 15 g").
- A logged entry keeps a **copy** of the nutrients for the amount eaten, so changing or deleting a food later never changes history.
- Search order: Recent and Favourites first, then the person's own foods, then the Australian food list, then Open Food Facts (only when the switch is on). Results de-duplicated by barcode.
- Open Food Facts: Plenty Core's network piece, `User-Agent: PlentyHealth/<version> (support@plentysoftware.org)`, only the fields needed, product and search requests only, nothing about the person. Every product looked up is cached on the phone by barcode (phone-only, refreshed after 30 days when online). Attribution "Data from Open Food Facts, ODbL" in About › Credits and on Food detail.
- Missing nutrient values show "–", never 0.

### 8.4 Steps, distance and floors
- Per hour, take steps from the **highest-priority source** that has data for that hour (Settings › When two apps record the same thing). Never add two sources together.
- This phone's own steps: on Android 14+ Health Connect counts them; on older phones Plenty Core's step sensor piece (`TYPE_STEP_COUNTER` through the `ndk`, read by background work and at app open, stored as hourly deltas, handling reboots).
- Distance from steps, only when no source gives distance: steps × step length; step length = height × 0.415 unless the person typed one. Marked "estimate".

### 8.5 Move minutes
A minute counts once if any of these is true: it's inside a workout logged **Moderate** or **Hard**; it's inside an exercise session from Health Connect; or that minute has **100 or more steps** from the chosen source. A weekly goal adds the days Monday–Sunday (first day from Format).

### 8.6 Streaks
A day "reaches" a goal when its total is at or above that day's goal. A run counts consecutive reached days ending today (if reached) or yesterday. Best run is kept per goal. The month grid: reached ≥ 100% (filled, ✓), over half ≥ 50%, under half < 50%, with words for screen readers ("14 December, 6,240 steps, 78% of goal").

### 8.7 Workouts and energy
- Energy used, when not typed and not from Health Connect: **MET × weight kg × hours × 4.184 kJ**, MET from the 2024 Adult Compendium of Physical Activities by type and how hard (a small table in the app, credited in About). Needs a weight; without one, energy stays blank. Always marked "estimate".
- Energy from workouts is shown on Move only. It is **not** added to the food energy goal (no "earned kJ").

### 8.8 Water and caffeine
Every drink counts fully towards water. Caffeine adds per drink (mg). Quick-add uses the drink's default amount; **+ Other** asks an amount.

### 8.9 Sleep
- Main sleep: the longest session ending in the day's morning window (from Day starts at + 4 h to + 16 h) or, failing that, the longest session that day. Naps: other sessions of 20 minutes or more that don't overlap main sleep; they count towards the day's total only when **Naps count towards sleep** is on.
- Sources by priority, as steps. Stages shown only when the chosen source recorded them.

### 8.10 Fasting
A fast has a start and end (or running). Reached when its length ≥ the plan's fasting hours. Only one fast runs at a time. **Tell me when it's done** sets an exact alarm for the planned end.

### 8.11 Cycle estimates
- A period starts on the first day logged with flow Light, Medium or Heavy after at least 3 days without flow (spotting alone never starts a period).
- Cycle length = days from one period start to the next. Use the mean of the last up to **6 complete cycles** between 15 and 60 days long; before two cycles exist, use **Usual cycle length**. Period length the same way (2–10 days) or **Usual period length**.
- Next period = last start + cycle length; shown as "In about N days · Around 31 December" and dashed on the calendar for the period length.
- Fertile days (only when shown): estimated ovulation = next start − 14 days; fertile = ovulation − 5 to ovulation + 1. A **Peak** ovulation test logged this cycle moves ovulation to the day after the peak; **High** alone doesn't.
- Never "safe days", never "chance of pregnancy", never contraception advice. While **Pause estimates** is set, no estimates show anywhere (including Today and notifications).
- Irregular cycles (spread of more than 9 days across the cycles used): estimates show "About" a range ("Around 29 December – 4 January").

### 8.12 Notifications (each can be turned off; channel ids fixed from 0.1.0)

| Kind | Channel id | Default | Text |
|---|---|---|---|
| Water reminders | `water` | off | "Time for some water · 1,100 mL to go today" · **Add 250 mL** |
| Bedtime reminder | `bedtime` | off | "Bedtime soon · Your goal is 8 h" |
| Fasting done | `fasting` | on (when fasting is on) | "Your 16-hour fast is done" · **End fast** |
| Period's due | `cycle_due` | on (when cycle is on) | "Your period may start in about 2 days". The lock-screen text is only "Health reminder" |
| Pill reminder | `cycle_pill` | off | "Pill reminder" · **Taken** (lock screen: "Health reminder") |
| Log your cycle | `cycle_log` | off | "Log today in Cycle" (lock screen: "Health reminder") |
| Goal reached | `goals` | off | "You reached 8,000 steps today" |
| Watch data problem | `hc_problem` | on | "Health can't read Health Connect · Tap to fix" |

Cycle notifications never show cycle words on the lock screen (they use Android's public version "Health reminder").

### 8.13 Health Connect
- Read on app open, on **Read now**, and in the background every 30 minutes (WorkManager) when allowed. Use the changes token, never full re-reads.
- On Android 14+, reading other apps' data older than 30 days needs the history permission; without it, show *"Health can read the last 30 days. Allow more in Permissions."* once on Trends.
- Health writes its own records (food, water, weight, workouts; cycle only when turned on) with a client record id equal to the Health record id, and updates or deletes them when the person does. It never deletes another app's records.
- Data read from Health Connect is kept in a **phone-only cache** with its source app, used for Today, Move, Sleep and Trends, and never synced or backed up (each device reads its own Health Connect).

### 8.14 Limits
Up to 200 foods a day, 50 drinks a day, 30 workouts a day; text fields 200 characters (notes 2,000). Imports stop at 2 GB per file and stream (Apple Health exports can be large).

## 9. Data

### 9.1 What's kept on the phone
`plenty-store` (one SQLite file): records, the bin, phone-only flags. Separate phone-only tables: the Health Connect cache, the Open Food Facts cache, the step sensor hourly deltas. The **Australian food list** ships as a read-only SQLite file built at build time (§11), never written to.

### 9.2 Collection `health` (private-only), kinds

| Kind | Id | Fields |
|---|---|---|
| `you` | `<personId>.you` | name, birthday, sex (`female`/`male`/`intersex`/own text/null), gender (`woman`/`man`/`nonbinary`/own text/null), height_mm, step_length_mm |
| `goals` | `<personId>.goals` | every `goal.*` and `day.start_min` value (so goals follow the person to every device) |
| `food` | device-prefixed | name, brand, barcode, per100 (energy_kj, protein_mg, fat_mg, satfat_mg, carb_mg, sugars_mg, fibre_mg, sodium_mg, calcium_mg, iron_mg, potassium_mg, magnesium_mg, vitd_ug, b12_ug, caffeine_mg), per ("g"/"mL"), servings [{name, amount}], favourite, source (`own`) |
| `meal` | device-prefixed | name, items [{food ref or copy, amount}] (a saved meal or recipe) |
| `entry` | device-prefixed | day, time, meal slot, food name, brand, source (`afcd`/`off`/`own`/`quick`), food ref, amount, unit, nutrients copy for the amount |
| `drink` | device-prefixed | name, default_ml, caffeine_mg, icon, order |
| `water` | device-prefixed | time, ml, drink name, caffeine_mg |
| `workout` | device-prefixed | type, own name, start, duration_s, distance_mm, energy_kj, energy_estimated, effort (`easy`/`moderate`/`hard`), notes, hc_written |
| `weight` | device-prefixed | time, weight_g, body_fat_pm (per mille), waist_mm, note |
| `sleep` | device-prefixed | start, end, nap (bool), note (logged by the person only) |
| `fast` | device-prefixed | start, end (null while running), plan_h |
| `favourite` | `<personId>.fav.<foodKey>` | marks an AFCD or Open Food Facts food as a favourite, with a copy of it |

### 9.3 Collection `cycle` (private-only), kinds

Only sent when **Keep cycle data on this phone only** is off.

| Kind | Id | Fields |
|---|---|---|
| `day` | `<personId>.day.<YYYY-MM-DD>` | flow (`none`/`spotting`/`light`/`medium`/`heavy`), feelings [], mood [], discharge, ovulation_test (`negative`/`high`/`peak`), temp_mc (milli-°C), pill_taken, sex (`protected`/`unprotected`/null), notes |
| `cyclesettings` | `<personId>.settings` | purpose, period_len, cycle_len, pause |

A separate collection keeps cycle data out of anything that reads `health`, lets an admin's app switch treat it on its own, and lets the phone leave it out of server backups.

### 9.4 What syncs and what never does
- **Syncs** (Plenty Connect, Sync with another device, folder sync): `health`; `cycle` only when phone-only is off; settings copy (Plenty Core), minus phone-only keys.
- **Never:** the Health Connect cache, the Open Food Facts cache, step sensor deltas, `hc.*` choices, `cycle.lock`, `cycle.phone_only`, the Australian food list.
- Records follow Standard §9.2: unknown fields kept; `null` clears, missing leaves alone; last change wins (entries merge field by field).

### 9.5 Import and export
- **Health file** (`.plentyhealth`, a zip of JSON per kind plus `manifest.json` with `format: 1`): everything Choose what to export ticks. The reader keeps unknown fields and kinds, so a newer file opens in an older app and the other way round.
- **CSV:** one file per kind, Plenty Core's formula guard.
- **Bring in:**
  - Apple Health `export.zip` (stream `export.xml`): steps, distance, workouts, sleep, weight, body fat, water, dietary energy and macros, menstrual flow (only when Cycle is on). Apple data is stored as the person's own records with source `apple`.
  - openScale CSV: weight and body fat.
  - OpenNutriTracker export (zip JSON): food diary, custom foods, weight, water.
  - Samsung Health CSV export: steps, weight, water, sleep.
  - A plain weight CSV (date, weight).
- Every import checks every row, never crashes, only adds what isn't there (same time and value), never turns off a protected setting, and says what it did ("Added 412 weights and 3,108 meals").
- **Cycle report (PDF):** Plenty Core's `pdf` piece. Cycles in the range with start, length and period length; average; symptoms by count; the "estimates" note. Never includes sex or notes unless ticked.

## 10. Inventory

The definition of done for 0.1.0:
- **Screens:** First open · Use Plenty Connect? · About you · Your goals · Today · Edit Today · Water · Food · Add food · Food detail · Make a food · Quick add energy · Saved meal builder · Barcode scan (shared) · Move · Log a workout · Workout · Sleep · Log sleep · Trends (Week, Month, Year) · You · Weight history · Add weight · Cycle · Log a cycle day · Fasting · Fasting note dialog · Settings (all of §7) · empty states for each tab.
- **Settings:** every row in §7 with its key and default; phone-only marked; protected keys `cycle.phone_only`, `cycle.lock`.
- **Features:** goals and rings; streaks; day start; food logging with the Australian food list, Open Food Facts and barcodes; more nutrients; meals and favourites; water with drinks and caffeine; workouts with estimate; move minutes; steps from Health Connect or the phone; sleep with naps; weight; fasting; cycle with estimates, fertile days, reminders, report; Health Connect read and write with source priority; imports and exports; widgets, tile and shortcuts.
- **Permissions:** Health Connect per kind (read and write as §7.10), background read, history read, `ACTIVITY_RECOGNITION`, `CAMERA`, `POST_NOTIFICATIONS`, `SCHEDULE_EXACT_ALARM`/`USE_EXACT_ALARM`, `INTERNET`. Health Connect permission rationale activity (§12.1).
- **Notifications:** the eight kinds in §8.12.
- **Widgets:** Today, Water, Steps. **Tile:** Add water. **Shortcuts:** Add water, Log food, Scan a barcode, Start a fast.
- **Formats:** `.plentyhealth`, CSV, the five imports in §9.5, cycle report PDF.

## 11. Crates (and the shell)

| Job | Crate | Licence | Notes |
|---|---|---|---|
| Dates, days, time zones | `jiff` | MIT/Apache-2.0 | pure Rust; family choice |
| Records and JSON | `serde`, `serde_json` | MIT/Apache-2.0 | pure Rust |
| Storage | `rusqlite` via `plenty-store` | MIT | bundles SQLite (C, already in the family) |
| Open Food Facts | Plenty Core network piece (`ureq` + `rustls`) | MIT/Apache-2.0 | pure Rust |
| Barcodes from pictures | `rxing` (Plenty Core) | Apache-2.0 | pure Rust; live scanning is the shell's |
| CSV | `csv` | MIT/Unlicense | pure Rust |
| Zip | `zip`, `flate2` | MIT | pure Rust |
| Apple Health `export.xml` (streamed) | `quick-xml` | MIT | pure Rust |
| Cycle report PDF | Plenty Core `pdf` piece (`krilla`) | MIT/Apache-2.0 | pure Rust |
| Building the Australian food list (build time only, not shipped) | `calamine` in a `tools/` binary | MIT | reads FSANZ's Excel files into the bundled SQLite |
| Screens | `plenty-ui` (Slint) | GPL-3.0 | never Slint directly |

**Shell (Plenty Core, Java):** Health Connect (see §12.1), the step counter sensor is Rust through the `ndk` (no shell), WorkManager background reads (already there), exact alarms (already there), notifications (already there), camera and live barcode scanning (already there), widgets, tile and shortcuts (already there).

**Data and credits:** FSANZ Australian Food Composition Database Release 3 (FSANZ's licence, based on CC BY-SA 3.0 AU: credit FSANZ, the bundled list stays under that licence); Open Food Facts (ODbL; DbCL for contents); 2024 Adult Compendium of Physical Activities (MET values, cited). "Ideas from" in About › Credits: OpenNutriTracker, Chompass, HydroTracker, Gadgetbridge, Feeel, Google Health, Samsung Health, Apple Health, Flo, Clearblue.

## 12. For Plenty Core and Plenty Connect

### 12.1 Plenty Core (each with tests, a new Plenty Core version, before the app)

1. **Health Connect in the shell (`plenty-shell`), needs Declan's yes for Standard §4.3:**
   - Android 14+: Android's own `android.health.connect.HealthConnectManager` (framework class, no library).
   - Android 9–13: Google's Jetpack `androidx.health.connect:connect-client` (Apache-2.0), the only way to reach the Health Connect app there. Add it to §4.3 with the reason "Health Connect on Android 9–13 is only reachable through Google's Jetpack client".
   - One Rust-facing API for both: availability (`missing` / `needs-install` / `ready`), request permissions (per record type, read/write, background, history), read records by type and time with a changes token, write and delete Health's own records by client id, aggregate steps.
   - Record types: Steps, Distance, FloorsClimbed, ExerciseSession, SleepSession (with stages), HeartRate, RestingHeartRate, Weight, BodyFat, Hydration, Nutrition, OxygenSaturation, BloodPressure, MenstruationFlow, MenstruationPeriod, OvulationTest, CervicalMucus, BasalBodyTemperature, SexualActivity.
   - The permission rationale activity Health Connect requires (`ACTION_SHOW_PERMISSIONS_RATIONALE`, and on 14+ the `VIEW_PERMISSION_USAGE` activity alias with `HEALTH_PERMISSIONS`), opening the app's Permissions page and privacy policy.
   - Little Joey and any later app reuse it.
2. **Step counter piece** (Rust, `ndk` sensors): `TYPE_STEP_COUNTER` hourly deltas, reboot handling, `ACTIVITY_RECOGNITION` request. Shared with any later app that counts steps.
3. **`plenty-ui` pieces** (if a chart piece exists already, extend it instead):
   - `RingStack`: 1–3 progress rings with a spoken summary.
   - `BarChart`: with a dashed goal line, labels, spoken summary.
   - `LineChart`: one line plus an optional average line.
   - `MonthGrid`: a calendar of days, each with a level, a mark and a spoken label, Monday or Sunday first from Format. Calendar and Cycle use it.
   - `StageBar`: segments with a legend.
   - `ChipPicker`: multi-choice chips with "Write your own".
   - `NutritionTable`: two value columns.
4. **Format gains, if missing:** Energy (kJ / Cal), Volume (mL / fl oz), Body weight (kg / lb / st), Height (cm / ft in). Apps never keep their own units.
5. **`nutrition` piece:** the Australian food list reader (bundled SQLite, search by words), the Open Food Facts client and cache, and the nutrient types. Shared because Recipes will want nutrition per serving; if Declan says Recipes won't, it can live in the app.
6. **The Use Plenty Connect? list** takes Health's "What this app sends" lines.

### 12.2 Plenty Connect (one update, before Health's release)

- Add collections **`health`** and **`cycle`** to the fixed list, both **private-only**.
- App switches: **Health** in the web page's app list (`health` and `cycle` together under one Health switch; the cycle collection listed as "Cycle (if the person syncs it)").
- Download data: the person's `health` and `cycle` records in their download (not shown on the web page).
- Feature detection: Health checks `hello.collections` for `health` (and `cycle` before offering cycle sync); without them: "Your Plenty Connect server needs an update", and the app keeps working on the phone.
- Black-box tests: private-only refusal of household or shared writes to both collections; old apps unaffected.
- Server backups: nothing new (the phone leaves cycle out of the copy it sends when phone-only).

### 12.3 Listing and Standard changes

- Standard §3 row: `Health | plenty-health | health | Health | #0F7A6C | #FF8A65 | Today / Food / Move / Sleep / Trends | health, cycle (private) | Yes`. Add `health` and `cycle` to §9.3's private-only list.
- Standard §4.3: the Jetpack Health Connect client (above).
- apps.plentysoftware.org: Health's page in the everyday group, screenshots; privacy policy gains Health's lines (Open Food Facts lookups; Health Connect stays on the phone) in the same release.
- README, SECURITY.md (addresses: `world.openfoodfacts.org` and `*.openfoodfacts.org`; nothing else), the inbox card.

## 13. Order of work

1. Copy this handover to `docs/handovers/`, the pictures to `docs/designs/`; commit.
2. Outline to Declan (Standard §19.1), including the two §12.1 approvals.
3. Plenty Core: Health Connect shell bridge, step counter, `plenty-ui` charts and pickers, Format units, `nutrition`; tests; release.
4. Plenty Connect: `health` and `cycle` collections; tests; release (one update, batched with anything else waiting).
5. The app from Plenty Core's template: records and store; Today, Food, Move, Sleep, Trends; Water, Add food, Food detail, barcode; workouts; weight; You; Settings; first open.
6. Health Connect reading, priorities, writing.
7. Fasting; Cycle (estimates, logging, settings, report, notifications with private lock-screen text).
8. Imports and exports; widgets, tile, shortcuts.
9. Checks (§14), README, website, F-Droid, release **0.1.0 (beta)**; inbox card; wrap-up.

## 14. Checks

- **Unit:** day boundaries with every Day starts at; kJ/Cal; nutrient maths per amount and per 100 g; entry copies unchanged after a food edit; steps source priority per hour (no double counting); move minutes (overlaps counted once); streaks and best runs; sleep main and naps; fasting reached; cycle estimates (regular, irregular, spotting only, peak test, paused, fewer than two cycles); MET estimate; every import with real sample files (an Apple export of 1 GB streamed within memory limits); Health file round trip and old/new readers; CSV formula guard.
- **Screens (six):** every screen in §10, at the largest text (Today's legend and Food's summary wrap, never cut).
- **Accessibility:** every ring, bar, line, month grid and stage bar speaks its values; chips say chosen; 48 dp; TalkBack on the Pixel 9a.
- **Household (syncing app):** two phones on one account (food on one appears on the other; Health Connect cache stays on each); a work phone stays its own; `cycle` never leaves while phone-only is on (checked against the server's store); another person in the household can never read either collection.
- **Phone:** Health Connect on the Pixel 9a with test data from Health Connect's own toolbox (steps from two sources, sleep with stages, workouts), permissions granted and revoked, background reading, history permission; barcode scan of a few Australian products; exact reminders; lock-screen text for cycle notifications. `.debug` build only; put the phone back (permissions revoked, Stay awake on).
- **Backups both ways:** the 0.1.0 backup into a later build; cycle never in the server copy while phone-only.

## 15. Still open

1. **Jetpack Health Connect client in the shell for Android 9–13** (Standard §4.3 change). *Recommend yes; Declan asked for as much coverage as possible.*
2. **Health Connect data stays per device** (not synced or backed up; each phone reads its own Health Connect). *Recommend yes: no duplicates, and the watch app is the source of truth.* A second phone without the watch then shows only what's logged in Health.
3. **`nutrition` in Plenty Core** so Recipes can show nutrition later. *Recommend yes.*
4. **Default step goal 8,000** (there's no official Australian step number). *Recommend keeping it; the person changes it.*
5. **Energy from workouts not added to the food goal** (no "earned kJ"). *Recommend keeping it out; it's advice in disguise.*
6. **Butterfly Foundation number** (1800 33 4673) and link: check it's current at build time.
7. **Apple Watch live data** waits for the iPhone version (after 1.0.0, Declan's go).

## 16. Pictures and where the files go

| Picture | Shows |
|---|---|
| `20261214 Plenty Health First open.png` | First open |
| `20261214 Plenty Health First open - About you.png` | About you, step 1 of 2 |
| `20261214 Plenty Health Today.png` | Today, with Cycle and Fasting cards (shown only when on) |
| `20261214 Plenty Health Edit Today.png` | Edit Today |
| `20261214 Plenty Health Water.png` | Water |
| `20261214 Plenty Health Food.png` | Food tab |
| `20261214 Plenty Health Add food.png` | Add food |
| `20261214 Plenty Health Food detail.png` | Food detail |
| `20261214 Plenty Health Move.png` | Move tab |
| `20261214 Plenty Health Log a workout.png` | Log a workout |
| `20261214 Plenty Health Sleep.png` | Sleep tab |
| `20261214 Plenty Health Trends.png` | Trends, week |
| `20261214 Plenty Health Trends - month.png` | Trends, month grid |
| `20261214 Plenty Health You.png` | You |
| `20261214 Plenty Health Cycle.png` | Cycle |
| `20261214 Plenty Health Log a cycle day.png` | Log a cycle day |
| `20261214 Plenty Health Fasting.png` | Fasting timer |
| `20261214 Plenty Health Fasting - first time.png` | The note before fasting is turned on |
| `20261214 Plenty Health Settings.png` | Settings main page |
| `20261214 Plenty Health Settings - Goals.png` | Settings › Goals |
| `20261214 Plenty Health Settings - Food.png` | Settings › Food |
| `20261214 Plenty Health Settings - Sleep.png` | Settings › Sleep |
| `20261214 Plenty Health Settings - Cycle.png` | Settings › Cycle |
| `20261214 Plenty Health Settings - Watches and Health Connect.png` | Settings › Watches and Health Connect |
| `Plenty Health.svg`, `Plenty Health.png` (512 × 512) | The logo |
| `Icons/*.svg` (24 × 24) | Health's own icons: today, food, move, sleep, trends, water, weight, watch, barcode, cycle, fasting, goals, edit-today, you, drink-glass, drink-bottle, drink-cup, workout-run, workout-cycle, workout-swim, workout-strength, workout-yoga, streak, heart-rate |

**Where they go:** this handover in `2-New-Apps/Health/Handovers/`; every picture, the logo and `Icons/` in `2-New-Apps/Health/Designs/`; the card as `2-New-Apps/Health/README.md`. The mock-ups also live on the design canvas "Plenty Health concepts" (Claude Code can't open it; the pictures are the copy).
