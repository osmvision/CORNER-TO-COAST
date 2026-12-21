//! The life campaign's data: life storylets and endings. See docs/life-campaign.md.

use crate::player::{Situation, Stage, Stat};
use crate::world::Text;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// How a campaign can end. Checked from the top priority down; the first that fits is the one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ending {
    pub id: String,
    pub title: Text,
    /// The newspaper's last front page.
    pub body: Text,
    /// Short epilogue lines: what became of the people and the block.
    #[serde(default)]
    pub epilogue: Vec<Text>,
    /// An early ending (death, life in prison, walking away) rather than a full campaign end.
    #[serde(default)]
    pub early: bool,
    #[serde(default)]
    pub priority: i32,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default)]
    pub lacks: Vec<String>,
    #[serde(default)]
    pub stages: Vec<Stage>,
    #[serde(default)]
    pub at_least: Vec<(Stat, i64)>,
    #[serde(default)]
    pub at_most: Vec<(Stat, i64)>,
}

/// Every life storylet: the early life (to 1986) and the late life (from 1986).
pub fn life_events() -> &'static [Situation] {
    static CATALOG: OnceLock<Vec<Situation>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let mut all: Vec<Situation> = ron::from_str(include_str!("../../../data/life_early.ron"))
            .expect("data/life_early.ron is valid");
        let late: Vec<Situation> = ron::from_str(include_str!("../../../data/life_late.ron"))
            .expect("data/life_late.ron is valid");
        all.extend(late);
        all
    })
}

pub fn endings() -> &'static [Ending] {
    static CATALOG: OnceLock<Vec<Ending>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        ron::from_str(include_str!("../../../data/endings.ron")).expect("data/endings.ron is valid")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn life_data_parses_with_unique_ids() {
        let mut ids = HashSet::new();
        for s in crate::player::situations().iter().chain(life_events()) {
            assert!(ids.insert(s.id.clone()), "duplicate storylet id {}", s.id);
            assert!(!s.choices.is_empty(), "{} has no choices", s.id);
        }
        for s in life_events() {
            if let Some(next) = s.choices.iter().find_map(|c| c.next.as_ref()) {
                assert!(ids.contains(next), "{} leads to unknown {next}", s.id);
            }
        }
        let mut ends = HashSet::new();
        for e in endings() {
            assert!(ends.insert(e.id.clone()), "duplicate ending id {}", e.id);
        }
    }

    /// The game prints story text as it is written: *emphasis* would show its asterisks.
    #[test]
    fn story_text_has_no_markdown() {
        for (file, text) in [
            ("life_early", include_str!("../../../data/life_early.ron")),
            ("life_late", include_str!("../../../data/life_late.ron")),
            ("endings", include_str!("../../../data/endings.ron")),
            ("situations", include_str!("../../../data/situations.ron")),
        ] {
            let bad: Vec<_> = (text.lines().enumerate())
                .filter(|(_, l)| !l.trim_start().starts_with("//") && l.contains('*'))
                .map(|(n, _)| n + 1)
                .collect();
            assert!(bad.is_empty(), "{file}.ron, lines {bad:?}");
        }
    }
}
