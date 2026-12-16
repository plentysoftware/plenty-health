//! The Screens check's made-up person, written the way the app keeps things (CI only, never on a real phone): reads
//! a seed as JSON on stdin and fills a fresh folder with it, the records in Plenty Core's store (`<dir>/store`) and
//! the app's own files beside it. `tools/screens_seed.sh` then puts the folder on the emulator as `files/rust`.
//!
//! ```text
//! python3 tools/screens_seed_data.py | cargo run --example screens_seed -- <dir>
//! {"files": {"<name>.json": {...}}, "records": [{"collection": "...", "id": "...", "data": {...}}]}
//! ```

use std::io::Read;
use std::path::Path;

use serde_json::Value;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::args().nth(1).ok_or("the folder to fill")?;
    let dir = Path::new(&dir);
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text)?;
    let seed: Value = serde_json::from_str(&text)?;
    std::fs::create_dir_all(dir)?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_millis() as i64;
    let store = plenty_store::Store::open(&dir.join("store"))?;
    let mut n = 0;
    for r in seed
        .get("records")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let s = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let data = r.get("data").cloned().unwrap_or(Value::Null);
        store.put(&s("collection"), &s("id"), data, now)?;
        n += 1;
    }
    drop(store);
    for (name, v) in seed
        .get("files")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        std::fs::write(dir.join(name), v.to_string())?;
    }
    println!("{n} made-up records in {}", dir.display());
    Ok(())
}
