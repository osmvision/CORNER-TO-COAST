//! Echoes: a choice the game would otherwise forget comes back weeks or years later, quoted with
//! its year. `data/echoes.ron` holds one per choice flag that no story card or ending reads.
//! What is still owed when a life ends closes the last page (`Life::afterword`).

use crate::player::{PEffect, Player, Situation, Tone, situation};
use crate::progress::EventKind;
use crate::world::Text;
use crate::{TICKS_PER_WEEK, date_at};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// Weeks between two echoes, so each one lands on its own.
const GAP_WEEKS: u64 = 5;
/// Lines an ending adds for what never came back in time.
const AFTERWORD: usize = 4;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Echo {
    /// The choice flag it answers, or `card/index` for a choice that sets none.
    pub on: String,
    /// Never said once one of these is true: the person it speaks of has died.
    #[serde(default)]
    pub lacks: Vec<String>,
    /// Who brings it back: a cast id, or empty for the narrator.
    #[serde(default)]
    pub by: String,
    /// Weeks to wait, at the least.
    pub wait: u64,
    #[serde(default)]
    pub tone: Tone,
    #[serde(default)]
    pub effects: Vec<PEffect>,
    pub text: Text,
}

/// A choice that has yet to come back.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Owed {
    pub flag: String,
    /// The card and the choice, to quote it.
    pub card: String,
    pub pick: usize,
    pub made: u64,
    pub due: u64,
}

pub fn echoes() -> &'static [Echo] {
    static CATALOG: OnceLock<Vec<Echo>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        ron::from_str(include_str!("../../../data/echoes.ron")).expect("data/echoes.ron is valid")
    })
}

fn echo(flag: &str) -> Option<&'static Echo> {
    echoes().iter().find(|e| e.on == flag)
}

impl Player {
    /// Remembers the choice just made, for each of its flags that has an echo.
    pub(crate) fn owe_echoes(&mut self, tick: u64, s: &Situation, pick: usize) {
        let own = format!("{}/{pick}", s.id);
        for flag in s.choices[pick].flags.iter().chain([&own]) {
            let Some(e) = echo(flag) else { continue };
            if self.life.echoes.iter().any(|o| o.flag == *flag) || self.life.echoed.contains(flag) {
                continue;
            }
            self.life.echoes.push(Owed {
                flag: flag.clone(),
                card: s.id.clone(),
                pick,
                made: tick,
                due: tick + e.wait * TICKS_PER_WEEK,
            });
        }
    }

    /// Brings one old choice back, when nothing more pressing is going on.
    pub(crate) fn echo_tick(&mut self, tick: u64) {
        if self.campaign_over()
            || self.in_prison()
            || self.life.regent.is_some()
            || self.life.fallen.is_some()
            || self.threat_at_door()
            || tick < self.life.echo_at + GAP_WEEKS * TICKS_PER_WEEK
        {
            return;
        }
        // The one that has waited longest past its time comes first.
        let Some(i) = (0..self.life.echoes.len())
            .filter(|&i| self.life.echoes[i].due <= tick)
            .min_by_key(|&i| self.life.echoes[i].due)
        else {
            return;
        };
        let o = self.life.echoes.remove(i);
        let Some(e) = echo(&o.flag).filter(|e| self.can_echo(e)) else {
            return;
        };
        self.life.echo_at = tick;
        self.life.echoed.push(o.flag.clone());
        self.apply(tick, &e.effects);
        self.headline(2, e.text.clone());
        self.note(tick, e.text.clone(), e.tone);
        let quote = situation(&o.card)
            .and_then(|s| s.choices.get(o.pick))
            .map(|c| self.says(&c.label))
            .unwrap_or_else(|| Text {
                en: String::new(),
                fr: String::new(),
            });
        let said = self.says(&self.name_corner(e.text.clone()));
        let kind = EventKind::Echo {
            year: date_at(o.made).year,
            who: e.by.clone(),
            choice: quote,
            text: said,
            tone: e.tone,
        };
        self.event(tick, kind);
    }

    /// When each choice still owed would come back at the earliest, one after the other. For the
    /// calendar, which marks the week and never says what it is.
    pub(crate) fn echoes_ahead(&self, tick: u64) -> Vec<u64> {
        let mut due: Vec<u64> = (self.life.echoes.iter())
            .filter(|o| echo(&o.flag).is_some_and(|e| self.can_echo(e)))
            .map(|o| o.due)
            .collect();
        due.sort_unstable();
        let mut free = (self.life.echo_at + GAP_WEEKS * TICKS_PER_WEEK).max(tick + 1);
        for d in &mut due {
            *d = free.max(*d);
            free = *d + GAP_WEEKS * TICKS_PER_WEEK;
        }
        due
    }

    /// The people it needs are still alive.
    fn can_echo(&self, e: &Echo) -> bool {
        let gone = match e.by.as_str() {
            "" => None,
            "marcus" => Some("odell_dead".to_owned()),
            by => Some(format!("{by}_dead")),
        };
        !e.lacks.iter().chain(&gone).any(|f| self.has_flag(f))
    }

    /// The life is over: what it still owed closes the last page, newest choices first.
    pub(crate) fn close_echoes(&mut self) {
        let owed = std::mem::take(&mut self.life.echoes);
        self.life.afterword = owed
            .iter()
            .rev()
            .filter_map(|o| echo(&o.flag))
            .filter(|e| self.can_echo(e))
            .take(AFTERWORD)
            .map(|e| self.says(&self.name_corner(e.text.clone())))
            .collect();
    }

    /// An heir answers for the name, not for every small thing the last one did.
    pub(crate) fn drop_echoes(&mut self) {
        self.life.echoes.clear();
        self.life.echoed.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::situations;
    use crate::{RAID_DOOR, endings, life_events};
    use std::collections::BTreeSet;

    fn cards() -> impl Iterator<Item = &'static Situation> {
        situations().iter().chain(life_events())
    }

    /// Every flag a card, a choice or an ending looks at, plus those named in the engine's code.
    fn read_somewhere() -> BTreeSet<String> {
        let mut read = BTreeSet::new();
        for s in cards() {
            read.extend(s.requires.iter().chain(&s.lacks).cloned());
            for c in &s.choices {
                read.extend(c.requires.iter().chain(&c.lacks).cloned());
            }
        }
        for e in endings() {
            read.extend(e.requires.iter().chain(&e.lacks).cloned());
        }
        let src = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        for f in std::fs::read_dir(src).expect("the engine's source") {
            let code = std::fs::read_to_string(f.expect("a file").path()).expect("readable");
            for (i, word) in code.split('"').enumerate() {
                if i % 2 == 1 {
                    read.insert(word.to_owned());
                }
            }
        }
        read
    }

    #[test]
    fn no_choice_is_forgotten() {
        let read = read_somewhere();
        let mut lost = BTreeSet::new();
        for s in cards() {
            for c in &s.choices {
                for f in &c.flags {
                    let special = f.starts_with("family_name") || f.starts_with("betrayed:");
                    if !special && !read.contains(f) && echo(f).is_none() {
                        lost.insert(format!("{} ({})", f, s.id));
                    }
                }
            }
        }
        assert!(lost.is_empty(), "nothing ever recalls: {lost:#?}");
    }

    #[test]
    fn every_echo_answers_a_real_choice() {
        let mut keys = BTreeSet::new();
        for s in cards() {
            for (i, c) in s.choices.iter().enumerate() {
                keys.extend(c.flags.iter().cloned());
                keys.insert(format!("{}/{i}", s.id));
            }
        }
        let mut seen = BTreeSet::new();
        for e in echoes() {
            assert!(keys.contains(&e.on), "{} answers nothing", e.on);
            assert!(seen.insert(&e.on), "{} is there twice", e.on);
            assert!((10..=120).contains(&e.wait), "{} waits {}", e.on, e.wait);
            for x in [&e.text.en, &e.text.fr] {
                let words = x.split_whitespace().count();
                assert!((8..=60).contains(&words), "{}: {words} words", e.on);
                assert!(!x.contains("**") && !x.contains('_'), "{}: {x}", e.on);
            }
        }
    }

    fn someone() -> Player {
        Player {
            life: crate::campaign::Life {
                echo_at: 0,
                ..Default::default()
            },
            ..Player::default()
        }
    }

    #[test]
    fn a_choice_comes_back_once_with_its_year_and_words() {
        let mut p = someone();
        let s = situation("s16_window_who").expect("the brick");
        let i = (s.choices.iter())
            .position(|c| c.flags.iter().any(|f| f == "told_on_petey"))
            .expect("tell Brody");
        p.owe_echoes(10, s, i);
        p.owe_echoes(11, s, i);
        assert_eq!(
            p.life
                .echoes
                .iter()
                .filter(|o| o.flag == "told_on_petey")
                .count(),
            1
        );
        let due = p.life.echoes[0].due;
        p.echo_tick(due - 1);
        assert!(p.events.is_empty());
        // Nothing comes back while a raid is at the door.
        p.situation = Some(RAID_DOOR.into());
        p.echo_tick(due);
        assert!(p.events.is_empty());
        p.situation = None;
        p.echo_tick(due);
        let EventKind::Echo { year, choice, .. } = &p.events[0].kind else {
            panic!("an echo");
        };
        assert_eq!((*year, choice), (1980, &s.choices[i].label));
        p.life.echoes.clear();
        p.owe_echoes(due, s, i);
        assert!(p.life.echoes.iter().all(|o| o.flag != "told_on_petey"));
    }

    #[test]
    fn what_never_came_back_closes_the_last_page() {
        let mut p = someone();
        let s = situation("s16_window_who").expect("the brick");
        p.owe_echoes(10, s, 0);
        let owed = p.life.echoes.len();
        p.set_ending(20, "x");
        assert_eq!(p.life.afterword.len(), owed.min(AFTERWORD));
        assert!(p.life.echoes.is_empty());
    }
}
