//! Almost finished: the few things the player is closest to closing, each with a count and the one
//! thing to do next. Closing one is a moment of its own, and the next takes its place at once.

use serde::{Deserialize, Serialize};

use crate::book::{book_sets, pages};
use crate::hood::{Approach, Corner, Holder, corners, districts};
use crate::money::Spend;
use crate::nemesis::FOE_WEAK;
use crate::player::{CrewMember, PEffect, Player, Stage, Tone, Trait, tx};
use crate::progress::{EventKind, titles};
use crate::world::Text;
use crate::{CHILDHOOD_WEEKS, TICKS_PER_WEEK};

/// How many are shown at once.
const SHOWN: usize = 3;
/// A crew that covers everything has one of each.
const HANDS: [Trait; 3] = [Trait::Muscle, Trait::Smart, Trait::Driver];
const CREW_WHOLE: &str = "crew_whole";
const DISTRICT_REP: u32 = 20;
const CREW_REP: u32 = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GoalKind {
    District,
    Crew,
    Pages,
    Front,
    Title,
    Stage,
    Foe,
    Room,
}

/// Something almost done.
#[derive(Clone, Debug, PartialEq)]
pub struct Almost {
    pub kind: GoalKind,
    pub name: Text,
    /// What to do about it, in one short line.
    pub todo: Text,
    pub have: i64,
    pub need: i64,
    /// The corner to go to, if it is a place.
    pub corner: Option<String>,
}

impl Almost {
    pub fn percent(&self) -> i64 {
        (self.have * 100 / self.need.max(1)).clamp(0, 100)
    }

    /// One step from the end counts for more than its share.
    fn rank(&self) -> i64 {
        let one_left = self.need <= 4 && self.need - self.have == 1;
        self.percent() + if one_left { 25 } else { 0 }
    }
}

fn hands(crew: &[CrewMember]) -> usize {
    HANDS
        .iter()
        .filter(|t| crew.iter().any(|m| m.trait_ == **t))
        .count()
}

impl Player {
    /// The one to three things closest to being finished, nearest first.
    pub fn almost(&self, tick: u64) -> Vec<Almost> {
        if self.campaign_over() || self.in_first_night() || self.life.stage == Stage::LastChapter {
            return Vec::new();
        }
        let mut all: Vec<Almost> = [
            self.almost_district(),
            self.almost_crew(),
            self.almost_pages(),
            self.almost_front(),
            self.almost_title(),
            self.almost_stage(tick),
            self.almost_foe(),
            self.almost_room(),
        ]
        .into_iter()
        .flatten()
        .filter(|a| a.have < a.need)
        .collect();
        all.sort_by_key(|a| std::cmp::Reverse(a.rank()));
        all.truncate(SHOWN);
        all
    }

    fn almost_district(&self) -> Option<Almost> {
        districts()
            .iter()
            .filter_map(|d| {
                let all: Vec<&Corner> = corners().iter().filter(|c| c.district == d.id).collect();
                let missing: Vec<&&Corner> = all
                    .iter()
                    .filter(|c| self.holder(&c.id) != Holder::You)
                    .collect();
                let (need, left) = (all.len(), missing.len());
                if left == 0 || left == need {
                    return None;
                }
                let next = missing
                    .into_iter()
                    .max_by_key(|c| self.odds(&c.id, Approach::Force).chance)?;
                let (en, fr) = (&next.name.en, &next.name.fr);
                Some(Almost {
                    kind: GoalKind::District,
                    name: d.name.clone(),
                    todo: if self.settling > 0 {
                        tx(
                            format!(
                                "Next, {en}. Weeks before your crew is free: {}.",
                                self.settling
                            ),
                            format!(
                                "Ensuite, {fr}. Semaines avant que ton équipe soit libre : {}.",
                                self.settling
                            ),
                        )
                    } else if left == 1 {
                        tx(
                            format!("One corner left: {en}."),
                            format!("Il ne manque qu'un coin. {fr} : prends-le."),
                        )
                    } else {
                        tx(
                            format!("{left} corners left. Start with {en}."),
                            format!("Il manque {left} coins. {fr} : commence par là."),
                        )
                    },
                    have: (need - left) as i64,
                    need: need as i64,
                    corner: Some(next.id.clone()),
                })
            })
            .max_by_key(Almost::percent)
    }

    fn almost_crew(&self) -> Option<Almost> {
        if self.crew.is_empty() || self.flags.iter().any(|f| f == CREW_WHOLE) {
            return None;
        }
        // No room for another pair of hands yet: "recruit" would be advice nobody can follow.
        if self.crew.len() >= self.crew_room() {
            return None;
        }
        let missing = HANDS
            .iter()
            .find(|t| !self.crew.iter().any(|m| m.trait_ == **t))?;
        let (en, fr) = match missing {
            Trait::Muscle => ("some muscle", "quelqu'un de costaud"),
            Trait::Smart => ("someone smart", "une tête bien faite"),
            _ => ("a driver", "quelqu'un au volant"),
        };
        Some(Almost {
            kind: GoalKind::Crew,
            name: tx("A crew for everything", "Une équipe complète"),
            todo: tx(
                format!("You still need {en}. Recruit."),
                format!("Il te manque {fr}. Recrute."),
            ),
            have: hands(&self.crew) as i64,
            need: HANDS.len() as i64,
            corner: None,
        })
    }

    fn almost_pages(&self) -> Option<Almost> {
        book_sets()
            .iter()
            .enumerate()
            .filter_map(|(i, set)| {
                let all = pages().iter().filter(|p| p.set as usize == i);
                let need = all.clone().count() as i64;
                let have = all.filter(|p| self.pages.contains(&p.number)).count() as i64;
                (have > 0 && have < need).then(|| Almost {
                    kind: GoalKind::Pages,
                    name: set.name.clone(),
                    todo: tx(
                        format!(
                            "{} to find: dice games, new corners and choices turn them up.",
                            pages_word(need - have).0
                        ),
                        format!(
                            "Il manque {} : les dés, les nouveaux coins et tes choix en font sortir.",
                            pages_word(need - have).1
                        ),
                    ),
                    have,
                    need,
                    corner: None,
                })
            })
            .max_by_key(Almost::percent)
    }

    fn almost_front(&self) -> Option<Almost> {
        let best = corners()
            .iter()
            .filter(|c| self.spend_cost(Spend::Front, &c.id).is_some())
            .max_by_key(|c| c.take)?;
        let need = self.spend_cost(Spend::Front, &best.id)?;
        let (en, fr) = (&best.name.en, &best.name.fr);
        Some(Almost {
            kind: GoalKind::Front,
            name: tx("The next front", "La prochaine façade"),
            todo: tx(
                format!("${} more for a front at {en}.", (need - self.cash).max(0)),
                format!(
                    "{fr} : encore {} $ pour y ouvrir une façade.",
                    (need - self.cash).max(0)
                ),
            ),
            have: self.cash,
            need,
            corner: Some(best.id.clone()),
        })
    }

    fn almost_title(&self) -> Option<Almost> {
        let next = self.next_title()?;
        let from = titles()[self.level()].rep;
        let left = next.rep - self.rep;
        Some(Almost {
            kind: GoalKind::Title,
            name: self.says(&tx(
                format!("Level {}: {}", self.level() + 2, next.name.en),
                format!("Niveau {} : {}", self.level() + 2, next.name.fr),
            )),
            todo: tx(
                format!("{left} rep to go. Every action counts."),
                format!("Encore {left} de réputation. Chaque action compte."),
            ),
            have: (self.rep - from) as i64,
            need: (next.rep - from) as i64,
            corner: None,
        })
    }

    fn almost_stage(&self, tick: u64) -> Option<Almost> {
        if self.life.promotion.is_some() || self.life.declined.is_some_and(|y| y >= self.life.year)
        {
            return None;
        }
        let respect = self.respect.max(0) as i64;
        let (next, have, need, todo) = match self.life.stage {
            Stage::Childhood => {
                let weeks = (tick.saturating_sub(self.joined) / TICKS_PER_WEEK) as i64;
                let need = CHILDHOOD_WEEKS as i64;
                let left = (need - weeks).max(0);
                let todo = tx(
                    format!("Childhood ends in {left} weeks."),
                    format!("L'enfance se termine dans {left} semaines."),
                );
                (Stage::CornerKid, weeks, need, todo)
            }
            Stage::CornerKid if self.life.age < 18 => return None,
            Stage::CornerKid if self.corners < 3 => {
                (Stage::Crew, self.corners as i64, 3, hold_more(3))
            }
            Stage::CornerKid => (Stage::Crew, respect, 40, earn(40 - respect)),
            Stage::Crew if self.districts_held() < 2 => {
                let todo = tx(
                    "Hold two whole districts.",
                    "Tiens deux quartiers entiers, tous leurs coins.",
                );
                (Stage::Boss, self.districts_held() as i64, 2, todo)
            }
            Stage::Crew => (Stage::Boss, respect, 60, earn(60 - respect)),
            Stage::Boss => {
                let todo = tx("Hold every corner here.", "Tiens tous les coins d'ici.");
                let all = corners().len() as i64;
                (Stage::Kingpin, self.corners as i64, all, todo)
            }
            Stage::Kingpin | Stage::LastChapter => return None,
        };
        let name = self.says(&crate::stage_name(next));
        Some(Almost {
            kind: GoalKind::Stage,
            name,
            todo,
            have,
            need,
            corner: None,
        })
    }

    fn almost_foe(&self) -> Option<Almost> {
        let n = self.nemesis.as_ref().filter(|n| n.is_on() && n.step > 3)?;
        let left = (n.strength as i64 - FOE_WEAK as i64).max(0);
        let hits = left.div_euclid(10) + i64::from(left % 10 > 0);
        let todo = match hits {
            0 => tx("The showdown is next.", "Le face-à-face arrive."),
            1 => tx(
                "One more blow and it comes down to you two.",
                "Encore un coup dur et vous réglez ça face à face.",
            ),
            n => tx(
                format!("{n} good blows from a showdown."),
                format!("Encore {n} coups durs avant le face-à-face."),
            ),
        };
        let need = 95 - FOE_WEAK as i64;
        Some(Almost {
            kind: GoalKind::Foe,
            name: tx(
                format!("Bring down {}", n.boss()),
                format!("Faire tomber {}", n.boss()),
            ),
            todo,
            // The last blow is a meeting, so the bar never quite fills before it.
            have: (need - left).min(need - 1),
            need,
            corner: self.foe_holds().first().map(|c| c.id.clone()),
        })
    }

    /// The next thing for the back room. Its bar never quite fills: paying is the last step.
    fn almost_room(&self) -> Option<Almost> {
        let next = self.room_next();
        let price = next.first()?.price(self.difficulty);
        let both = |f: fn(&Text) -> &str, or: &str| {
            let names: Vec<_> = next.iter().map(|t| f(&t.name)).collect();
            names.join(or)
        };
        Some(Almost {
            kind: GoalKind::Room,
            name: tx(both(|t| &t.en, " / "), both(|t| &t.fr, " / ")),
            todo: if self.cash >= price {
                tx(
                    "You have the money. Buy it for your room.",
                    "Tu as l'argent. Achète-le pour ta salle.",
                )
            } else {
                tx(
                    "Something for your own room.",
                    "Quelque chose pour ta propre salle.",
                )
            },
            have: self.cash.clamp(0, price - 1),
            need: price,
            corner: None,
        })
    }

    /// Notices what was just finished and pays for it. `quietly` only takes note: older saves.
    pub(crate) fn close_goals(&mut self, tick: u64, quietly: bool) {
        for d in districts() {
            let flag = format!("whole:{}", d.id);
            let whole = corners()
                .iter()
                .filter(|c| c.district == d.id)
                .all(|c| self.holder(&c.id) == Holder::You);
            if !whole || self.flags.contains(&flag) {
                continue;
            }
            self.flags.push(flag);
            if quietly {
                continue;
            }
            self.apply(tick, &[PEffect::Respect(5), PEffect::Hustle(2)]);
            self.goal_done(
                tick,
                d.name.clone(),
                tx(
                    "Every corner of it is yours. Respect +5, energy +2.",
                    "Tous ses coins sont à toi. Respect +5, énergie +2.",
                ),
                DISTRICT_REP,
            );
        }
        if hands(&self.crew) == HANDS.len() && !self.flags.iter().any(|f| f == CREW_WHOLE) {
            self.flags.push(CREW_WHOLE.into());
            if quietly {
                return;
            }
            for m in &mut self.crew {
                m.loyalty = (m.loyalty + 10).min(100);
            }
            self.goal_done(
                tick,
                tx("A crew for everything", "Une équipe complète"),
                tx(
                    "Muscle, brains and a driver. Everyone's loyalty +10.",
                    "Des muscles, une tête et un volant. Loyauté de l'équipe +10.",
                ),
                CREW_REP,
            );
        }
    }

    fn goal_done(&mut self, tick: u64, name: Text, reward: Text, rep: u32) {
        self.note(
            tick,
            tx(
                format!("{}: done. {}", name.en, reward.en),
                format!("{} : c'est fait. {}", name.fr, reward.fr),
            ),
            Tone::Good,
        );
        self.event(tick, EventKind::GoalDone { name, reward, rep });
        self.gain_rep(tick, rep);
    }
}

fn pages_word(n: i64) -> (String, String) {
    if n == 1 {
        ("One page".into(), "une page".into())
    } else {
        (format!("{n} pages"), format!("{n} pages"))
    }
}

fn hold_more(n: i64) -> Text {
    tx(
        format!("Hold {n} corners."),
        format!("Tiens {n} coins en même temps."),
    )
}

fn earn(n: i64) -> Text {
    let n = n.max(1);
    tx(
        format!("Earn {n} more respect."),
        format!("Gagne encore {n} de respect."),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::street_player;

    fn hold(p: &mut Player, ids: &[&str]) {
        p.ensure_hood();
        for s in &mut p.hood {
            if ids.contains(&s.id.as_str()) {
                s.holder = Holder::You;
            }
        }
        p.corners = p.owned() as u32;
    }

    fn mate(trait_: Trait) -> CrewMember {
        CrewMember::new(format!("{trait_:?}"), trait_, 60)
    }

    #[test]
    fn one_corner_from_a_district_comes_first_and_says_which() {
        let mut p = street_player();
        hold(&mut p, &["stoop", "kim"]);
        let all = p.almost(50);
        assert!((1..=SHOWN).contains(&all.len()));
        let a = &all[0];
        assert_eq!((a.kind, a.have, a.need), (GoalKind::District, 2, 3));
        assert_eq!(a.corner.as_deref(), Some("shelter"));
        assert!(a.todo.en.contains("No. 9 bus shelter"));
    }

    #[test]
    fn closing_a_district_pays_once_and_shows_the_next_thing() {
        let mut p = street_player();
        hold(&mut p, &["stoop", "kim", "shelter"]);
        let (respect, cash) = (p.respect, p.cash);
        p.mark_seen(60);
        p.mark_seen(61);
        assert_eq!((p.respect, p.cash), (respect + 5, cash));
        let done = (p.events.iter())
            .filter(|e| matches!(e.kind, EventKind::GoalDone { .. }))
            .count();
        assert_eq!(done, 1);
        let next = p.almost(61);
        assert!(!next.is_empty());
        assert!(next.iter().all(|a| a.kind != GoalKind::District));
    }

    #[test]
    fn a_crew_of_every_kind_is_a_set() {
        let mut p = street_player();
        p.crew = vec![mate(Trait::Muscle), mate(Trait::Smart)];
        p.corners = 0;
        assert!(p.almost_crew().is_none(), "no room to recruit yet");
        p.corners = 1;
        let a = p.almost_crew().unwrap();
        assert_eq!((a.have, a.need), (2, 3));
        assert!(a.todo.en.contains("a driver"));
        p.crew.push(mate(Trait::Driver));
        p.close_goals(5, false);
        assert!(p.almost_crew().is_none());
        assert_eq!(p.crew[0].loyalty, 70);
    }

    #[test]
    fn a_new_life_always_has_something_in_sight() {
        let mut p = street_player();
        p.ensure_hood();
        assert!(!p.almost(0).is_empty());
        p.life.stage = Stage::LastChapter;
        assert!(p.almost(0).is_empty());
    }
}
