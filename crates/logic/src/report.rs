//! The cycle report (handover §7.9 "Make a cycle report" and §8.11): a PDF made on the phone with Plenty Core's PDF
//! piece and handed to the share sheet. The cycles in the range (the last 3, 6 or 12) with their start, length and
//! period length; the averages; how you felt and your mood by how many days; the "estimates" note. Sex and notes
//! are in it only when ticked. It goes only where the person sends it.

use health::cycle::{cycles, Logged};
use health::day::{days_between, key, parse_key};
use health::model::CycleDay;
use jiff::civil::Date;
use plenty_pdf::document::{write, Block, Doc};

use crate::forms::{FEELINGS, MOODS};
use crate::view::month_name;
use crate::{fill, w};

/// The ranges offered: the last 3, 6 or 12 cycles.
pub const RANGES: [usize; 3] = [3, 6, 12];

/// What goes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choice {
    /// How many cycles, back from the one going now.
    pub cycles: usize,
    /// Sex logged.
    pub sex: bool,
    /// Notes.
    pub notes: bool,
}

/// "3 September 2026".
fn long_day(d: Date) -> String {
    format!("{} {} {}", d.day(), month_name(d.month()), d.year())
}

fn word_of(list: &[(&str, &str)], v: &str) -> String {
    list.iter()
        .find(|(k, _)| *k == v)
        .map(|(_, word)| w(word))
        .unwrap_or_else(|| v.to_string())
}

/// Counts, most days first (then by name).
fn counted(days: &[&CycleDay], pick: impl Fn(&CycleDay) -> Vec<String>) -> Vec<(String, usize)> {
    let mut n: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for d in days {
        let mut seen = pick(*d);
        seen.sort();
        seen.dedup();
        for v in seen {
            *n.entry(v).or_insert(0) += 1;
        }
    }
    let mut v: Vec<(String, usize)> = n.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v
}

/// "5 days", "1 day".
fn days_text(n: i64) -> String {
    if n == 1 {
        w("hl_report_day_one")
    } else {
        fill("hl_report_days", &[&n.to_string()])
    }
}

fn mean(v: &[i64]) -> Option<i64> {
    let n = i64::try_from(v.len()).ok().filter(|n| *n > 0)?;
    Some((v.iter().sum::<i64>() + n / 2) / n)
}

/// The report's document; the problem in words when there's no period logged yet.
pub fn document(days: &[CycleDay], choice: Choice, today: Date) -> Result<Doc, String> {
    let logged: Vec<Logged> = days
        .iter()
        .filter_map(|c| {
            Some(Logged {
                date: parse_key(&c.date)?,
                flow: c.flow.clone().unwrap_or_else(|| "none".into()),
                test: c.ovulation_test.clone().unwrap_or_default(),
            })
        })
        .collect();
    let all = cycles(&logged);
    let shown: Vec<_> = all
        .iter()
        .skip(all.len().saturating_sub(choice.cycles.max(1)))
        .copied()
        .collect();
    let first = shown
        .first()
        .map(|c| c.start)
        .ok_or_else(|| w("hl_report_none"))?;
    let mut blocks = vec![Block::Paragraph {
        text: fill(
            "hl_report_range",
            &[
                &long_day(first),
                &long_day(today),
                &choice.cycles.to_string(),
            ],
        ),
    }];
    // the cycles
    blocks.push(Block::Heading {
        level: 2,
        text: w("hl_report_cycles"),
    });
    blocks.push(Block::Row {
        head: true,
        cells: vec![
            w("hl_report_started"),
            w("hl_report_length"),
            w("hl_report_period"),
        ],
    });
    for c in &shown {
        let length = match c.length {
            Some(n) => days_text(n),
            None => fill(
                "hl_report_going",
                &[&(days_between(c.start, today) + 1).to_string()],
            ),
        };
        blocks.push(Block::Row {
            head: false,
            cells: vec![long_day(c.start), length, days_text(c.period)],
        });
    }
    // the averages, from the complete cycles shown
    let done: Vec<_> = shown.iter().filter(|c| c.length.is_some()).collect();
    let lengths: Vec<i64> = done.iter().filter_map(|c| c.length).collect();
    let periods: Vec<i64> = done.iter().map(|c| c.period).collect();
    blocks.push(Block::Heading {
        level: 2,
        text: w("hl_report_average"),
    });
    blocks.push(Block::Paragraph {
        text: match (mean(&lengths), mean(&periods)) {
            (Some(l), Some(p)) => fill(
                "hl_report_average_line",
                &[&l.to_string(), &p.to_string(), &done.len().to_string()],
            ),
            _ => w("hl_report_average_none"),
        },
    });
    // the days in the range: how you felt and mood, by how many days
    let (from, to) = (key(first), key(today));
    let mut in_range: Vec<&CycleDay> = days
        .iter()
        .filter(|d| d.date.as_str() >= from.as_str() && d.date.as_str() <= to.as_str())
        .collect();
    in_range.sort_by(|a, b| a.date.cmp(&b.date));
    for (title, list) in [
        (
            w("hl_how_feel"),
            counted(&in_range, |d| {
                d.feelings.iter().map(|f| word_of(&FEELINGS, f)).collect()
            }),
        ),
        (
            w("hl_mood"),
            counted(&in_range, |d| {
                d.mood.iter().map(|m| word_of(&MOODS, m)).collect()
            }),
        ),
    ] {
        if list.is_empty() {
            continue;
        }
        blocks.push(Block::Heading {
            level: 2,
            text: title,
        });
        for (name, n) in list {
            blocks.push(Block::Item {
                depth: 0,
                marker: "•".into(),
                text: if n == 1 {
                    fill("hl_report_count_one", &[&name])
                } else {
                    fill("hl_report_count", &[&name, &n.to_string()])
                },
                done: false,
            });
        }
    }
    let day_of = |d: &CycleDay| {
        parse_key(&d.date)
            .map(long_day)
            .unwrap_or_else(|| d.date.clone())
    };
    if choice.sex {
        let sex: Vec<Block> = in_range
            .iter()
            .filter_map(|d| {
                let s = d.sex.as_deref().filter(|s| !s.is_empty())?;
                let word = match s {
                    "protected" => w("hl_protected"),
                    "unprotected" => w("hl_unprotected"),
                    other => other.to_string(),
                };
                Some(Block::Item {
                    depth: 0,
                    marker: "•".into(),
                    text: format!("{} · {word}", day_of(d)),
                    done: false,
                })
            })
            .collect();
        if !sex.is_empty() {
            blocks.push(Block::Heading {
                level: 2,
                text: w("hl_sex_logged"),
            });
            blocks.extend(sex);
        }
    }
    if choice.notes {
        let notes: Vec<Block> = in_range
            .iter()
            .filter(|d| !d.notes.trim().is_empty())
            .map(|d| Block::Item {
                depth: 0,
                marker: "•".into(),
                text: format!("{}: {}", day_of(d), d.notes.trim()),
                done: false,
            })
            .collect();
        if !notes.is_empty() {
            blocks.push(Block::Heading {
                level: 2,
                text: w("hl_notes"),
            });
            blocks.extend(notes);
        }
    }
    blocks.push(Block::Rule);
    blocks.push(Block::Paragraph {
        text: w("hl_cycle_info"),
    });
    blocks.push(Block::Paragraph {
        text: fill("hl_report_made", &[&long_day(today)]),
    });
    Ok(Doc {
        title: w("hl_report_title"),
        blocks,
    })
}

/// The report as a PDF.
pub fn pdf(days: &[CycleDay], choice: Choice, today: Date) -> Result<Vec<u8>, String> {
    let doc = document(days, choice, today)?;
    write(&doc).map_err(|p| p.words().to_string())
}

/// The file's name: `plenty-health-cycle-report-2026-12-17.pdf`.
pub fn file_name(today: Date) -> String {
    format!("plenty-health-cycle-report-{}.pdf", key(today))
}

#[cfg(test)]
mod tests {
    use super::*;
    use health::day::add_days;
    use jiff::civil::date;

    fn day(d: Date, flow: &str) -> CycleDay {
        CycleDay {
            date: key(d),
            flow: Some(flow.into()),
            ..CycleDay::default()
        }
    }

    fn logged() -> Vec<CycleDay> {
        let mut v = Vec::new();
        for (m, d) in [(9, 3), (10, 1), (10, 29), (11, 27)] {
            for i in 0..5 {
                v.push(day(add_days(date(2026, m, d), i), "medium"));
            }
        }
        if let Some(d) = v.get_mut(1) {
            d.feelings = vec!["cramps".into(), "headache".into()];
            d.sex = Some("protected".into());
            d.notes = "a private note".into();
        }
        if let Some(d) = v.get_mut(6) {
            d.feelings = vec!["cramps".into(), "my own word".into()];
            d.mood = vec!["calm".into()];
        }
        v
    }

    fn text(doc: &Doc) -> String {
        doc.blocks
            .iter()
            .map(|b| match b {
                Block::Paragraph { text } | Block::Heading { text, .. } => text.clone(),
                Block::Item { text, .. } => text.clone(),
                Block::Row { cells, .. } => cells.join(" | "),
                _ => String::new(),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn the_last_cycles_with_averages_and_counts() {
        let c = Choice {
            cycles: 3,
            sex: false,
            notes: false,
        };
        let doc = document(&logged(), c, date(2026, 12, 17)).unwrap();
        let t = text(&doc);
        // three cycles: 1 October, 29 October, 27 November (going)
        assert!(!t.contains("3 September 2026 |"), "{t}");
        assert!(t.contains("1 October 2026 | 28 days | 5 days"), "{t}");
        assert!(
            t.contains("27 November 2026 | going, day 21 | 5 days"),
            "{t}"
        );
        assert!(
            t.contains("Cycle 29 days · period 5 days, from 2 complete cycles"),
            "{t}"
        );
        assert!(t.contains("Don't use them as contraception"));
        // sex and notes stay out unless ticked
        assert!(!t.contains("private note"));
        assert!(!t.contains("Protected"));
    }

    #[test]
    fn feelings_moods_sex_and_notes_when_ticked() {
        let c = Choice {
            cycles: 12,
            sex: true,
            notes: true,
        };
        let doc = document(&logged(), c, date(2026, 12, 17)).unwrap();
        let t = text(&doc);
        assert!(t.contains("3 September 2026 | 28 days | 5 days"), "{t}");
        assert!(t.contains(&format!("{} · 2 days", w("hl_f_cramps"))), "{t}");
        assert!(t.contains("my own word · 1 day"), "{t}");
        assert!(t.contains(&format!("{} · 1 day", w("hl_m_calm"))), "{t}");
        assert!(t.contains("4 September 2026 · Protected"), "{t}");
        assert!(t.contains("4 September 2026: a private note"), "{t}");
        let pdf = pdf(&logged(), c, date(2026, 12, 17)).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        assert_eq!(
            file_name(date(2026, 12, 17)),
            "plenty-health-cycle-report-2026-12-17.pdf"
        );
    }

    #[test]
    fn nothing_logged_says_so() {
        let c = Choice {
            cycles: 6,
            sex: false,
            notes: false,
        };
        assert_eq!(
            document(&[], c, date(2026, 12, 17)),
            Err(w("hl_report_none"))
        );
    }
}
