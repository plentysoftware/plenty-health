"""The Australian food list for Plenty Health (answer to open question 1, built as suggested): FSANZ's Australian
Food Composition Database, Release 3, turned into the read-only SQLite file the app ships (plenty-nutrition's
`afcd::SCHEMA`). Run by the Build and Release workflows after the files are downloaded and checked against their
SHA-256 (tools/afcd.sha256); the result is never committed.

FSANZ's material is © Food Standards Australia New Zealand, under Creative Commons Attribution 4.0 (credited in About
and the README). Only the Python standard library is used.

    python3 -I tools/afcd.py <Nutrient profiles.xlsx> <out.sqlite>
"""

import re
import sqlite3
import sys
import zipfile
import xml.etree.ElementTree as ET

NS = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"

SCHEMA = """CREATE TABLE IF NOT EXISTS food (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    search TEXT NOT NULL,
    per TEXT NOT NULL DEFAULT 'g',
    energy_kj INTEGER, protein_mg INTEGER, fat_mg INTEGER, satfat_mg INTEGER, carb_mg INTEGER,
    sugars_mg INTEGER, fibre_mg INTEGER, sodium_mg INTEGER, calcium_mg INTEGER, iron_mg INTEGER,
    potassium_mg INTEGER, magnesium_mg INTEGER, vitd_ug INTEGER, b12_ug INTEGER, caffeine_mg INTEGER
);"""

# (column in the app's table, how FSANZ's heading starts, what to multiply by to make whole units)
WANTED = [
    ("energy_kj", "energy with dietary fibre, equated", 1),
    ("protein_mg", "protein (g)", 1000),
    ("fat_mg", "fat, total (g)", 1000),
    ("satfat_mg", "total saturated fatty acids", 1000),
    ("carb_mg", "available carbohydrate, with sugar alcohols", 1000),
    ("sugars_mg", "total sugars", 1000),
    ("fibre_mg", "total dietary fibre", 1000),
    ("sodium_mg", "sodium (na)", 1),
    ("calcium_mg", "calcium (ca)", 1),
    ("iron_mg", "iron (fe)", 1),
    ("potassium_mg", "potassium (k)", 1),
    ("magnesium_mg", "magnesium (mg)", 1),
    ("vitd_ug", "vitamin d3 equivalents", 1),
    ("b12_ug", "cobalamin", 1),
    ("caffeine_mg", "caffeine", 1),
]


def sheets(path):
    z = zipfile.ZipFile(path)
    shared = []
    if "xl/sharedStrings.xml" in z.namelist():
        for si in ET.fromstring(z.read("xl/sharedStrings.xml")).findall(NS + "si"):
            shared.append("".join(t.text or "" for t in si.iter(NS + "t")))
    names = sorted(
        (n for n in z.namelist() if re.fullmatch(r"xl/worksheets/sheet\d+\.xml", n)),
        key=lambda n: int(re.search(r"(\d+)", n.rsplit("/", 1)[1]).group(1)),
    )
    for n in names:
        rows = []
        for r in ET.fromstring(z.read(n)).iter(NS + "row"):
            out = {}
            for c in r.findall(NS + "c"):
                col = 0
                for ch in re.match(r"[A-Z]+", c.get("r")).group(0):
                    col = col * 26 + ord(ch) - 64
                v = c.find(NS + "v")
                t = c.get("t")
                if t == "inlineStr":
                    val = "".join(x.text or "" for x in c.iter(NS + "t"))
                elif v is None:
                    val = ""
                elif t == "s":
                    val = shared[int(v.text)]
                else:
                    val = v.text or ""
                out[col - 1] = val
            rows.append([out.get(i, "") for i in range(max(out) + 1)] if out else [])
        yield rows


def plain(heading):
    return re.sub(r"\s+", " ", heading).strip().lower()


def main(src, dst):
    db = sqlite3.connect(dst)
    db.executescript("DROP TABLE IF EXISTS food;" + SCHEMA)
    kept = 0
    for rows in sheets(src):
        title = plain(rows[0][0]) if rows and rows[0] else ""
        if "per 100" not in title:
            continue
        per = "mL" if "100 ml" in title else "g"
        head = next((r for r in rows if r and plain(r[0]) == "public food key"), None)
        if head is None:
            continue
        heads = [plain(h) for h in head]
        cols = {}
        for key, start, times in WANTED:
            i = next((i for i, h in enumerate(heads) if h.startswith(start)), None)
            if i is None:
                sys.exit(f"FSANZ's file has no column starting '{start}'")
            cols[key] = (i, times)
        name_i = heads.index("food name")
        for r in rows[rows.index(head) + 1:]:
            if not r or not r[0].strip():
                continue
            food_id, name = r[0].strip(), r[name_i].strip() if name_i < len(r) else ""
            if not name:
                continue
            values = {}
            for key, (i, times) in cols.items():
                cell = r[i].strip() if i < len(r) else ""
                try:
                    values[key] = round(float(cell) * times) if cell else None
                except ValueError:
                    values[key] = None
            fields = ["id", "name", "search", "per"] + list(values)
            db.execute(
                f"INSERT OR {'REPLACE' if per == 'mL' else 'IGNORE'} INTO food ({', '.join(fields)}) VALUES ({', '.join('?' * len(fields))})",
                [food_id, name, name.lower(), per] + list(values.values()),
            )
            kept += 1
    db.commit()
    # drinks come per 100 mL as their labels show them (FSANZ lists them per 100 g as well)
    count = db.execute("SELECT COUNT(*) FROM food").fetchone()[0]
    db.execute("VACUUM")
    db.close()
    if count < 1000:
        sys.exit(f"only {count} foods: FSANZ's file has changed shape")
    print(f"afcd.sqlite: {count} foods ({kept} rows read)")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
