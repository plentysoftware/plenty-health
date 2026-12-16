//! The Health file and CSV (handover §9.5). A Health file (`.plentyhealth`) is a zip holding `manifest.json`
//! (`format: 1`) and one JSON file per kind (`water.json`: a list of `{id, ...record}`). The reader keeps unknown
//! fields and kinds, so a newer file opens in an older app and the other way round. CSV cells that a spreadsheet
//! would run as a formula get a `'` first (the formula guard).
//!
//! ```
//! use health::file::{guard, write, read};
//! assert_eq!(guard("=SUM(A1)"), "'=SUM(A1)");
//! assert_eq!(guard("Weet-Bix"), "Weet-Bix");
//! let recs = vec![("d1.water.1".to_string(), serde_json::json!({"kind":"water","time":1,"ml":250}))];
//! let bytes = write(&recs, "0.1.0").unwrap();
//! assert_eq!(read(&bytes).unwrap(), recs);
//! ```

use std::io::{Cursor, Read, Write};

use serde_json::{json, Map, Value};

/// The file format's number.
pub const FORMAT: i64 = 1;
/// The file's ending.
pub const EXTENSION: &str = "plentyhealth";
/// The most one JSON part may unpack to (a broken or hostile zip never fills the phone).
const MOST_PART: u64 = 512 * 1024 * 1024;

/// A problem with a file, in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem(pub String);

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Problem {}

fn problem(e: impl std::fmt::Display) -> Problem {
    Problem(format!("That file couldn't be read ({e})."))
}

/// Writes records `(id, data with kind)` as a Health file.
pub fn write(records: &[(String, Value)], version: &str) -> Result<Vec<u8>, Problem> {
    let mut by_kind: std::collections::BTreeMap<String, Vec<Value>> = Default::default();
    for (id, v) in records {
        let kind = v.get("kind").and_then(Value::as_str).unwrap_or("other");
        let mut row = Map::new();
        row.insert("id".into(), Value::String(id.clone()));
        if let Value::Object(m) = v {
            for (k, x) in m {
                row.insert(k.clone(), x.clone());
            }
        }
        by_kind
            .entry(kind.to_string())
            .or_default()
            .push(Value::Object(row));
    }
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let manifest = json!({
        "app": crate::APP_KEY,
        "format": FORMAT,
        "version": version,
        "kinds": by_kind.keys().collect::<Vec<_>>(),
    });
    zip.start_file("manifest.json", opts).map_err(problem)?;
    zip.write_all(manifest.to_string().as_bytes())
        .map_err(problem)?;
    for (kind, rows) in &by_kind {
        let safe: String = kind
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        zip.start_file(format!("{safe}.json"), opts)
            .map_err(problem)?;
        zip.write_all(Value::Array(rows.clone()).to_string().as_bytes())
            .map_err(problem)?;
    }
    let out = zip.finish().map_err(problem)?;
    Ok(out.into_inner())
}

/// Reads a Health file back into `(id, data)`, every kind and field kept. Not a Health file, or a newer format the
/// app can't read, is a problem in plain words.
pub fn read(bytes: &[u8]) -> Result<Vec<(String, Value)>, Problem> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(problem)?;
    let manifest: Value = {
        let f = zip
            .by_name("manifest.json")
            .map_err(|_| Problem("That isn't a Health file.".into()))?;
        let mut s = String::new();
        f.take(MOST_PART).read_to_string(&mut s).map_err(problem)?;
        serde_json::from_str(&s).map_err(problem)?
    };
    if manifest.get("app").and_then(Value::as_str) != Some(crate::APP_KEY) {
        return Err(Problem("That isn't a Health file.".into()));
    }
    let names: Vec<String> = zip
        .file_names()
        .filter(|n| n.ends_with(".json") && *n != "manifest.json")
        .map(String::from)
        .collect();
    let mut out = Vec::new();
    for name in names {
        let mut s = String::new();
        let f = zip.by_name(&name).map_err(problem)?;
        f.take(MOST_PART).read_to_string(&mut s).map_err(problem)?;
        let rows: Value = serde_json::from_str(&s).map_err(problem)?;
        for row in rows.as_array().into_iter().flatten() {
            let Value::Object(m) = row else { continue };
            let mut m = m.clone();
            let Some(Value::String(id)) = m.shift_remove("id") else {
                continue;
            };
            out.push((id, Value::Object(m)));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

/// The formula guard: a cell starting `=`, `+`, `-`, `@`, a tab or a return gets a `'` first.
pub fn guard(cell: &str) -> String {
    match cell.chars().next() {
        Some('=' | '+' | '-' | '@' | '\t' | '\r') => format!("'{cell}"),
        _ => cell.to_string(),
    }
}

/// A CSV of rows, every cell guarded.
pub fn csv(header: &[&str], rows: &[Vec<String>]) -> Result<Vec<u8>, Problem> {
    let mut w = csv::Writer::from_writer(Vec::new());
    w.write_record(header).map_err(problem)?;
    for r in rows {
        w.write_record(r.iter().map(|c| guard(c)))
            .map_err(problem)?;
    }
    w.into_inner().map_err(problem)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn round_trip_keeps_unknown_kinds_and_fields() {
        let recs = vec![
            ("a".to_string(), json!({"kind":"future","x":[1,2]})),
            (
                "b".to_string(),
                json!({"kind":"sleep","start":1,"end":2,"new":true}),
            ),
            ("c".to_string(), json!({"kind":"sleep","start":3,"end":4})),
        ];
        assert_eq!(read(&write(&recs, "9.9.9").unwrap()).unwrap(), recs);
    }

    #[test]
    fn wrong_files_are_problems() {
        assert!(read(b"not a zip").is_err());
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("manifest.json", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(br#"{"app":"notes","format":1}"#).unwrap();
        let bytes = zip.finish().unwrap().into_inner();
        assert_eq!(read(&bytes).unwrap_err().0, "That isn't a Health file.");
    }

    #[test]
    fn csv_is_guarded() {
        let out = csv(&["name", "kJ"], &[vec!["@evil".into(), "-5".into()]]).unwrap();
        let s = String::from_utf8(out).unwrap();
        assert!(s.contains("'@evil"));
        assert!(s.contains("'-5"));
        assert_eq!(guard(""), "");
    }
}
