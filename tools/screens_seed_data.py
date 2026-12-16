"""The Screens check's made-up person for Plenty Health (made-up data only): today's breakfast and lunch, some water
and a coffee, last night's sleep, a walk, and a few weigh-ins over the past fortnight. Printed as the seed that
crates/logic/examples/screens_seed.rs writes the way the app keeps it (tools/screens_seed.sh puts it on the
emulator)."""
import json, time
now = int(time.time() * 1000)
m, h, d = 60_000, 3_600_000, 86_400_000
n = [0]
def rec(kind, **data):
    n[0] += 1
    return {"collection": "health", "id": f"seed-{kind}-{n[0]}", "data": dict(kind=kind, **data)}
def food(t, meal, name, grams, kj, protein, fat, carb):
    return rec("entry", time=t, meal=meal, name=name, amount=grams, unit="g", grams=grams,
               nutrients=dict(energy_kj=kj, protein_mg=protein * 1000, fat_mg=fat * 1000, carb_mg=carb * 1000))
records = [
    food(now - 5 * h, 0, "Porridge with banana", 300, 1250, 9, 6, 48),
    food(now - 5 * h, 0, "Flat white", 220, 420, 7, 5, 9),
    food(now - 2 * h, 1, "Chicken salad roll", 250, 1900, 24, 14, 45),
    food(now - 2 * h, 1, "Apple", 150, 320, 0, 0, 18),
    rec("water", time=now - 6 * h, ml=250, drink="water"),
    rec("water", time=now - 4 * h, ml=300, drink="water"),
    rec("water", time=now - 5 * h, ml=220, drink="coffee", caffeine_mg=110),
    rec("water", time=now - 1 * h, ml=400, drink="water"),
    rec("sleep", start=now - 15 * h, end=now - 7 * h - 30 * m),
    rec("workout", type="walk", start=now - 3 * h, duration_s=35 * 60, distance_mm=3_100_000, energy_kj=620,
        energy_estimated=True, effort="moderate"),
]
for days, grams in [(14, 72_400), (10, 72_100), (7, 71_900), (3, 71_600), (0, 71_500)]:
    records.append(rec("weight", time=now - days * d - 7 * h, weight_g=grams))
state = {"welcomed": False, "shared": {
    "plenty_theme_mode": 3, "plenty_screenshots_asked": True, "plenty_secure_screen": False}}
print(json.dumps({"files": {"health-app.json": state}, "records": records}))
