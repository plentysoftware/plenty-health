//! Units and numbers (handover §8.2). Records keep whole numbers only: energy in kJ, nutrient mass in mg, body weight
//! in g, volume in mL, length in mm. Which unit a person sees comes from Plenty Core's Format; this module does the
//! sums and the rounding.
//!
//! ```
//! use health::units::{kj_to_cal, grams_text, thousands};
//! assert_eq!(kj_to_cal(8700), 2079);
//! assert_eq!(grams_text(Some(6_250)), "6.3");
//! assert_eq!(grams_text(Some(62_400)), "62");
//! assert_eq!(grams_text(None), "–");
//! assert_eq!(thousands(1_234_567, true), "1,234,567");
//! ```

/// The energy unit (Format's Energy).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Energy {
    /// Kilojoules (Australian labels; the default).
    #[default]
    Kj,
    /// Calories (kcal).
    Cal,
}

/// Whole Cal from kJ (kJ ÷ 4.184, rounded half away from zero), for showing only.
pub fn kj_to_cal(kj: i64) -> i64 {
    // whole-number maths: round(kj * 1000 / 4184)
    let n = kj * 1000;
    if n >= 0 {
        (n + 2092) / 4184
    } else {
        (n - 2092) / 4184
    }
}

/// kJ from typed Cal (stored as kJ).
pub fn cal_to_kj(cal: i64) -> i64 {
    let n = cal * 4184;
    if n >= 0 {
        (n + 500) / 1000
    } else {
        (n - 500) / 1000
    }
}

/// Thousands marks (Format's choice) on a whole number: "8,700" or "8700".
pub fn thousands(n: i64, marks: bool) -> String {
    let digits = n.unsigned_abs().to_string();
    if !marks || digits.len() <= 3 {
        return if n < 0 { format!("-{digits}") } else { digits };
    }
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// Energy for showing, in the person's unit, with thousands marks: "5,320" (kJ) or "1,272" (Cal).
pub fn energy_text(kj: i64, unit: Energy, marks: bool) -> String {
    match unit {
        Energy::Kj => thousands(kj, marks),
        Energy::Cal => thousands(kj_to_cal(kj), marks),
    }
}

/// A nutrient in grams from mg: under 10 g to 0.1 g, otherwise whole grams; missing is "–" (never 0).
pub fn grams_text(mg: Option<i64>) -> String {
    let Some(mg) = mg else {
        return "–".into();
    };
    if mg.abs() < 10_000 {
        let tenths = (mg + if mg >= 0 { 50 } else { -50 }) / 100;
        format!("{}.{}", tenths / 10, (tenths % 10).abs())
    } else {
        ((mg + if mg >= 0 { 500 } else { -500 }) / 1000).to_string()
    }
}

/// Sodium (and other mg nutrients) whole mg; missing is "–".
pub fn mg_text(mg: Option<i64>) -> String {
    mg.map(|m| m.to_string()).unwrap_or_else(|| "–".into())
}

/// Litres to one place from mL: 1,400 mL is "1.4".
pub fn litres_text(ml: i64) -> String {
    let tenths = (ml + 50) / 100;
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// Litres as drunk, to two places when one isn't enough: 250 mL is "0.25" (it said "0.3"), 1,400 mL is "1.4".
pub fn litres_exact(ml: i64) -> String {
    let hundredths = (ml + 5) / 10;
    if hundredths % 10 == 0 {
        litres_text(ml)
    } else {
        format!("{}.{:02}", hundredths / 100, hundredths % 100)
    }
}

/// Body weight from grams to kg with one place: 82,400 g is "82.4".
pub fn kg_text(g: i64) -> String {
    let tenths = (g + if g >= 0 { 50 } else { -50 }) / 100;
    let sign = if tenths < 0 { "-" } else { "" };
    format!("{sign}{}.{}", (tenths / 10).abs(), (tenths % 10).abs())
}

/// Hours and minutes: "7 h 12 min", "35 min", "8 h".
pub fn duration_text(minutes: i64) -> String {
    let m = minutes.max(0);
    match (m / 60, m % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

/// A typed number read leniently ("2,500", " 82.4 "): whole thousandths, so 82.4 is 82,400. None for nonsense.
pub fn read_thousandths(text: &str) -> Option<i64> {
    let t: String = text.trim().chars().filter(|c| *c != ',').collect();
    if t.is_empty() {
        return None;
    }
    let (neg, t) = match t.strip_prefix('-') {
        Some(rest) => (true, rest.to_string()),
        None => (false, t),
    };
    let mut parts = t.splitn(2, '.');
    let whole: i64 = parts.next()?.parse().ok()?;
    let frac = parts.next().unwrap_or("");
    if !frac.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let mut f: String = frac.chars().take(3).collect();
    while f.len() < 3 {
        f.push('0');
    }
    let v = whole
        .checked_mul(1000)?
        .checked_add(f.parse::<i64>().ok()?)?;
    Some(if neg { -v } else { v })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kj_and_cal() {
        assert_eq!(kj_to_cal(4184), 1000);
        assert_eq!(kj_to_cal(2), 0);
        assert_eq!(kj_to_cal(3), 1);
        assert_eq!(cal_to_kj(2000), 8368);
        assert_eq!(energy_text(5320, Energy::Cal, true), "1,272");
        assert_eq!(energy_text(5320, Energy::Kj, false), "5320");
    }

    #[test]
    fn rounding() {
        assert_eq!(grams_text(Some(9_949)), "9.9");
        assert_eq!(grams_text(Some(9_950)), "10.0");
        assert_eq!(grams_text(Some(10_499)), "10");
        assert_eq!(grams_text(Some(0)), "0.0");
        assert_eq!(mg_text(None), "–");
        assert_eq!(litres_text(2500), "2.5");
        assert_eq!(kg_text(82_449), "82.4");
        assert_eq!(kg_text(-600), "-0.6");
        assert_eq!(duration_text(432), "7 h 12 min");
        assert_eq!(duration_text(480), "8 h");
        assert_eq!(duration_text(35), "35 min");
        assert_eq!(thousands(-12345, true), "-12,345");
        assert_eq!(thousands(999, true), "999");
    }

    #[test]
    fn typed_numbers() {
        assert_eq!(read_thousandths("82.4"), Some(82_400));
        assert_eq!(read_thousandths("2,500"), Some(2_500_000));
        assert_eq!(read_thousandths("-1.25"), Some(-1_250));
        assert_eq!(read_thousandths("1.2345"), Some(1_234));
        assert_eq!(read_thousandths("abc"), None);
        assert_eq!(read_thousandths(""), None);
        assert_eq!(read_thousandths("1.x"), None);
    }

    #[test]
    fn litres_as_drunk() {
        assert_eq!(litres_exact(250), "0.25");
        assert_eq!(litres_exact(1400), "1.4");
        assert_eq!(litres_exact(2000), "2.0");
        assert_eq!(litres_exact(330), "0.33");
    }
}
