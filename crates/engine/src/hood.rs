//! The starter neighbourhood: three districts of named corners that the player can own.
//!
//! Each player keeps the state of every corner (`Player::hood`). `Player::corners` stays as the
//! count of corners they hold, kept in step by `sync_corners`, so income and progress still read it.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::identity::Temperament;
use crate::play::{Outcome, Played};
use crate::player::{Entry, GameError, Player, Tone, Trait, tx};
use crate::powers::{FEAR, ODDS};
use crate::rng::Rng;
use crate::world::Text;

/// Who holds a corner. `Owner` is the gang that runs the player's city, `Rival` the gang pressing on it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Holder {
    #[default]
    Open,
    You,
    Owner,
    Rival,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct District {
    pub id: String,
    pub name: Text,
    pub line: Text,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Corner {
    pub id: String,
    pub district: String,
    pub name: Text,
    pub line: Text,
    /// Who holds it when a game starts.
    pub holder: Holder,
    /// How hard it is to take: 0 for an open corner.
    pub guard: i64,
    /// What it pays the holder at the end of each week.
    pub take: i64,
}

#[derive(Deserialize)]
struct HoodData {
    districts: Vec<District>,
    corners: Vec<Corner>,
}

fn data() -> &'static HoodData {
    static HOOD: OnceLock<HoodData> = OnceLock::new();
    HOOD.get_or_init(|| {
        ron::from_str(include_str!("../../../data/hood.ron")).expect("data/hood.ron is valid")
    })
}

pub fn districts() -> &'static [District] {
    &data().districts
}

pub fn corners() -> &'static [Corner] {
    &data().corners
}

pub fn corner(id: &str) -> Option<&'static Corner> {
    corners().iter().find(|c| c.id == id)
}

/// A corner as it stands in one player's game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub id: String,
    pub holder: Holder,
    /// Who held it before the player: where it goes back to if they lose it.
    #[serde(default)]
    pub was: Holder,
    /// The tick the player took it.
    #[serde(default)]
    pub since: u64,
    /// What the player built here. Lost with the corner.
    #[serde(default)]
    pub upgrade: Option<Upgrade>,
    /// The player paid to ask around: the next attempt here is easier.
    #[serde(default)]
    pub scouted: bool,
    /// How much easier, when the player went to look in person. 0: `SCOUT_BONUS`.
    #[serde(default)]
    pub tip: u8,
}

/// What the player can build on a corner they hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Upgrade {
    /// A legitimate business out front: the corner's weekly take is half again as much.
    Front,
    /// A second place to keep the money: a raid takes less and no corner.
    Safehouse,
}

/// How much easier asking around makes the next attempt on a corner.
pub const SCOUT_BONUS: i64 = 15;

/// How the player goes after a corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Approach {
    /// Crew and nerve. Loud: heat goes up, the block gets hurt.
    Force,
    /// Buy out whoever holds it. Quiet, but it costs cash.
    Pay,
    /// Respect and standing do the work. Nothing lost if it fails but face.
    Talk,
}

impl Approach {
    pub const ALL: [Approach; 3] = [Approach::Force, Approach::Pay, Approach::Talk];

    pub fn parse(s: &str) -> Option<Approach> {
        Approach::ALL.into_iter().find(|a| format!("{a:?}") == s)
    }
}

/// Why an attempt cannot be made right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Blocker {
    Yours,
    NoCrew,
    NoCash,
    NoHustle,
    FirstNight,
    /// The crew is still settling into the last corner: weeks to go.
    Settling(u8),
}

/// What the player sees before committing: chance, cash up front, heat it adds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Odds {
    pub chance: u8,
    pub cash: i64,
    pub heat: i16,
    pub blocker: Option<Blocker>,
}

/// Corners that take no time to settle into.
const FREE_CORNERS: i64 = 3;
/// Weeks of the first wait. The next ones grow: three times that, then six, then ten.
const SETTLE_STEP: i64 = 5;

/// Energy one attempt costs, whatever the approach.
pub const TAKE_COST: u8 = 2;

impl Player {
    /// Fills in the neighbourhood for a new or older save. Corners an older save already held are
    /// placed on the open corners first, then on gang corners.
    pub(crate) fn ensure_hood(&mut self) {
        let known = self
            .hood
            .iter()
            .map(|s| &s.id)
            .eq(corners().iter().map(|c| &c.id));
        if !known {
            let old = std::mem::take(&mut self.hood);
            self.hood = corners()
                .iter()
                .map(|c| {
                    old.iter().find(|s| s.id == c.id).cloned().unwrap_or(Spot {
                        id: c.id.clone(),
                        holder: c.holder,
                        was: c.holder,
                        since: 0,
                        upgrade: None,
                        scouted: false,
                        tip: 0,
                    })
                })
                .collect();
        }
        let order = [Holder::Open, Holder::Owner, Holder::Rival];
        while self.owned() < self.corners as usize {
            let Some(i) = order
                .iter()
                .find_map(|h| self.hood.iter().position(|s| s.holder == *h))
            else {
                break;
            };
            let s = &mut self.hood[i];
            s.was = s.holder;
            s.holder = Holder::You;
        }
        self.sync_corners();
    }

    pub fn spot(&self, id: &str) -> Option<&Spot> {
        self.hood.iter().find(|s| s.id == id)
    }

    /// Who holds a corner in this player's game, falling back to the starting holder.
    pub fn holder(&self, id: &str) -> Holder {
        self.spot(id)
            .map(|s| s.holder)
            .or_else(|| corner(id).map(|c| c.holder))
            .unwrap_or_default()
    }

    pub fn owned(&self) -> usize {
        self.hood.iter().filter(|s| s.holder == Holder::You).count()
    }

    pub(crate) fn sync_corners(&mut self) {
        if !self.hood.is_empty() {
            self.corners = self.owned() as u32;
        }
    }

    pub fn odds(&self, id: &str, approach: Approach) -> Odds {
        let Some(c) = corner(id) else {
            return Odds {
                chance: 0,
                cash: 0,
                heat: 0,
                blocker: Some(Blocker::Yours),
            };
        };
        let crew = self.crew.iter().filter(|m| m.up()).count() as i64;
        let has = |t: Trait| self.crew.iter().any(|m| m.trait_ == t && m.up());
        let temper = self.identity.temperament;
        let guard = if self.holder(id) == Holder::Open {
            0
        } else {
            c.guard
        };
        let (chance, cash, heat) = match approach {
            Approach::Force => {
                let bold = if temper == Temperament::Hothead {
                    10
                } else {
                    0
                };
                let muscle = if has(Trait::Muscle) { 10 } else { 0 };
                let c = 35
                    + 8 * crew
                    + bold
                    + muscle
                    + self.edge("stare", ODDS)
                    + self.respect as i64 / 5
                    - self.heat as i64 / 3
                    - guard;
                (c.clamp(10, 90), 0, 8)
            }
            Approach::Pay => {
                let c = if guard == 0 {
                    95
                } else {
                    70 - self.heat as i64 / 4
                };
                (
                    c.clamp(20, 95),
                    self.sway("haggle", self.price(80 + guard * 6)),
                    2,
                )
            }
            Approach::Talk => {
                let smooth = if temper == Temperament::Smooth { 10 } else { 0 };
                let smart = if has(Trait::Smart) { 15 } else { 0 };
                let c = 25
                    + smooth
                    + smart
                    + self.edge("tongue", ODDS)
                    + self.respect as i64 / 3
                    + self.standing as i64 * 2
                    - guard;
                (c.clamp(5, 85), 0, 1)
            }
        };
        let chance =
            (chance + self.spot(id).map_or(0, Spot::bonus) + self.room_force(approach)).min(95);
        let chance = (chance + self.difficulty.odds()).clamp(5, 95);
        let blocker = if self.holder(id) == Holder::You {
            Some(Blocker::Yours)
        } else if self.in_first_night() {
            Some(Blocker::FirstNight)
        } else if self.settling > 0 && !self.was_yours(id) {
            Some(Blocker::Settling(self.settling))
        } else if approach == Approach::Force && crew == 0 {
            Some(Blocker::NoCrew)
        } else if self.cash < cash {
            Some(Blocker::NoCash)
        } else if self.hustle < TAKE_COST {
            Some(Blocker::NoHustle)
        } else {
            None
        };
        Odds {
            chance: chance as u8,
            cash,
            heat,
            blocker,
        }
    }

    /// Goes after a named corner. Taking a gang's corner leaves it contested: they will want it back.
    pub(crate) fn take(
        &mut self,
        tick: u64,
        rng: &mut Rng,
        id: &str,
        approach: Approach,
    ) -> Result<Entry, GameError> {
        self.take_as(tick, rng, id, approach, None)
    }

    /// The same attempt after the player played it: what happened replaces the roll.
    pub(crate) fn take_played(
        &mut self,
        tick: u64,
        rng: &mut Rng,
        id: &str,
        approach: Approach,
        fight: &Played,
    ) -> Result<Entry, GameError> {
        self.take_as(tick, rng, id, approach, Some(fight))
    }

    fn take_as(
        &mut self,
        tick: u64,
        rng: &mut Rng,
        id: &str,
        approach: Approach,
        fight: Option<&Played>,
    ) -> Result<Entry, GameError> {
        self.ensure_hood();
        let c = corner(id).ok_or(GameError::NoSuchCorner)?;
        let odds = self.odds(id, approach);
        match odds.blocker {
            Some(Blocker::FirstNight) => return Err(GameError::FirstNightFirst),
            Some(Blocker::NoHustle) => return Err(GameError::NoHustle),
            Some(_) => return Err(GameError::CannotTake),
            None => {}
        }
        self.hustle -= TAKE_COST;
        self.actions += 1;
        let held = self.holder(id);
        let back = self.was_yours(id);
        let won = match fight {
            Some(g) => g.outcome == Outcome::Won,
            None => rng.range(1, 100) <= odds.chance as i64,
        };
        let edge = fight.map_or(0, |g| g.edge.min(3));
        if let Some(s) = self.hood.iter_mut().find(|s| s.id == id) {
            s.scouted = false;
            s.tip = 0;
        }
        let (en, fr) = (&c.name.en, &c.name.fr);
        let (mut text, tone) = if won {
            self.cash -= fight.map_or(odds.cash, |g| g.price(odds.cash, self.cash));
            let s = self
                .hood
                .iter_mut()
                .find(|s| s.id == id)
                .expect("filled in");
            s.was = held;
            s.holder = Holder::You;
            s.since = tick;
            s.upgrade = None;
            self.sync_corners();
            if !back {
                self.settling = self.settle_weeks();
            }
            // Even a fight you win leaves marks.
            let (respect, heat, standing, health) = match approach {
                Approach::Force => (
                    6 + self.edge("fear", FEAR) as i32,
                    self.sway("quiet", 8) as i16,
                    -1,
                    if edge >= 2 { 0 } else { -5 },
                ),
                Approach::Pay => (2, 2, 0, 0),
                Approach::Talk => (4, 1, 2, 0),
            };
            let respect = respect + if edge >= 3 { 3 } else { 0 };
            self.apply(
                tick,
                &[
                    crate::player::PEffect::Respect(respect),
                    crate::player::PEffect::Heat(heat),
                    crate::player::PEffect::Standing(standing),
                    crate::player::PEffect::Health(health),
                ],
            );
            let (n_en, n_fr) = if self.corners == 1 {
                (
                    "your first corner".to_string(),
                    "C'est ton premier coin.".to_string(),
                )
            } else {
                (
                    format!("{} corners", self.corners),
                    format!("Ça fait {} coins maintenant.", self.corners),
                )
            };
            let mut text = match approach {
                Approach::Force => tx(
                    format!(
                        "Your crew muscled in on {en}. That's {n_en} now. The block saw everything."
                    ),
                    format!("{fr} : ton équipe s'est imposée. {n_fr} Tout le quartier a vu."),
                ),
                Approach::Pay => tx(
                    format!(
                        "${} changed hands and {en} is yours. That's {n_en} now.",
                        odds.cash
                    ),
                    format!("{fr} est à toi pour {} $. {n_fr}", odds.cash),
                ),
                Approach::Talk => tx(
                    format!("A long talk, a handshake, and {en} is yours. That's {n_en} now."),
                    format!(
                        "{fr} est à toi après une longue discussion et une poignée de main. {n_fr}"
                    ),
                ),
            };
            for f in [format!("took:{id}"), format!("took:{id}:{approach:?}")] {
                if !self.flags.contains(&f) {
                    self.flags.push(f);
                }
            }
            if held != Holder::Open {
                self.contested = Some(id.to_owned());
                if !self.flags.iter().any(|f| f == PUSHBACK) {
                    self.flags.push(PUSHBACK.into());
                }
                let who = if held == Holder::Owner {
                    "{power}"
                } else {
                    "{rival}"
                };
                text.en.push_str(&format!(" {who} will want it back."));
                text.fr
                    .push_str(&format!(" Attends-toi à une réponse de {who}."));
            }
            (text, Tone::Good)
        } else if fight.is_some_and(|g| g.outcome == Outcome::Backed) {
            self.apply(tick, &[crate::player::PEffect::Respect(-1)]);
            (
                tx(
                    format!("You backed off at {en}. Everybody came home, and {en} can wait."),
                    format!("{fr} : tu as reculé. Tout le monde est rentré, et le coin attendra."),
                ),
                Tone::Plain,
            )
        } else {
            match approach {
                Approach::Force => {
                    let loss = rng.range(50, 150).min(self.cash);
                    self.cash -= loss;
                    self.apply(
                        tick,
                        &[
                            crate::player::PEffect::Heat(10),
                            crate::player::PEffect::Respect(-3),
                            crate::player::PEffect::Health(-15),
                        ],
                    );
                    let mut text = tx(
                        format!("The people at {en} fought back. You lost ${loss} and some face."),
                        format!(
                            "{fr} : on t'a repoussé·e. Tu as perdu {loss} $ et un peu la face."
                        ),
                    );
                    let there: Vec<usize> = (0..self.crew.len())
                        .filter(|i| self.crew[*i].up())
                        .collect();
                    if !there.is_empty() && rng.range(1, 100) <= self.sway("walk", 25) {
                        let i = there[rng.range(0, there.len() as i64 - 1) as usize];
                        let m = &mut self.crew[i];
                        m.loyalty = m.loyalty.saturating_sub(20);
                        m.hurt = true;
                        text.en
                            .push_str(&format!(" {} got hurt and blames you: out until a doctor sees them or the week ends.", m.name));
                        text.fr
                            .push_str(&format!(" {} a été blessé·e et t'en veut : hors jeu jusqu'au médecin ou à la fin de la semaine.", m.name));
                        if m.loyalty == 0 {
                            let gone = self.crew.remove(i);
                            text.en.push_str(&format!(" {} walked.", gone.name));
                            text.fr.push_str(&format!(" {} est parti·e.", gone.name));
                        }
                    }
                    (text, Tone::Bad)
                }
                Approach::Pay => {
                    let lost = odds.cash / 2;
                    self.cash -= lost;
                    (
                        tx(
                            format!(
                                "They took ${lost} to think it over, then laughed. They keep {en}."
                            ),
                            format!(
                                "Ils ont pris {lost} $ pour réfléchir, puis ils ont ri. {fr} reste à eux."
                            ),
                        ),
                        Tone::Bad,
                    )
                }
                Approach::Talk => {
                    self.apply(tick, &[crate::player::PEffect::Respect(-2)]);
                    (
                        tx(
                            format!(
                                "Nobody at {en} wanted to hear it. You walked away with nothing but a story."
                            ),
                            format!(
                                "{fr} : personne n'a voulu t'écouter. Tu repars avec une histoire, rien de plus."
                            ),
                        ),
                        Tone::Plain,
                    )
                }
            }
        };
        let how = match fight.map(|g| g.outcome) {
            Some(Outcome::Backed) => crate::nemesis::Standoff::Backed,
            _ if won => crate::nemesis::Standoff::Won,
            _ => crate::nemesis::Standoff::Lost,
        };
        if approach == Approach::Force && how != crate::nemesis::Standoff::Backed {
            use crate::law::Cause;
            let cause = if won { Cause::Corner } else { Cause::Lost };
            self.leave_clue(tick, cause, &c.name, &mut text);
        }
        self.foe_standoff(tick, id, how);
        self.after_act(tick, crate::player::Act::TakeCorner, won);
        self.note(tick, text, tone);
        Ok(self.ledger.last().cloned().expect("just written"))
    }

    /// "Take a corner" without a target: muscle in on the corner with the best odds.
    pub(crate) fn take_any(&mut self, tick: u64, rng: &mut Rng) -> Result<Entry, GameError> {
        self.ensure_hood();
        if self.crew.is_empty() {
            return Ok(Entry {
                tick,
                text: tx(
                    "You can't hold a corner alone. Get a crew.",
                    "On ne tient pas un coin seul. Trouve une équipe.",
                ),
                tone: Tone::Plain,
            });
        }
        let free = |c: &&Corner| self.settling == 0 || self.was_yours(&c.id);
        let mut open = corners()
            .iter()
            .filter(|c| self.holder(&c.id) != Holder::You);
        if self.settling > 0 && !open.any(|c| free(&c)) {
            let n = self.settling;
            return Ok(Entry {
                tick,
                text: tx(
                    format!(
                        "The crew still has its hands full with the last corner. Weeks to go: {n}."
                    ),
                    format!(
                        "Ton équipe s'occupe encore du dernier coin. Semaines à attendre : {n}."
                    ),
                ),
                tone: Tone::Plain,
            });
        }
        let best = corners()
            .iter()
            .filter(|c| self.holder(&c.id) != Holder::You)
            .filter(free)
            .max_by_key(|c| self.odds(&c.id, Approach::Force).chance)
            .ok_or(GameError::CannotTake)?;
        self.take(tick, rng, &best.id, Approach::Force)
    }

    /// The corner that falls first when the player loses ground: the contested one, else the newest.
    fn weakest(&self) -> Option<usize> {
        if let Some(c) = &self.contested
            && let Some(i) = self
                .hood
                .iter()
                .position(|s| &s.id == c && s.holder == Holder::You)
        {
            return Some(i);
        }
        self.hood
            .iter()
            .enumerate()
            .filter(|(_, s)| s.holder == Holder::You)
            .max_by_key(|(_, s)| s.since)
            .map(|(i, _)| i)
    }

    /// Loses one corner. `to` is who gets it; `None` gives it back to whoever held it before.
    /// Returns the corner lost, so the Ledger can name it.
    pub(crate) fn lose_corner(&mut self, to: Option<Holder>) -> Option<&'static Corner> {
        self.ensure_hood();
        let Some(i) = self.weakest() else {
            self.corners = self.corners.saturating_sub(1);
            return None;
        };
        let s = &mut self.hood[i];
        s.holder = to.unwrap_or(s.was);
        s.upgrade = None;
        let id = s.id.clone();
        if self.contested.as_deref() == Some(id.as_str()) {
            self.settle();
        }
        self.sync_corners();
        // The wait stays, or losing a corner and taking it back would shorten it. Back to the first
        // three, nobody has to wait.
        if self.settle_weeks() == 0 {
            self.settling = 0;
        }
        corner(&id)
    }

    /// A corner the player took once and lost. The crew knows it: taking it back needs no waiting.
    fn was_yours(&self, id: &str) -> bool {
        self.holder(id) != Holder::You && self.flags.contains(&format!("took:{id}"))
    }

    /// How long the crew is busy with a corner just taken, by how many are held now. The first three
    /// cost no time; after that every corner takes longer to hold than the one before.
    fn settle_weeks(&self) -> u8 {
        let past = (self.corners as i64 - FREE_CORNERS + 1).max(0);
        // The first two waits are short: the player is still learning what a corner is for.
        let weeks = match past {
            1 => 2,
            2 => 8,
            _ => past * (past + 1) / 2 * SETTLE_STEP,
        };
        ((weeks * self.difficulty.settling() + 50) / 100).min(250) as u8
    }

    /// Gains the first open corner, for story effects that hand the player one.
    pub(crate) fn gain_corner(&mut self, tick: u64) -> Option<&'static Corner> {
        self.ensure_hood();
        let s = self.hood.iter_mut().find(|s| s.holder == Holder::Open)?;
        s.was = Holder::Open;
        s.holder = Holder::You;
        s.since = tick;
        s.upgrade = None;
        let id = s.id.clone();
        self.sync_corners();
        corner(&id)
    }

    /// The fight over the contested corner is over, one way or the other.
    pub(crate) fn settle(&mut self) {
        self.contested = None;
        self.flags.retain(|f| f != PUSHBACK);
    }

    /// What a corner pays this player at the end of a week, perks and front included.
    pub fn take_of(&self, id: &str) -> i64 {
        let Some(c) = corner(id) else { return 0 };
        let base = c.take * (100 + self.take_bonus()) / 100 * self.difficulty.income() / 100;
        if self.spot(id).and_then(|s| s.upgrade) == Some(Upgrade::Front) {
            base * 3 / 2
        } else {
            base
        }
    }

    /// The whole neighbourhood's take this week: what the held corners will pay at week's end.
    pub fn weekly_take(&self) -> i64 {
        self.hood
            .iter()
            .filter(|s| s.holder == Holder::You)
            .map(|s| self.take_of(&s.id))
            .sum()
    }

    pub fn has_safehouse(&self) -> bool {
        self.hood
            .iter()
            .any(|s| s.holder == Holder::You && s.upgrade == Some(Upgrade::Safehouse))
    }

    /// Fills `{corner}` with the corner at stake: the contested one, else the weakest one held.
    pub fn name_corner(&self, text: Text) -> Text {
        let text = self.name_street_in(self.name_gang_in(self.name_foe(text)));
        if !text.en.contains("{corner}") && !text.fr.contains("{corner}") {
            return text;
        }
        let at_stake = self
            .contested
            .clone()
            .or_else(|| self.weakest().map(|i| self.hood[i].id.clone()));
        let Some(c) = at_stake.as_deref().and_then(corner) else {
            return text;
        };
        Text {
            en: text.en.replace("{corner}", &c.name.en),
            fr: text.fr.replace("{corner}", &c.name.fr),
        }
    }
}

/// Flag set while a gang wants its corner back; the "pushback" Situation requires it.
pub const PUSHBACK: &str = "pushback";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::CrewMember;

    fn street() -> Player {
        let mut p = Player::new(
            "player-hood-0001".into(),
            "Kid".into(),
            String::new(),
            "philly".into(),
            0,
        );
        p.situation = None;
        p.hustle = 7;
        p.ensure_hood();
        p
    }

    #[test]
    fn hood_data_is_consistent() {
        assert_eq!(districts().len(), 3);
        assert_eq!(corners().len(), 9);
        for c in corners() {
            assert!(districts().iter().any(|d| d.id == c.district), "{}", c.id);
            assert!(!c.name.fr.is_empty() && !c.line.fr.is_empty(), "{}", c.id);
            assert_eq!(c.guard == 0, c.holder == Holder::Open, "{}", c.id);
        }
    }

    #[test]
    fn an_open_corner_can_be_bought() {
        let mut p = street();
        p.cash = 500;
        let odds = p.odds("stoop", Approach::Pay);
        assert_eq!((odds.chance, odds.cash, odds.blocker), (95, 80, None));
        let mut rng = Rng::for_tick(1, 1);
        while p.holder("stoop") != Holder::You {
            p.hustle = 7;
            p.take(1, &mut rng, "stoop", Approach::Pay).unwrap();
        }
        assert_eq!(p.corners, 1);
        assert!(p.contested.is_none());
        assert_eq!(
            p.odds("stoop", Approach::Talk).blocker,
            Some(Blocker::Yours)
        );
    }

    #[test]
    fn a_gang_corner_comes_back_contested() {
        let mut p = street();
        p.cash = 5000;
        let mut rng = Rng::for_tick(2, 2);
        while p.holder("goldstar") != Holder::You {
            p.hustle = 7;
            p.take(3, &mut rng, "goldstar", Approach::Pay).unwrap();
        }
        assert_eq!(p.contested.as_deref(), Some("goldstar"));
        assert!(p.flags.iter().any(|f| f == PUSHBACK));
        let lost = p.lose_corner(None).unwrap();
        assert_eq!(lost.id, "goldstar");
        assert_eq!(p.holder("goldstar"), Holder::Owner);
        assert!(p.contested.is_none() && !p.flags.iter().any(|f| f == PUSHBACK));
        assert_eq!(p.corners, 0);
    }

    #[test]
    fn the_pushback_scene_remembers_the_corner() {
        let mut p = street();
        p.cash = 5000;
        let mut rng = Rng::for_tick(4, 4);
        while p.holder("dock9") != Holder::You {
            p.hustle = 7;
            p.take(3, &mut rng, "dock9", Approach::Pay).unwrap();
        }
        let s = crate::player::situation(PUSHBACK).expect("pushback scene exists");
        assert_eq!(s.requires, vec![PUSHBACK.to_string()]);
        let title = p.name_corner(s.title.clone());
        assert!(title.en.contains("Loading dock 9"), "{}", title.en);
        p.situation = Some(PUSHBACK.into());
        let entry = p.choose(5, 0, PUSHBACK, 2, None).unwrap();
        assert!(
            entry.text.en.contains("Loading dock 9"),
            "{}",
            entry.text.en
        );
        assert_eq!(p.holder("dock9"), Holder::Rival);
        assert!(p.contested.is_none() && !p.flags.iter().any(|f| f == PUSHBACK));
    }

    #[test]
    fn force_needs_a_crew_and_crew_helps() {
        let mut p = street();
        assert_eq!(
            p.odds("dock9", Approach::Force).blocker,
            Some(Blocker::NoCrew)
        );
        p.crew.push(CrewMember::new("Tommy", Trait::Muscle, 60));
        let odds = p.odds("dock9", Approach::Force);
        assert_eq!(odds.blocker, None);
        assert!(odds.chance > p.odds("goldstar", Approach::Force).chance);
    }

    #[test]
    fn past_three_corners_the_crew_needs_time_to_settle() {
        let mut p = street();
        p.ensure_hood();
        let free = |p: &Player| {
            let id = corners()
                .iter()
                .find(|c| p.holder(&c.id) != Holder::You)
                .unwrap();
            p.odds(&id.id, Approach::Talk).blocker
        };
        let mut waits = Vec::new();
        while p.owned() < corners().len() {
            let id = corners()
                .iter()
                .find(|c| p.holder(&c.id) != Holder::You)
                .unwrap();
            p.hustle = 6;
            p.life.health = 80;
            let r = p.take_played(
                1,
                &mut Rng::for_tick(1, 1),
                &id.id,
                Approach::Talk,
                &Played {
                    outcome: Outcome::Won,
                    edge: 1,
                    ..Played::default()
                },
            );
            assert!(r.is_ok(), "{r:?} with {} corners", p.owned());
            waits.push(p.settling);
            p.hustle = 6;
            if p.settling > 0 && p.owned() < corners().len() {
                assert_eq!(free(&p), Some(Blocker::Settling(p.settling)));
            }
            p.settling = 0;
        }
        assert_eq!(waits[..5], [0, 0, 2, 8, 30]);
        assert!(waits[2..].windows(2).all(|w| w[0] < w[1]), "{waits:?}");
        // Losing a corner does not shorten the wait.
        p.settling = 20;
        let gone = p.lose_corner(None).unwrap();
        assert_eq!(p.settling, 20);
        // And a corner that was yours can be taken back at once.
        p.hustle = 6;
        assert_eq!(p.odds(&gone.id, Approach::Talk).blocker, None);
        // Back to the first three, nobody has to wait.
        while p.owned() > 2 {
            p.lose_corner(None);
        }
        assert_eq!(p.settling, 0);
    }

    #[test]
    fn older_saves_get_named_corners() {
        let mut p = street();
        p.hood.clear();
        p.corners = 4;
        p.ensure_hood();
        assert_eq!(p.owned(), 4);
        assert_eq!(p.holder("stoop"), Holder::You);
        assert_eq!(p.holder("goldstar"), Holder::You);
        assert_eq!(p.holder("rialto"), Holder::Owner);
    }
}
