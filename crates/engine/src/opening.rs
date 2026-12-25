//! The opening: a chain of cards from Dutch's arrest to the phone call (data/opening.ron), two of
//! them played by hand, one where the gang gets its name. And the question it leaves open, which
//! the cards of data/life_page.ron answer one step at a time.

use serde::{Deserialize, Serialize};

use crate::Difficulty;
use crate::hood::{Approach, Holder};
use crate::identity::Temperament;
use crate::play::{Game, Opening, Outcome, Played};
use crate::player::{GameError, PEffect, Player, Situation, situation, tx};
use crate::rng::Rng;
use crate::world::Text;

/// The opening's cards in order. All must be answered before the first week.
pub const FIRST_NIGHT: [&str; 11] = [
    "op_key",
    "op_rent",
    "op_round",
    "op_marcus",
    "stash",
    "s16_rent",
    "op_friday",
    "crew",
    GANG_CARD,
    "op_page",
    "op_call",
];
/// The card where the gang gets its name and its colour.
pub const GANG_CARD: &str = "gang_name";
/// The arc that answers the opening's question.
const PAGE: &str = "the_page";
/// What an average round of Dutch's shops brings.
const ROUND: i64 = 40;
/// Bags in an average round, and the most the street holds.
const BAGS: (i64, u8) = (5, 10);
/// Weeks after one stranger before the next can come, in the first two years.
const STRANGER_WEEKS: u64 = 1;
const STRANGER_YEARS: u64 = 2;
/// By this year everyone has heard of the Black Book.
const BOOK_KNOWN: i32 = 1982;

/// A choice that is played by hand rather than read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scene {
    /// Collecting from the shops: pays by the bag.
    Round,
    /// Staring a man down.
    Standoff,
    /// Talking him out of it.
    Talk,
}

/// What a played choice comes to when it goes wrong.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lost {
    pub result: Text,
    #[serde(default)]
    pub effects: Vec<PEffect>,
    #[serde(default)]
    pub flags: Vec<String>,
}

/// The player's gang, as the street knows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gang {
    pub name: String,
    /// One of `GANG_COLORS`.
    pub color: String,
}

pub const GANG_COLORS: [&str; 6] = [
    "#c8201a", "#1f5f9e", "#2f7a4a", "#7a3e8f", "#c46a12", "#23211e",
];
const NAME_LEN: std::ops::RangeInclusive<usize> = 2..=22;

impl Gang {
    pub fn new(name: &str, color: &str) -> Option<Gang> {
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        // Braces mark the places other names are filled into.
        let plain = !name.contains(|c: char| c.is_control() || matches!(c, '{' | '}' | '[' | ']'));
        (plain && NAME_LEN.contains(&name.chars().count()) && GANG_COLORS.contains(&color)).then(
            || Gang {
                name,
                color: color.to_owned(),
            },
        )
    }
}

impl Player {
    /// Fills `{gang}`.
    pub(crate) fn name_gang_in(&self, text: Text) -> Text {
        if !text.en.contains("{gang}") && !text.fr.contains("{gang}") {
            return text;
        }
        let (en, fr) = self
            .gang
            .as_ref()
            .map_or(("your crew", "ton équipe"), |g| (&*g.name, &*g.name));
        tx(text.en.replace("{gang}", en), text.fr.replace("{gang}", fr))
    }

    pub(crate) fn name_gang(&mut self, name: &str, color: &str) -> Result<(), GameError> {
        self.gang = Some(Gang::new(name, color).ok_or(GameError::BadName)?);
        Ok(())
    }

    /// The Black Book means something only once somebody has said who the Notary was.
    pub(crate) fn knows_the_book(&self) -> bool {
        self.arc(PAGE) >= 3 || self.life.year >= BOOK_KNOWN
    }

    /// Whether this person has spoken to the player before.
    pub fn knows(&self, cast: &str) -> bool {
        self.flags
            .iter()
            .any(|f| f.strip_prefix("knows:") == Some(cast))
    }

    /// Remembers who brought a card. The next stranger waits a little (see `too_many_faces`).
    pub(crate) fn meet_speaker(&mut self, tick: u64, s: &Situation) {
        if let Some(who) = s.speaker.as_deref().filter(|w| !self.knows(w)) {
            self.flags.push(format!("knows:{who}"));
            self.life.last_stranger = tick;
        }
    }

    /// In the first years people arrive one at a time: a stranger's card waits a moment after the
    /// last stranger's.
    pub(crate) fn too_many_faces(&self, s: &Situation, tick: u64) -> bool {
        let week = crate::TICKS_PER_WEEK;
        tick < self.joined + STRANGER_YEARS * 52 * week
            && tick < self.life.last_stranger + STRANGER_WEEKS * week
            && s.speaker.as_deref().is_some_and(|w| !self.knows(w))
    }

    fn scene_odds(&self, scene: Scene) -> u8 {
        let odds = match scene {
            Scene::Round => 75,
            Scene::Standoff => {
                55 + if self.has_flag("studied_odell") {
                    15
                } else {
                    0
                }
            }
            Scene::Talk => {
                let smooth = self.identity.temperament == Temperament::Smooth;
                50 + if self.has_flag("bargained_odell") {
                    15
                } else {
                    0
                } + if smooth { 10 } else { 0 }
            }
        };
        match self.difficulty {
            Difficulty::Easy => odds + 10,
            Difficulty::Medium => odds,
            Difficulty::Hard => odds - 10,
        }
    }

    /// Deals the game of a choice that is played; `None` when it is only read.
    pub(crate) fn scene_open(
        &self,
        luck: u64,
        tick: u64,
        card: &str,
        choice: usize,
    ) -> Result<Option<Opening>, GameError> {
        if self.situation.as_deref() != Some(card) {
            return Err(GameError::NotYourSituation);
        }
        let s = situation(card).ok_or(GameError::NotYourSituation)?;
        let c = s.choices.get(choice).ok_or(GameError::NoSuchChoice)?;
        let Some(scene) = c.play else { return Ok(None) };
        let odds = self.scene_odds(scene);
        let corner = "stoop".to_owned();
        let game = match scene {
            Scene::Round => Game::Collect {
                corners: 1,
                heat: self.heat,
                take: ROUND,
            },
            Scene::Standoff => Game::Corner {
                corner,
                approach: Approach::Force,
                held: Holder::Open,
                odds,
                crew: Vec::new(),
            },
            Scene::Talk => Game::Talk {
                corner,
                held: Holder::Open,
                odds,
                crew: Vec::new(),
            },
        };
        let (seed, _) = self.deal(luck, tick);
        Ok(Some(Opening {
            cost: 0,
            seed,
            game,
        }))
    }

    /// How a played choice went: from the game when there was one, else from the odds. Also the
    /// bags of a round. A choice that is only read always goes as written.
    pub(crate) fn scene_ends(
        &self,
        luck: u64,
        tick: u64,
        scene: Scene,
        played: Option<&Played>,
    ) -> Result<(bool, i64), GameError> {
        let (seed, mut rng): (u32, Rng) = self.deal(luck, tick);
        if played.is_some_and(|p| p.seed != seed) {
            return Err(GameError::StaleGame);
        }
        let rolled = rng.range(1, 100) <= i64::from(self.scene_odds(scene));
        Ok(match (scene, played) {
            (Scene::Round, Some(p)) => {
                let full = ROUND * i64::from(p.bags.min(BAGS.1)) / BAGS.0;
                (!p.caught, if p.caught { full / 2 } else { full })
            }
            (Scene::Round, None) => (rolled, if rolled { ROUND } else { ROUND / 2 }),
            (_, Some(p)) => (p.outcome == Outcome::Won, 0),
            (_, None) => (rolled, 0),
        })
    }

    /// The question the player is living with, until it is answered or no longer theirs.
    pub fn question(&self) -> Option<Text> {
        if self.has_flag("heir") || self.has_flag("mom_dead") {
            return None;
        }
        let (en, fr) = match self.arc(PAGE) {
            1 => (
                "Your mother sold you once. Who bought you?",
                "Ta mère t'a [vendu|vendue] une fois. À qui ?",
            ),
            2 => (
                "Who sent her $50 a month for sixteen years?",
                "Qui lui a envoyé 50 $ par mois pendant seize ans ?",
            ),
            3 => (
                "The Notary owned you. Why did he die the month you turned sixteen?",
                "Tu étais au Notaire. Pourquoi est-il mort le mois de tes seize ans ?",
            ),
            4 => (
                "Somebody at table nine set you free. Who?",
                "Quelqu'un, à la table neuf, t'a [libéré|libérée]. Qui ?",
            ),
            5 => (
                "What was your mother doing in New York that night?",
                "Que faisait ta mère à New York ce soir-là ?",
            ),
            6 => (
                "The waitress had your eyes. Will your mother tell you?",
                "La serveuse avait tes yeux. Ta mère te le dira-t-elle ?",
            ),
            7 => (
                "Your mother killed the Notary for you. What will you do when Lark finds out?",
                "Ta mère a tué le Notaire pour toi. Que feras-tu quand Lark l'apprendra ?",
            ),
            _ => return None,
        };
        Some(self.says(&tx(en, fr)))
    }
}

/// Answers the whole opening, first choice each time.
#[cfg(test)]
pub(crate) fn play_through(w: &mut crate::World, id: &str) {
    for card in FIRST_NIGHT {
        w.choose(id, card, 0).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::World;
    use crate::player::situations;

    const ID: &str = "opening-test-1";

    fn world(seed: u64) -> World {
        let mut w = crate::starting_world(seed).unwrap();
        let city = w.cities[0].id.clone();
        w.join(ID, "Kid", "", &city).unwrap();
        w
    }

    fn at(card: &str) -> World {
        let mut w = world(7);
        for id in FIRST_NIGHT.iter().take_while(|id| **id != card) {
            w.choose(ID, id, 0).unwrap();
        }
        w
    }

    fn played(w: &World, card: &str, choice: usize) -> Played {
        let o = w.scene_open(ID, card, choice).unwrap().expect("a game");
        Played {
            seed: o.seed,
            ..Played::default()
        }
    }

    #[test]
    fn every_way_through_the_opening_visits_every_card_in_order() {
        for (i, id) in FIRST_NIGHT.iter().enumerate() {
            let s = situation(id).expect("a card");
            assert_eq!(s.weight, 0, "{id} would also come up by chance");
            for c in &s.choices {
                assert_eq!(c.next.as_deref(), FIRST_NIGHT.get(i + 1).copied(), "{id}");
            }
        }
    }

    #[test]
    fn the_opening_stays_short_and_brings_people_one_at_a_time() {
        let mut faces = Vec::new();
        for id in FIRST_NIGHT {
            let s = situation(id).unwrap();
            faces.extend(s.speaker.clone());
            for text in [&s.body.en, &s.body.fr] {
                assert!(text.split_whitespace().count() <= 38, "{id}: {text}");
            }
            for c in &s.choices {
                assert!(c.label.en.split_whitespace().count() <= 6, "{id}");
            }
        }
        faces.dedup();
        faces.sort();
        faces.dedup();
        assert_eq!(faces, ["dutch", "marcus", "mom"]);
    }

    #[test]
    fn a_won_standoff_gives_the_corner_and_a_lost_one_does_not() {
        for (outcome, corners, flag) in [
            (Outcome::Won, 1, "held_friday"),
            (Outcome::Lost, 0, "lost_friday"),
            (Outcome::Backed, 0, "lost_friday"),
        ] {
            let mut w = at("op_friday");
            let p = Played {
                outcome,
                ..played(&w, "op_friday", 0)
            };
            w.choose_played(ID, "op_friday", 0, &p).unwrap();
            let me = &w.players[0];
            assert_eq!(me.corners, corners);
            assert!(me.has_flag(flag));
            assert_eq!(me.situation.as_deref(), Some("crew"));
        }
    }

    #[test]
    fn the_round_pays_by_the_bag() {
        let mut w = at("op_round");
        let before = w.players[0].cash;
        let p = Played {
            bags: 5,
            ..played(&w, "op_round", 0)
        };
        w.choose_played(ID, "op_round", 0, &p).unwrap();
        assert_eq!(w.players[0].cash - before, ROUND);
        let mut w = at("op_round");
        let p = Played {
            bags: 5,
            caught: true,
            ..played(&w, "op_round", 0)
        };
        w.choose_played(ID, "op_round", 0, &p).unwrap();
        assert_eq!(w.players[0].cash - before, ROUND / 2);
    }

    #[test]
    fn a_result_from_another_game_is_refused() {
        let mut w = at("op_friday");
        let p = Played {
            seed: played(&w, "op_friday", 0).seed ^ 1,
            outcome: Outcome::Won,
            ..Played::default()
        };
        assert!(w.choose_played(ID, "op_friday", 0, &p).is_err());
        assert!(w.scene_open(ID, "op_page", 0).is_err());
        assert_eq!(w.scene_open(ID, "op_friday", 2), Ok(None));
    }

    #[test]
    fn the_gang_gets_the_name_it_was_given() {
        let mut w = at(GANG_CARD);
        assert!(w.name_gang(ID, " ", GANG_COLORS[0]).is_err());
        assert!(w.name_gang(ID, "The {power}", GANG_COLORS[0]).is_err());
        assert!(w.name_gang(ID, "Sixth Street", "red").is_err());
        w.name_gang(ID, "  Sixth   Street ", GANG_COLORS[1])
            .unwrap();
        let line = w.choose(ID, GANG_CARD, 0).unwrap();
        assert!(line.text.en.contains("Sixth Street"), "{}", line.text.en);
        assert!(!line.text.fr.contains("{gang}"));
    }

    #[test]
    fn the_question_moves_with_the_page_and_ends_with_it() {
        let mut p = at("op_call").players[0].clone();
        let mut asked = Vec::new();
        for step in 1..=7 {
            p.life.arcs.insert(PAGE.into(), step);
            asked.push(p.question().expect("a question").en);
        }
        asked.dedup();
        assert_eq!(asked.len(), 7);
        p.life.arcs.insert(PAGE.into(), 8);
        assert_eq!(p.question(), None);
    }

    #[test]
    fn only_the_opening_and_its_cards_are_played() {
        for s in situations().iter().chain(crate::life_events()) {
            for c in &s.choices {
                assert_eq!(c.play.is_some(), c.lost.is_some(), "{}", s.id);
            }
        }
    }

    /// Prints a life as its player reads it: `cargo test -p engine --lib read_two_years -- --ignored
    /// --nocapture`, with `SEED` for another life.
    #[test]
    #[ignore = "for reading, not for checking"]
    fn read_two_years() {
        let seed = std::env::var("SEED").map_or(7, |s| s.parse().unwrap());
        let mut w = world(seed);
        let mut read = std::collections::HashSet::new();
        for week in 0..104 {
            loop {
                let p = w.player(ID).unwrap().clone();
                for e in p
                    .ledger
                    .iter()
                    .filter(|e| read.insert((e.tick, e.text.en.clone())))
                {
                    println!("w{week:<3} {}", e.text.en);
                }
                let Some(card) = p.situation.clone() else {
                    break;
                };
                let s = situation(&card).unwrap();
                let who = s.speaker.as_deref().unwrap_or("-");
                let new = if p.knows(who) { "" } else { " (new)" };
                let i = (p.open_choices(s).iter().position(|o| *o)).unwrap_or(0);
                println!("     <{card}> [{who}{new}] {}: {}", s.title.en, s.body.en);
                println!("       -> {}", s.choices[i].label.en);
                w.choose(ID, &card, i).unwrap();
            }
            println!(
                "     goal: {} | ${}",
                w.player(ID).unwrap().goal().en,
                w.player(ID).unwrap().cash
            );
            for act in [
                crate::Act::TakeCorner,
                crate::Act::Dice,
                crate::Act::Collect,
            ] {
                w.act(ID, act).ok();
            }
            w.end_week(ID).unwrap();
        }
    }
}
