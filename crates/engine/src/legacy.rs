//! What stays when a life is over: its front page on the Wall, one keepsake (data/keepsakes.ron)
//! that can go into the pocket of the next life, and the road it did not take (data/wall.ron).

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

use crate::identity::Gender;
use crate::opening::{FIRST_NIGHT, Gang};
use crate::player::{Choice, GameError, PEffect, Player, Situation, Tone, tx};
use crate::world::{Text, World};

/// Marks the keepsake a player carries, among their flags.
const CARRIED: &str = "keepsake:";

/// One object a life can leave behind, and what it changes in the next one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Keepsake {
    pub id: String,
    pub name: Text,
    /// What it was, in the life that is over.
    pub memory: Text,
    /// What it may open, in the life to come.
    pub pocket: Text,
    #[serde(default)]
    endings: Vec<String>,
    #[serde(default)]
    flags: Vec<String>,
    #[serde(default)]
    arc: Option<(String, u8)>,
    #[serde(default)]
    effects: Vec<PEffect>,
    /// A card of its own, dealt just before one of the opening's.
    #[serde(default)]
    card: Option<Before>,
    /// One more choice on one of the opening's cards.
    #[serde(default)]
    adds: Option<Adds>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Before {
    before: String,
    card: Situation,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Adds {
    on: String,
    choice: Choice,
}

/// The last front page of a finished life, as it hangs on the wall.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FrontPage {
    /// Which life it was: the same one is never pinned twice.
    pub life: String,
    pub ending: String,
    pub name: String,
    #[serde(default)]
    pub nickname: String,
    pub portrait: String,
    #[serde(default)]
    pub gender: Gender,
    #[serde(default)]
    pub gang: Option<Gang>,
    pub city: String,
    /// The gang that ran the city, for the page's own text.
    #[serde(default)]
    pub power: Text,
    pub year: i32,
    pub age: u8,
    /// The keepsake this life left.
    pub keepsake: String,
    /// What it never did.
    #[serde(default)]
    pub road: Text,
}

/// The wall as the player sees it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Wall {
    /// Oldest first.
    pub pages: Vec<FrontPage>,
    /// The page of the life in play, when that life is over.
    #[serde(default)]
    pub now: Option<String>,
}

impl Wall {
    pub fn owns(&self, keepsake: &str) -> bool {
        self.pages.iter().any(|p| p.keepsake == keepsake)
    }

    /// How many different endings hang there.
    pub fn reached(&self) -> usize {
        let on_wall = |e: &&crate::Ending| self.pages.iter().any(|p| p.ending == e.id);
        crate::endings().iter().filter(on_wall).count()
    }
}

#[derive(Debug, Deserialize)]
struct Road {
    #[serde(default)]
    requires: Vec<String>,
    #[serde(default)]
    lacks: Vec<String>,
    #[serde(default)]
    below: Option<(String, u8)>,
    #[serde(default)]
    begun: Option<String>,
    line: Text,
}

#[derive(Debug, Deserialize)]
struct WallData {
    hints: Vec<(String, Text)>,
    roads: Vec<Road>,
}

fn wall_data() -> &'static WallData {
    static DATA: OnceLock<WallData> = OnceLock::new();
    DATA.get_or_init(|| {
        ron::from_str(include_str!("../../../data/wall.ron")).expect("data/wall.ron is valid")
    })
}

/// What the street says about an ending nobody has reached yet.
pub fn ending_hint(ending: &str) -> Option<&'static Text> {
    let hints = &wall_data().hints;
    hints.iter().find(|(id, _)| id == ending).map(|(_, t)| t)
}

pub fn keepsakes() -> &'static [Keepsake] {
    static CATALOG: OnceLock<Vec<Keepsake>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        ron::from_str(include_str!("../../../data/keepsakes.ron"))
            .expect("data/keepsakes.ron is valid")
    })
}

pub fn keepsake(id: &str) -> Option<&'static Keepsake> {
    keepsakes().iter().find(|k| k.id == id)
}

/// Adds the keepsakes' own cards and choices to the catalog. New choices go last, so the numbers
/// of the others stay the same.
pub(crate) fn add_to(all: &mut Vec<Situation>) {
    for k in keepsakes() {
        if let Some(a) = &k.adds
            && let Some(s) = all.iter_mut().find(|s| s.id == a.on)
        {
            s.choices.push(a.choice.clone());
        }
        all.extend(k.card.iter().map(|b| b.card.clone()));
    }
}

/// Whether this card belongs to a keepsake, and so to the opening.
pub(crate) fn is_keepsake_card(id: &str) -> bool {
    (keepsakes().iter()).any(|k| k.card.as_ref().is_some_and(|b| b.card.id == id))
}

impl Keepsake {
    /// How strongly this life earned it, best first: the long story it finished, how it ended,
    /// what else it lived through. `None` when it did not.
    fn earned(&self, p: &Player) -> Option<u8> {
        let ended = self
            .endings
            .iter()
            .any(|e| p.life.ending.as_ref() == Some(e));
        let arc = self.arc.as_ref().is_some_and(|(a, n)| p.arc(a) >= *n);
        let lived = self.flags.iter().any(|f| p.has_flag(f));
        [arc, ended, lived].iter().position(|x| *x).map(|n| n as u8)
    }
}

impl Player {
    /// The keepsake in this player's pocket.
    pub fn keepsake(&self) -> Option<&'static Keepsake> {
        self.flags
            .iter()
            .find_map(|f| f.strip_prefix(CARRIED))
            .and_then(keepsake)
    }

    /// The card that comes next in the opening: the keepsake's own, when it goes before this one.
    pub(crate) fn turned_by_keepsake(&self, next: Option<String>) -> Option<String> {
        let own = self
            .keepsake()
            .and_then(|k| k.card.as_ref())
            .filter(|b| next.as_ref() == Some(&b.before))
            .map(|b| &b.card.id)
            .filter(|id| !self.has_flag(&format!("seen:{id}")));
        own.cloned().or(next)
    }

    /// What a finished life leaves: something its owner does not have yet, if it can.
    fn leaves(&self, wall: &[FrontPage]) -> &'static Keepsake {
        let mine = |k: &Keepsake| wall.iter().any(|p| p.keepsake == k.id);
        (keepsakes().iter())
            .filter_map(|k| Some((mine(k), k.earned(self)?, k)))
            .min_by_key(|(mine, rank, _)| (*mine, *rank))
            .map_or(&keepsakes()[0], |(_, _, k)| k)
    }

    /// Something this life never did. Every page on the wall moves on to another one.
    fn road_not_taken(&self, turn: usize) -> Text {
        let open: Vec<&Road> = wall_data()
            .roads
            .iter()
            .filter(|r| r.requires.iter().all(|f| self.has_flag(f)))
            .filter(|r| !r.lacks.iter().any(|f| self.has_flag(f)))
            .filter(|r| r.below.as_ref().is_none_or(|(a, n)| self.arc(a) < *n))
            .filter(|r| r.begun.as_ref().is_none_or(|a| self.arc(a) > 0))
            .collect();
        self.says(&open[turn % open.len()].line)
    }
}

impl World {
    /// The name of this life on the wall. Every life is its own world, with its own seed.
    fn life_key(&self) -> String {
        format!("{:x}", self.seed)
    }

    /// The front page this life leaves, once it is over. `wall` is what already hangs there.
    pub fn front_page(&self, id: &str, wall: &[FrontPage]) -> Option<FrontPage> {
        let p = self.player(id)?;
        let ending = p.life.ending.clone()?;
        let city = self.cities.iter().find(|c| c.id == p.city);
        let power = city
            .map(|c| match &p.empire.ousted {
                Some(old) if c.owner == crate::YOU => old,
                _ => &c.owner,
            })
            .and_then(|id| self.power(id))
            .map_or_else(|| tx("", ""), |p| p.name.clone());
        Some(FrontPage {
            life: self.life_key(),
            ending,
            name: p.name.clone(),
            nickname: p.nickname.clone(),
            portrait: p.identity.portrait.clone(),
            gender: p.identity.gender,
            gang: p.gang.clone(),
            city: city.map_or_else(|| p.city.clone(), |c| c.name.clone()),
            power,
            year: p.life.year,
            age: p.life.age,
            keepsake: p.leaves(wall).id.clone(),
            road: p.road_not_taken(wall.len()),
        })
    }

    /// The name on the wall of the life `id` plays, when it is over.
    pub fn over(&self, id: &str) -> Option<String> {
        let p = self.player(id)?;
        p.life.ending.is_some().then(|| self.life_key())
    }

    /// Puts a keepsake in the pocket of a life that has not begun to play yet. Whether the player
    /// owns it is for the wall to say.
    pub fn carry_keepsake(&mut self, id: &str, what: &str) -> Result<(), GameError> {
        let tick = self.tick;
        let k = keepsake(what).ok_or(GameError::NoSuchChoice)?;
        let p = self.player_mut(id)?;
        let fresh = p.situation.as_deref() == Some(FIRST_NIGHT[0])
            && p.keepsake().is_none()
            && !p.flags.iter().any(|f| f.starts_with("seen:"));
        if !fresh {
            return Err(GameError::NotYourSituation);
        }
        p.flags.push(format!("{CARRIED}{}", k.id));
        p.apply(tick, &k.effects);
        p.situation = p.turned_by_keepsake(p.situation.clone());
        p.note(
            tick,
            tx(
                format!(
                    "In your pocket, for as long as you remember: {}.",
                    low(&k.name.en)
                ),
                format!("Dans ta poche, depuis toujours : {}.", low(&k.name.fr)),
            ),
            Tone::Plain,
        );
        Ok(())
    }
}

/// The name of an object inside a sentence: "A" and "The" lose their capital, names keep theirs.
fn low(name: &str) -> String {
    match name.split_once(' ') {
        Some((a @ ("A" | "The" | "Un" | "Une" | "Le" | "La"), rest)) => {
            format!("{} {rest}", a.to_lowercase())
        }
        _ => match name.strip_prefix("L'") {
            Some(rest) => format!("l'{rest}"),
            None => name.to_owned(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::{situation, situations};
    use crate::{endings, life_events};

    const ID: &str = "legacy-test-1";

    fn world() -> World {
        let mut w = crate::starting_world(11).unwrap();
        let city = w.cities[0].id.clone();
        w.join(ID, "Kid", "", &city).unwrap();
        w
    }

    fn pinned(ending: &str, wall: &[FrontPage]) -> FrontPage {
        let mut w = world();
        w.players[0].life.ending = Some(ending.into());
        w.front_page(ID, wall).expect("the life is over")
    }

    /// Plays the opening to its end with the choices `pick` makes; answers the cards seen.
    fn opening(w: &mut World, pick: impl Fn(&Situation, &[bool]) -> usize) -> Vec<String> {
        let mut seen = Vec::new();
        while w.players[0].in_first_night() {
            let id = w.players[0].situation.clone().unwrap();
            let s = situation(&id).expect("a card");
            let choice = pick(s, &w.players[0].open_choices(s));
            w.choose(ID, &id, choice).unwrap();
            seen.push(id);
            assert!(
                seen.len() < 20,
                "the opening goes round in circles: {seen:?}"
            );
        }
        seen
    }

    #[test]
    fn every_ending_has_its_hint_and_leaves_something() {
        for e in endings() {
            let hint = ending_hint(&e.id).unwrap_or_else(|| panic!("no hint for {}", e.id));
            for t in [&hint.en, &hint.fr] {
                assert!(!t.trim().is_empty(), "{}", e.id);
                assert!(t.split_whitespace().count() <= 12, "{}: {t}", e.id);
            }
            assert_ne!(hint.en, hint.fr);
            assert!(
                keepsakes().iter().any(|k| k.endings.contains(&e.id)),
                "{} leaves nothing",
                e.id
            );
        }
        assert_eq!(wall_data().hints.len(), endings().len());
    }

    #[test]
    fn every_keepsake_can_be_won_and_says_what_it_is() {
        let set: Vec<&String> = (situations().iter().chain(life_events()))
            .flat_map(|s| &s.choices)
            .flat_map(|c| &c.flags)
            .collect();
        for k in keepsakes() {
            for t in [&k.name, &k.memory, &k.pocket] {
                assert!(!t.en.is_empty() && !t.fr.is_empty(), "{}", k.id);
            }
            for e in &k.endings {
                assert!(crate::ending(e).is_some(), "{}: no ending {e}", k.id);
                // The keepsakes above it in the list are already on the wall: this one is left.
                let mut wall = Vec::new();
                while wall.iter().all(|p: &FrontPage| p.keepsake != k.id) {
                    wall.push(pinned(e, &wall));
                    assert!(wall.len() < 20, "{} is never left by {e}", k.id);
                }
            }
            for f in &k.flags {
                assert!(set.contains(&f), "{}: nothing sets {f}", k.id);
            }
            if let Some((arc, step)) = &k.arc {
                let last = life_events().iter().filter_map(|s| s.arc.as_ref());
                let last = last.filter(|(a, _)| a == arc).map(|(_, n)| *n).max();
                assert_eq!(last, Some(step - 1), "{}: {arc} never gets there", k.id);
            }
        }
    }

    #[test]
    fn a_life_leaves_what_it_lived_through_and_no_double_while_it_can() {
        let mut w = world();
        w.players[0].life.ending = Some("pops_store".into());
        assert_eq!(w.front_page(ID, &[]).unwrap().keepsake, "pencil");
        w.players[0].life.arcs.insert("the_page".into(), 8);
        let first = w.front_page(ID, &[]).unwrap();
        assert_eq!(first.keepsake, "apron");
        let wall = [first];
        let second = w.front_page(ID, &wall).unwrap();
        assert_eq!(second.keepsake, "pencil");
        assert_ne!(second.road, wall[0].road);
        let both = [wall[0].clone(), second];
        assert_eq!(w.front_page(ID, &both).unwrap().keepsake, "apron");
        // How it ended counts before the rest of what it lived through.
        w.players[0].flags.push("keeps_the_candle".into());
        assert_eq!(w.front_page(ID, &wall).unwrap().keepsake, "pencil");
        assert_eq!(w.front_page(ID, &both).unwrap().keepsake, "candle");
    }

    #[test]
    fn a_life_still_going_has_no_page() {
        let w = world();
        assert_eq!(w.front_page(ID, &[]), None);
        assert_eq!(w.over(ID), None);
    }

    #[test]
    fn a_keepsake_start_never_breaks_the_opening() {
        for k in keepsakes() {
            for choice in 0..4 {
                let mut w = world();
                w.carry_keepsake(ID, &k.id).unwrap();
                assert_eq!(w.players[0].keepsake(), Some(k));
                let seen = opening(&mut w, |_, open| {
                    if open.get(choice) == Some(&true) {
                        choice
                    } else {
                        0
                    }
                });
                let own = k.card.as_ref().map(|b| b.card.id.as_str());
                let base: Vec<&str> = (seen.iter().map(String::as_str))
                    .filter(|id| Some(*id) != own)
                    .collect();
                assert_eq!(base, FIRST_NIGHT, "{}", k.id);
                assert_eq!(seen.len(), FIRST_NIGHT.len() + usize::from(own.is_some()));
                let p = &w.players[0];
                assert_eq!(p.arc("the_page"), 1, "{}", k.id);
                assert_eq!(p.crew.len(), 2, "{}", k.id);
                assert!(p.has_flag("dutch_fell"), "{}", k.id);
            }
        }
    }

    #[test]
    fn every_keepsake_changes_the_story_of_the_first_minutes() {
        for k in keepsakes() {
            assert!(k.card.is_some() != k.adds.is_some(), "{}", k.id);
            if let Some(b) = &k.card {
                assert!(FIRST_NIGHT.contains(&b.before.as_str()), "{}", k.id);
                for c in &b.card.choices {
                    assert_eq!(c.next.as_ref(), Some(&b.before), "{}", k.id);
                    assert!(c.label.en.split_whitespace().count() <= 6, "{}", k.id);
                }
                for t in [&b.card.body.en, &b.card.body.fr] {
                    assert!(t.split_whitespace().count() <= 42, "{}: {t}", k.id);
                }
            }
            if let Some(a) = &k.adds {
                assert!(FIRST_NIGHT.contains(&a.on.as_str()), "{}", k.id);
                assert_eq!(a.choice.requires, [format!("keepsake:{}", k.id)]);
                // Without it in the pocket, the choice is not there.
                let s = situation(&a.on).unwrap();
                let w = world();
                assert_eq!(
                    w.players[0].open_choices(s).last(),
                    Some(&false),
                    "{}",
                    k.id
                );
            }
        }
    }

    #[test]
    fn a_keepsake_is_no_head_start_in_money_or_men() {
        let mut plain = world();
        opening(&mut plain, |_, _| 0);
        let plain = &plain.players[0];
        for k in keepsakes() {
            let mut w = world();
            w.carry_keepsake(ID, &k.id).unwrap();
            // Takes whatever the keepsake offers.
            opening(&mut w, |s, open| {
                let own = |c: &Choice| c.requires.iter().any(|f| f.starts_with(CARRIED));
                (s.choices.iter().zip(open))
                    .position(|(c, o)| *o && own(c))
                    .unwrap_or(0)
            });
            let p = &w.players[0];
            assert!(
                p.cash <= plain.cash + 80,
                "{}: {} {}",
                k.id,
                p.cash,
                plain.cash
            );
            assert!(p.respect <= plain.respect + 5, "{}", k.id);
            assert_eq!(p.crew.len(), plain.crew.len());
        }
    }

    #[test]
    fn a_keepsake_goes_in_only_before_the_first_card() {
        let mut w = world();
        assert!(w.carry_keepsake(ID, "nothing").is_err());
        w.choose(ID, FIRST_NIGHT[0], 0).unwrap();
        assert!(w.carry_keepsake(ID, "badge").is_err());
        let mut w = world();
        w.carry_keepsake(ID, "badge").unwrap();
        assert!(w.carry_keepsake(ID, "candle").is_err());
        assert!(
            w.players[0]
                .ledger
                .last()
                .unwrap()
                .text
                .en
                .contains("Brody")
        );
    }
}
