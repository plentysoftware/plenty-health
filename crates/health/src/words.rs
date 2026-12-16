//! Plenty Health's words (`words/en.json`, plain Australian English). Every word the engine or the app gives a person
//! comes from here. `%1$s`, `%2$s`… are filled in order.
//!
//! ```
//! assert_eq!(health::words::fill("hl_ml_to_go", &["1,100"]), "1,100 mL to go");
//! ```

use std::collections::HashMap;
use std::sync::OnceLock;

fn table() -> &'static HashMap<String, String> {
    static T: OnceLock<HashMap<String, String>> = OnceLock::new();
    T.get_or_init(|| {
        serde_json::from_str::<serde_json::Value>(include_str!("../words/en.json"))
            .ok()
            .and_then(|v| v.get("words").and_then(|w| w.as_object()).cloned())
            .map(|o| {
                o.into_iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_string())))
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// Whether there's a word for `key`.
pub fn has(key: &str) -> bool {
    table().contains_key(key)
}

/// A word by its key. A missing key gives the key itself (a mistake a test catches, never a crash).
pub fn w(key: &str) -> String {
    table().get(key).cloned().unwrap_or_else(|| key.to_string())
}

/// A word with its blanks filled: `%1$s` is the first, `%2$s` the second…
pub fn fill(key: &str, args: &[&str]) -> String {
    let mut s = w(key);
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("%{}$s", i + 1), a);
    }
    s
}

/// Every key (for tests and the app's checks).
pub fn keys() -> Vec<String> {
    let mut k: Vec<String> = table().keys().cloned().collect();
    k.sort();
    k
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_file_reads() {
        assert!(keys().len() > 100);
        assert!(keys()
            .iter()
            .all(|k| k.starts_with("hl_") || k.starts_with("app_")));
        assert_eq!(w("no_such_word"), "no_such_word");
    }

    /// The rule (handover §1 and §8.11): Health records and shows, it never advises. No word names a dose, "safe
    /// days" or a chance of pregnancy.
    #[test]
    fn no_word_advises() {
        let allowed: [&str; 0] = [];
        for k in keys() {
            let v = w(&k).to_lowercase();
            if v.contains("dose") || v.contains("dosage") {
                assert!(allowed.contains(&k.as_str()), "{k} names a dose: {v}");
            }
            for advice in [
                "you should",
                "too much",
                "too little",
                "not enough",
                "is normal",
                "is healthy",
                "on track",
                "safe days",
                "chance of pregnancy",
            ] {
                assert!(!v.contains(advice), "{k} sounds like advice: {v}");
            }
        }
    }

    #[test]
    fn plain_words_people_not_users() {
        for k in keys() {
            let v = w(&k).to_lowercase();
            assert!(!v.contains(" user"), "{k}: say people");
            assert!(!v.contains("error code"), "{k}");
        }
    }
}
