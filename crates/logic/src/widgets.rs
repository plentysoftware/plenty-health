//! The home-screen widgets (handover §5.20): Today (the rings' three lines), Water (amount and goal, with a tap to
//! add the first drink) and Steps, and the Add water tile's line. Words only: the shell draws them from the app's
//! layouts, in the style chosen in Make it yours.

use crate::keep::Kept;
use crate::phone::{tz, Phone};
use crate::view::Ctx;
use crate::{fill, w};

/// What a widget says.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Said {
    /// The title line.
    pub title: String,
    /// Up to three lines.
    pub lines: Vec<String>,
    /// Each line's bar, 0 to 1000.
    pub bars: Vec<i32>,
    /// The tap-to-add button's words ("" for none).
    pub button: String,
}

/// The widget `which` (`today`, `water`, `steps`).
pub fn said(k: &Kept, phone: &dyn Phone, which: &str) -> Said {
    let zone = tz(phone);
    let me = k.me();
    let snap = crate::snap::Snap::read(k, &me);
    let device = k.state.device.clone();
    let cx = Ctx {
        snap: &snap,
        s: &k.settings,
        now: phone.now(),
        tz: &zone,
        energy: health::units::Energy::Kj,
        device: &device,
        marks: true,
    };
    let d = cx.today();
    let per = |f: f64| (f.clamp(0.0, 1.0) * 1000.0) as i32;
    match which {
        "water" => {
            let (ml, _) = crate::view::water(&cx, d);
            let goal = cx.goal("goal.water_ml", d);
            let first = snap
                .drinks
                .first()
                .map(|(_, x)| x.default_ml)
                .unwrap_or(250);
            Said {
                title: w("hl_water"),
                lines: vec![fill("hl_water_card", &[&cx.n(ml), &cx.n(goal)])
                    .replace(&format!("{} · ", w("hl_water")), "")],
                bars: vec![per(ml as f64 / goal.max(1) as f64)],
                button: fill("hl_add_ml", &[&first.to_string()]),
            }
        }
        "steps" => {
            let (_, total, _) = crate::view::steps(&cx, d);
            let goal = cx.goal("goal.steps", d);
            Said {
                title: w("hl_steps"),
                lines: vec![format!("{} / {}", cx.n(total), cx.n(goal))],
                bars: vec![per(total as f64 / goal.max(1) as f64)],
                button: String::new(),
            }
        }
        _ => {
            let mut s = Said {
                title: w("hl_today"),
                ..Said::default()
            };
            for r in k.settings.list("today.rings").iter().take(3) {
                if let Some((f, _, words)) = crate::view::ring_for(&cx, r, d) {
                    s.lines.push(words);
                    s.bars.push(per(f));
                }
            }
            s
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::act::tests::{Fake, NOW};

    #[test]
    fn widgets_say_the_day() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path(), NOW);
        let mut k = Kept::open(dir.path()).unwrap();
        crate::act::first_drink(&mut k, &phone).unwrap();
        let water = said(&k, &phone, "water");
        assert_eq!(water.lines, ["250 of 2,500 mL"]);
        assert_eq!(water.bars, [100]);
        assert_eq!(said(&k, &phone, "today").lines.len(), 3);
        assert_eq!(said(&k, &phone, "steps").lines, ["0 / 8,000"]);
    }
}
