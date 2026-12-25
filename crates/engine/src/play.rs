//! The playable energy actions. The engine deals each short game (`Opening`), the page plays it,
//! and what happened comes back as a `Played`: the engine decides what it is worth.
//!
//! Played on average, a game pays about what the action pays on its own ("Auto"); played well,
//! more. The secrets of the people who want in never leave this file: the page gets their words.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::hood::{Approach, Blocker, Holder, corner};
use crate::identity::Temperament;
use crate::law::Cause;
use crate::player::{
    Act, CrewMember, Due, Entry, GameError, Later, PEffect, Player, Tone, Trait, tx,
};
use crate::powers::{COOL, LOYALTY};
use crate::progress::Perk;
use crate::rng::Rng;
use crate::world::Text;

/// What the pot holds after 0 to 5 won throws, in percent of the stake.
const POT: [i64; 6] = [0, 90, 180, 320, 520, 900];
/// Average play then pays about what a night of dice pays on Auto (see the tests).
const STAKE: i64 = 36;
const STAKE_SMART: i64 = 9;
/// Bags in an average round of the corners.
const BAGS: i64 = 5;
/// How far the heat falls by the number of times they saw you.
const HIDE: [i16; 4] = [-19, -13, -8, -5];

/// A game ready to be played, with everything the page may know about it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Opening {
    /// Energy, spent when the result comes in.
    pub cost: u8,
    /// All of the game's luck. It comes back with the result, so a result only fits its own game.
    pub seed: u32,
    #[serde(flatten)]
    pub game: Game,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "game", rename_all = "lowercase")]
pub enum Game {
    Dice {
        /// Dollars kept after 0 to 5 won throws.
        pays: [i64; 6],
        hustler: bool,
        muscle: bool,
    },
    Corner {
        corner: String,
        approach: Approach,
        held: Holder,
        odds: u8,
        crew: Vec<Mate>,
    },
    /// Buying a corner: the page says what was paid.
    Haggle {
        corner: String,
        held: Holder,
        odds: u8,
        /// The asking price, and what the player has to pay it with.
        price: i64,
        cash: i64,
    },
    /// Winning a corner with words.
    Talk {
        corner: String,
        held: Holder,
        odds: u8,
        crew: Vec<Mate>,
    },
    /// Asking around before going for a corner.
    Watch {
        corner: String,
        held: Holder,
    },
    Collect {
        corners: u32,
        heat: u8,
        /// Dollars for five bags.
        take: i64,
    },
    Recruit {
        hire: i64,
        people: Vec<Someone>,
    },
    Hide {
        heat: u8,
        careful: bool,
        /// Not at home: in the precinct, after a card on the wall.
        #[serde(default)]
        precinct: bool,
    },
    Heist(crate::heist::Job),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mate {
    pub name: String,
    #[serde(rename = "trait")]
    pub trait_: Trait,
    /// How good they got: 0 for a rookie, 3 for a legend.
    #[serde(default)]
    pub level: u8,
    /// A portrait id, or empty.
    #[serde(default)]
    pub face: String,
}

impl Mate {
    pub(crate) fn of(m: &CrewMember) -> Mate {
        Mate {
            name: m.name.clone(),
            trait_: m.trait_,
            level: m.level() as u8,
            face: m.face.clone(),
        }
    }
}

impl Game {
    /// The game a way of taking a place is played with.
    pub(crate) fn taking(
        approach: Approach,
        corner: String,
        held: Holder,
        odds: &crate::Odds,
        cash: i64,
        crew: Vec<Mate>,
    ) -> Game {
        let (chance, price) = (odds.chance, odds.cash);
        match approach {
            Approach::Force => Game::Corner {
                corner,
                approach,
                held,
                odds: chance,
                crew,
            },
            Approach::Pay => Game::Haggle {
                corner,
                held,
                odds: chance,
                price,
                cash,
            },
            Approach::Talk => Game::Talk {
                corner,
                held,
                odds: chance,
                crew,
            },
        }
    }
}

/// Somebody who wants in, as the player sees them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Someone {
    pub name: String,
    #[serde(rename = "trait")]
    pub trait_: Trait,
    /// A portrait id.
    pub face: String,
    pub claim: Text,
    pub answers: Answers,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Answers {
    pub who: Text,
    pub why: Text,
    pub money: Text,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Won,
    #[default]
    Backed,
    Lost,
}

/// What the page says happened. Each game fills its own fields; every number is clamped here.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Played {
    pub seed: u32,
    pub rounds: u8,
    pub bust: bool,
    pub knife: bool,
    pub outcome: Outcome,
    pub edge: u8,
    pub bags: u8,
    pub caught: bool,
    pub pick: Option<u8>,
    pub seen: u8,
    /// A robbery: what is in the bag, in percent of an average one.
    pub bag: u8,
    /// A deal: what was paid, in percent of the asking price. 0 means the asking price.
    pub paid: u8,
    /// A stakeout: what was noticed, 0 to 3.
    pub found: u8,
}

impl Played {
    /// What a deal really cost, for a player who has `cash`.
    pub(crate) fn price(&self, asked: i64, cash: i64) -> i64 {
        let percent = match self.paid {
            0 => 100,
            p => p.clamp(50, 200),
        };
        (asked * i64::from(percent) / 100).min(cash)
    }
}

/// One kind of person who wants in, from data/recruits.ron.
#[derive(Clone, Debug, Deserialize)]
struct Hopeful {
    id: String,
    good: bool,
    trait_: Trait,
    loyalty: u8,
    /// The question whose answer gives them away.
    #[cfg_attr(not(test), allow(dead_code))]
    tell: String,
    claim: Text,
    who: Text,
    why: Text,
    money: Text,
    /// What they hide: it comes out later, unless they have left by then.
    later: Vec<Later>,
}

fn hopefuls() -> &'static [Hopeful] {
    static ALL: OnceLock<Vec<Hopeful>> = OnceLock::new();
    ALL.get_or_init(|| {
        ron::from_str(include_str!("../../../data/recruits.ron"))
            .expect("data/recruits.ron is valid")
    })
}

/// Portraits nobody in the story uses, with the first names that go with them.
pub(crate) const FACES: [(&str, bool); 7] = [
    ("p-dana", true),
    ("p-daria", true),
    ("p-helen", true),
    ("p-katrin", true),
    ("p-daniel", false),
    ("p-glasses", false),
    ("p-larin", false),
];
pub(crate) const WOMEN: [&str; 10] = [
    "Dee", "Toni", "Vera", "Tasha", "Kiki", "Rosa", "Lena", "Connie", "Nadia", "Faye",
];
const MEN: [&str; 10] = [
    "Ray", "Nico", "Benny", "Sal", "Rico", "Manny", "Lenny", "Wes", "Otis", "Felix",
];

fn shuffle<T>(rng: &mut Rng, list: &mut [T]) {
    for i in (1..list.len()).rev() {
        list.swap(i, rng.range(0, i as i64) as usize);
    }
}

fn swap(text: &Text, name: &str) -> Text {
    tx(
        text.en.replace("{name}", name),
        text.fr.replace("{name}", name),
    )
}

impl Player {
    /// The luck of the next game: it stays the same until an action is spent, so closing a game
    /// and opening it again deals the same one.
    pub(crate) fn deal(&self, luck: u64, tick: u64) -> (u32, Rng) {
        let mut rng = Rng::for_tick(
            luck ^ 0x504C_4159,
            tick.wrapping_mul(1_000).wrapping_add(self.actions),
        );
        ((rng.next_u64() >> 33) as u32, rng)
    }

    fn has_trait_in_crew(&self, t: Trait) -> bool {
        self.crew.iter().any(|m| m.trait_ == t && m.away == 0)
    }

    pub(crate) fn dice_pays(&self) -> [i64; 6] {
        let smart = self.has_trait_in_crew(Trait::Smart);
        let stake = STAKE + if smart { STAKE_SMART } else { 0 };
        POT.map(|p| self.sway("dice", stake * p / 100))
    }

    pub(crate) fn round_take(&self) -> i64 {
        let take = self.corners as i64 * 15 * (4 + self.perks(Perk::CollectBonus) as i64) / 4;
        self.sway("bags", take)
    }

    /// The three people of this game, secrets included: only the engine sees this list.
    fn hopefuls(&self, rng: &mut Rng) -> Vec<(Someone, &'static Hopeful)> {
        let met = |h: &Hopeful| self.flags.iter().any(|f| f == &format!("met:{}", h.id));
        let mut all: Vec<&Hopeful> = hopefuls().iter().collect();
        shuffle(rng, &mut all);
        // New faces first; the ones already hired come back only when nobody else is left.
        all.sort_by_key(|h| met(h));
        let mut trio: Vec<&Hopeful> = Vec::with_capacity(3);
        for good in [true, false] {
            trio.extend(all.iter().find(|h| h.good == good));
        }
        let third = all.iter().find(|h| trio.iter().all(|t| t.id != h.id));
        trio.extend(third);
        shuffle(rng, &mut trio);

        let mut faces = FACES.to_vec();
        faces.retain(|(f, _)| *f != self.identity.portrait);
        shuffle(rng, &mut faces);
        let (mut women, mut men) = (WOMEN.to_vec(), MEN.to_vec());
        for names in [&mut women, &mut men] {
            shuffle(rng, names);
            // A first name already in the crew goes to the back of the list.
            names.sort_by_key(|n| {
                self.crew
                    .iter()
                    .any(|m| m.name.split(' ').next() == Some(*n))
            });
        }
        let mut last = crate::player::LAST.to_vec();
        shuffle(rng, &mut last);
        trio.into_iter()
            .enumerate()
            .map(|(i, h)| {
                let (face, woman) = faces[i];
                let first = if woman { women[i] } else { men[i] };
                // Two people never answer to the same name: the ledger could not tell them apart.
                let name = last
                    .iter()
                    .skip(i)
                    .step_by(3)
                    .map(|l| format!("{first} {l}"))
                    .find(|n| self.crew.iter().all(|m| &m.name != n))
                    .unwrap_or_else(|| format!("{first} {} II", last[i]));
                let someone = Someone {
                    name,
                    trait_: h.trait_,
                    face: face.into(),
                    claim: h.claim.clone(),
                    answers: Answers {
                        who: h.who.clone(),
                        why: h.why.clone(),
                        money: h.money.clone(),
                    },
                };
                (someone, h)
            })
            .collect()
    }

    /// Deals the game of an action. The same refusals as the action itself; `None` when there is
    /// nothing to play and the plain action should answer instead (no corner to collect from,
    /// nobody to hire, a corner bought with cash).
    pub(crate) fn play_open(
        &self,
        luck: u64,
        tick: u64,
        act: Act,
        target: &str,
        approach: Approach,
    ) -> Result<Option<Opening>, GameError> {
        if self.in_first_night() {
            return Err(GameError::FirstNightFirst);
        }
        if self.hustle < act.cost() {
            return Err(GameError::NoHustle);
        }
        let (seed, mut rng) = self.deal(luck, tick);
        let game = match act {
            Act::Dice => Game::Dice {
                pays: self.dice_pays(),
                hustler: self.has_trait_in_crew(Trait::Smart),
                muscle: self.has_trait_in_crew(Trait::Muscle),
            },
            Act::Collect if self.corners == 0 => return Ok(None),
            Act::Collect => Game::Collect {
                corners: self.corners,
                heat: self.heat,
                take: self.round_take(),
            },
            Act::Recruit if !self.can_recruit() => return Ok(None),
            Act::Recruit => Game::Recruit {
                hire: self.recruit_cost(),
                people: self
                    .hopefuls(&mut rng)
                    .into_iter()
                    .map(|(s, _)| s)
                    .collect(),
            },
            Act::LayLow => Game::Hide {
                heat: self.heat,
                careful: self.identity.temperament == Temperament::Careful,
                precinct: false,
            },
            Act::TakeCorner => {
                corner(target).ok_or(GameError::NoSuchCorner)?;
                let odds = self.odds(target, approach);
                match odds.blocker {
                    Some(Blocker::NoHustle) => return Err(GameError::NoHustle),
                    Some(_) => return Err(GameError::CannotTake),
                    None => {}
                }
                let crew = self.crew.iter().filter(|m| m.up()).map(Mate::of).collect();
                let held = self.holder(target);
                Game::taking(approach, target.to_owned(), held, &odds, self.cash, crew)
            }
        };
        Ok(Some(Opening {
            cost: act.cost(),
            seed,
            game,
        }))
    }

    /// Pays out a game that was played. Every refusal comes before anything is spent.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn play_act(
        &mut self,
        luck: u64,
        tick: u64,
        rng: &mut Rng,
        act: Act,
        target: &str,
        approach: Approach,
        played: &Played,
    ) -> Result<Entry, GameError> {
        let opening = self
            .play_open(luck, tick, act, target, approach)?
            .ok_or(GameError::CannotTake)?;
        if opening.seed != played.seed {
            return Err(GameError::StaleGame);
        }
        if act == Act::TakeCorner {
            return self.take_played(tick, rng, target, approach, played);
        }
        let (text, tone) = match act {
            Act::Dice => self.play_dice(tick, played),
            Act::Collect => self.play_collect(tick, played),
            Act::Recruit => self.play_recruit(luck, tick, played),
            _ => self.play_hide(tick, played),
        };
        self.hustle -= act.cost();
        self.actions += 1;
        self.after_act(tick, act, tone == Tone::Good);
        self.note(tick, text, tone);
        Ok(self.ledger.last().cloned().expect("just written"))
    }

    fn play_dice(&mut self, tick: u64, played: &Played) -> (Text, Tone) {
        self.apply(tick, &[PEffect::Heat(2)]);
        let rounds = played.rounds.min(5) as usize;
        let pot = self.dice_pays()[rounds];
        if played.bust {
            return (
                tx(
                    "Dice on the stoop. One throw too many, and the pot went down the street without you.",
                    "Dés sur le perron. Un lancer de trop, et le pot est reparti sans toi.",
                ),
                Tone::Bad,
            );
        }
        if pot == 0 {
            return (
                tx(
                    "You watched the dice roll and kept your money in your pocket.",
                    "Tu as regardé les dés rouler et gardé ton argent en poche.",
                ),
                Tone::Plain,
            );
        }
        if played.knife && self.has_trait_in_crew(Trait::Muscle) {
            self.cash += pot;
            self.respect += 4;
            return (
                tx(
                    format!(
                        "Dice on the stoop: ${pot}. A sore loser pulled a knife; your muscle put it away. Respect up."
                    ),
                    format!(
                        "Dés sur le perron : {pot} $. Un mauvais perdant a sorti un couteau ; ton gros bras l'a calmé. Respect en hausse."
                    ),
                ),
                Tone::Good,
            );
        }
        if played.knife {
            let kept = pot * 7 / 10;
            self.cash += kept;
            self.respect -= 2;
            return (
                tx(
                    format!(
                        "A sore loser pulled a knife and walked off with part of the pot. You kept ${kept}."
                    ),
                    format!(
                        "Un mauvais perdant a sorti un couteau et filé avec une partie du pot. Il te reste {kept} $."
                    ),
                ),
                Tone::Bad,
            );
        }
        self.cash += pot;
        let text = if rounds == 5 {
            self.respect += 2;
            tx(
                format!("Five throws, five wins. ${pot}, and the whole stoop on its feet."),
                format!(
                    "Cinq lancers, cinq gagnants. {pot} $, et tout le perron s'est levé pour voir ça."
                ),
            )
        } else {
            tx(
                format!("Dice on the stoop. You walked away on time with ${pot}."),
                format!("Dés sur le perron. Tu es parti[|e] à temps avec {pot} $."),
            )
        };
        (text, Tone::Good)
    }

    fn play_collect(&mut self, tick: u64, played: &Played) -> (Text, Tone) {
        let full = self.round_take() * played.bags.min(10) as i64 / BAGS;
        let take = if played.caught { full / 2 } else { full };
        self.cash += take;
        let heat = if played.caught { 8 } else { 3 };
        self.apply(tick, &[PEffect::Heat(heat), PEffect::Standing(-1)]);
        if played.caught {
            let mut text = tx(
                format!(
                    "The patrol turned in while you were still on the street. Half the bags went down a drain. ${take} left."
                ),
                format!(
                    "La patrouille est arrivée alors que tu étais encore dans la rue. La moitié des sacs a fini dans l'égout. Il reste {take} $."
                ),
            );
            self.leave_clue_home(tick, Cause::Round, &mut text);
            return (text, Tone::Bad);
        }
        if take == 0 {
            return (
                tx(
                    "You went home before the first envelope.",
                    "Tu es rentré[|e] avant la première enveloppe.",
                ),
                Tone::Plain,
            );
        }
        let n = self.corners;
        let text = if n == 1 {
            tx(
                format!(
                    "Made the rounds on your corner and got out before the patrol. ${take} in envelopes."
                ),
                format!(
                    "Tournée de ton coin de rue, et fini avant la patrouille. {take} $ en enveloppes."
                ),
            )
        } else {
            tx(
                format!(
                    "Made the rounds on your {n} corners and got out before the patrol. ${take} in envelopes."
                ),
                format!(
                    "Tournée de tes {n} coins de rue, et fini avant la patrouille. {take} $ en enveloppes."
                ),
            )
        };
        (text, Tone::Good)
    }

    fn play_recruit(&mut self, luck: u64, tick: u64, played: &Played) -> (Text, Tone) {
        let people = self.hopefuls(&mut self.deal(luck, tick).1);
        let Some((who, h)) = played.pick.and_then(|i| people.get(i as usize)) else {
            return (
                tx(
                    "Three people wanted in. You sent all three home. Better an empty chair than the wrong friend.",
                    "Trois personnes voulaient entrer. Tu les as renvoyées toutes les trois. Mieux vaut une chaise vide qu'un faux ami.",
                ),
                Tone::Plain,
            );
        };
        let cost = self.recruit_cost();
        self.cash -= cost;
        let loyalty = h.loyalty + self.edge("welcome", LOYALTY) as u8;
        self.crew.push(CrewMember {
            face: who.face.clone(),
            ..CrewMember::new(who.name.clone(), h.trait_, loyalty)
        });
        let met = format!("met:{}", h.id);
        if !self.flags.contains(&met) {
            self.flags.push(met);
        }
        for l in &h.later {
            self.scheduled.push(Due {
                due: tick + l.in_ticks,
                effects: l
                    .effects
                    .iter()
                    .map(|e| match e {
                        PEffect::Lose(_) => PEffect::Lose(who.name.clone()),
                        e => e.clone(),
                    })
                    .collect(),
                note: swap(&l.note, &who.name),
                tone: l.tone,
                who: Some(who.name.clone()),
            });
        }
        (
            tx(
                format!(
                    "{} is in. ${cost} and a handshake. You'll soon know if you chose well.",
                    who.name
                ),
                format!(
                    "{} est dans le coup. {cost} $ et une poignée de main. Tu sauras bientôt si c'était le bon choix.",
                    who.name
                ),
            ),
            Tone::Good,
        )
    }

    fn play_hide(&mut self, tick: u64, played: &Played) -> (Text, Tone) {
        let seen = played.seen.min(3) as usize;
        let careful = self.identity.temperament == Temperament::Careful;
        let cool = if careful {
            HIDE[seen] * 3 / 2
        } else {
            HIDE[seen]
        } - self.edge("ghost", COOL.into()) as i16;
        self.apply(tick, &[PEffect::Heat(cool), PEffect::Standing(1)]);
        self.life.health = (self.life.health + 3).min(100);
        let mut text = match seen {
            0 => tx(
                "They searched the whole building and never saw you. By morning, the case had other problems.",
                "Ils ont fouillé tout l'immeuble sans jamais te voir. Au matin, ils avaient d'autres soucis.",
            ),
            1 => tx(
                "One flashlight found your shoulder, once. You were gone before it came back. The heat cooled.",
                "Une lampe a trouvé ton épaule, une fois. À son retour, plus personne. Ça s'est calmé.",
            ),
            2 => tx(
                "They saw you twice and wrote down a coat. It cooled a little.",
                "Ils t'ont vu[|e] deux fois et ont noté la couleur de ton manteau. Ça s'est un peu calmé.",
            ),
            _ => tx(
                "They saw you, and they have a description now. At least the night is over.",
                "Ils t'ont vu[|e], et ils ont une description. Au moins, la nuit est finie.",
            ),
        };
        if seen == 3 {
            let roofs = tx("The roofs", "Les toits");
            self.leave_clue(tick, Cause::Seen, &roofs, &mut text);
        }
        (text, Tone::Plain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hood::corners;
    use crate::world::World;
    use crate::{HUSTLE_MAX, starting_world};

    const ME: &str = "player-play";
    const NEED: [Act; 5] = [
        Act::Dice,
        Act::Collect,
        Act::Recruit,
        Act::TakeCorner,
        Act::LayLow,
    ];

    fn world(seed: u64) -> World {
        let mut w = starting_world(seed).unwrap();
        let city = w.cities[0].id.clone();
        w.join(ME, "Rosa", "", &city).unwrap();
        let p = w.player_mut(ME).unwrap();
        p.situation = None;
        p.cash = 1_000;
        p.hustle = HUSTLE_MAX;
        w
    }

    fn own(w: &mut World, n: usize) {
        let p = w.player_mut(ME).unwrap();
        p.ensure_hood();
        for s in p.hood.iter_mut().take(n) {
            s.holder = Holder::You;
        }
        p.sync_corners();
    }

    fn crew(w: &mut World, t: Trait) {
        w.player_mut(ME)
            .unwrap()
            .crew
            .push(CrewMember::new("Lulu Reyes", t, 60));
    }

    fn open(w: &World, act: Act) -> Opening {
        w.play_open(ME, act, "", Approach::Force).unwrap().unwrap()
    }

    fn play(w: &mut World, act: Act, mut r: Played) -> Entry {
        r.seed = open(w, act).seed;
        w.play_act(ME, act, "", Approach::Force, &r).unwrap()
    }

    #[test]
    fn the_same_game_is_dealt_until_an_action_is_spent() {
        let mut w = world(3);
        let before = w.player(ME).unwrap().clone();
        let first = open(&w, Act::Recruit);
        assert_eq!(first, open(&w, Act::Recruit));
        assert_eq!(&before, w.player(ME).unwrap(), "opening costs nothing");
        play(&mut w, Act::Dice, Played::default());
        assert_ne!(first.seed, open(&w, Act::Recruit).seed);
    }

    #[test]
    fn a_result_only_fits_its_own_game() {
        let mut w = world(3);
        let r = Played {
            seed: open(&w, Act::Dice).seed,
            rounds: 3,
            ..Default::default()
        };
        w.play_act(ME, Act::Dice, "", Approach::Force, &r).unwrap();
        let before = w.player(ME).unwrap().clone();
        let again = w.play_act(ME, Act::Dice, "", Approach::Force, &r);
        assert_eq!(again, Err(GameError::StaleGame));
        assert_eq!(&before, w.player(ME).unwrap(), "a refusal costs nothing");
    }

    #[test]
    fn the_same_refusals_as_the_plain_actions() {
        let mut w = world(3);
        assert_eq!(
            w.play_open(ME, Act::Collect, "", Approach::Force),
            Ok(None),
            "no corner to collect from"
        );
        let c = &corners()[0].id;
        w.player_mut(ME).unwrap().cash = 0;
        assert_eq!(w.play_open(ME, Act::Recruit, "", Approach::Force), Ok(None));
        w.player_mut(ME).unwrap().hustle = 0;
        for act in NEED {
            let r = w.play_open(ME, act, c, Approach::Force);
            assert_eq!(r, Err(GameError::NoHustle), "{act:?}");
        }
        let p = w.player_mut(ME).unwrap();
        p.hustle = HUSTLE_MAX;
        p.situation = Some(crate::RAID_DOOR.into());
        for act in NEED {
            assert!(w.play_open(ME, act, c, Approach::Force).is_err());
        }
    }

    #[test]
    fn wild_numbers_are_clamped() {
        let mut w = world(5);
        own(&mut w, 4);
        let wild = Played {
            rounds: 255,
            bags: 255,
            seen: 255,
            edge: 255,
            pick: Some(255),
            ..Default::default()
        };
        let p = w.player(ME).unwrap().clone();
        play(&mut w, Act::Dice, wild.clone());
        assert_eq!(w.player(ME).unwrap().cash, p.cash + STAKE * 9);
        play(&mut w, Act::Collect, wild.clone());
        assert_eq!(w.player(ME).unwrap().cash, p.cash + STAKE * 9 + 4 * 15 * 2);
        play(&mut w, Act::Recruit, wild.clone());
        play(&mut w, Act::LayLow, wild);
        let q = w.player(ME).unwrap();
        assert_eq!(q.crew, p.crew, "nobody was picked");
        assert_eq!(q.actions, p.actions + 4);
    }

    #[test]
    fn a_bust_a_knife_and_the_patrol_cost_what_they_say() {
        let mut w = world(7);
        own(&mut w, 2);
        // No goal of the jobs board may pay out in the middle of the count.
        let p = w.player_mut(ME).unwrap();
        p.settle_jobs(1);
        p.jobs.iter_mut().for_each(|j| j.target = 9_999);
        let cash = |w: &World| w.player(ME).unwrap().cash;
        let was = cash(&w);
        let dice = |rounds, bust, knife| Played {
            rounds,
            bust,
            knife,
            ..Default::default()
        };
        play(&mut w, Act::Dice, dice(4, true, false));
        assert_eq!(cash(&w), was);
        play(&mut w, Act::Dice, dice(3, false, true));
        assert_eq!(cash(&w), was + STAKE * 32 / 10 * 7 / 10);
        crew(&mut w, Trait::Muscle);
        let (was, respect) = (cash(&w), w.player(ME).unwrap().respect);
        play(&mut w, Act::Dice, dice(3, false, true));
        assert_eq!(cash(&w), was + STAKE * 32 / 10);
        assert_eq!(w.player(ME).unwrap().respect, respect + 4);
        let (was, heat) = (cash(&w), w.player(ME).unwrap().heat);
        let bags = Played {
            bags: 10,
            caught: true,
            ..Default::default()
        };
        play(&mut w, Act::Collect, bags);
        assert_eq!(cash(&w), was + 30, "half of the ten bags");
        assert!(w.player(ME).unwrap().heat >= heat + 7);
    }

    #[test]
    fn hiding_well_cools_more_than_hiding_badly() {
        let cooled = |seen| {
            let mut w = world(7);
            w.player_mut(ME).unwrap().heat = 60;
            let r = Played {
                seen,
                ..Default::default()
            };
            play(&mut w, Act::LayLow, r);
            assert_eq!(w.player(ME).unwrap().hustle, HUSTLE_MAX - 1);
            60 - w.player(ME).unwrap().heat
        };
        let fell: Vec<u8> = (0..4).map(cooled).collect();
        assert_eq!(fell, [19, 13, 8, 5]);
        // Auto cools 12.
        assert!(fell[0] * 10 >= 12 * 15 && fell[3] * 2 <= 12);
    }

    #[test]
    fn a_standoff_decides_the_corner() {
        let target = corners()[0].id.as_str();
        let run = |outcome, edge| {
            let mut w = world(9);
            crew(&mut w, Trait::Loyal);
            let o = w
                .play_open(ME, Act::TakeCorner, target, Approach::Force)
                .unwrap()
                .unwrap();
            assert!(matches!(&o.game, Game::Corner { crew, .. } if crew.len() == 1));
            let r = Played {
                seed: o.seed,
                outcome,
                edge,
                ..Default::default()
            };
            let was = w.player(ME).unwrap().clone();
            w.play_act(ME, Act::TakeCorner, target, Approach::Force, &r)
                .unwrap();
            (was, w.player(ME).unwrap().clone())
        };
        let (was, won) = run(Outcome::Won, 1);
        assert_eq!(won.holder(target), Holder::You);
        assert_eq!(won.hustle, was.hustle - 2);
        assert!(won.life.health < was.life.health);
        let (was, clean) = run(Outcome::Won, 3);
        assert_eq!(clean.life.health, was.life.health);
        assert!(clean.respect >= won.respect + 3);
        let (was, backed) = run(Outcome::Backed, 0);
        assert_ne!(backed.holder(target), Holder::You);
        assert_eq!((backed.cash, backed.heat), (was.cash, was.heat));
        assert_eq!(backed.respect, was.respect - 1);
        assert_eq!(backed.hustle, was.hustle - 2);
        let (was, lost) = run(Outcome::Lost, 0);
        assert!(lost.cash < was.cash && lost.respect == was.respect - 3);
    }

    #[test]
    fn three_different_people_always_want_in() {
        for seed in 0..300 {
            let mut w = world(seed);
            let p = w.player_mut(ME).unwrap();
            p.identity.portrait = FACES[seed as usize % 7].0.into();
            let people = p.hopefuls(&mut p.deal(seed, 0).1);
            assert_eq!(people.len(), 3);
            assert!(people.iter().any(|(_, h)| h.good) && people.iter().any(|(_, h)| !h.good));
            for i in 0..3 {
                assert_ne!(people[i].0.face, p.identity.portrait);
                for j in 0..i {
                    assert_ne!(people[i].1.id, people[j].1.id);
                    assert_ne!(people[i].0.name, people[j].0.name);
                    assert_ne!(people[i].0.face, people[j].0.face);
                }
            }
        }
    }

    #[test]
    fn the_page_never_sees_a_secret() {
        for seed in 0..60 {
            let sent = ron::to_string(&open(&world(seed), Act::Recruit)).unwrap();
            for h in hopefuls() {
                assert!(!sent.contains(&format!("\"{}\"", h.id)), "{}", h.id);
                for l in &h.later {
                    let start: String = l.note.en.replace("{name}", "").chars().take(24).collect();
                    assert!(!sent.contains(start.trim()));
                }
            }
            for word in ["good", "loyalty", "later", "tell", "met:"] {
                assert!(!sent.contains(&format!("{word}:")), "{word} in {sent}");
            }
        }
    }

    #[test]
    fn a_secret_comes_out_weeks_later_and_only_if_they_are_still_there() {
        let mut found = 0;
        for seed in 0..80 {
            let mut w = world(seed);
            let (luck, tick) = (w.seed ^ crate::rng::fnv(ME), w.tick);
            let p = w.player(ME).unwrap();
            let people = p.hopefuls(&mut p.deal(luck, tick).1);
            let Some(i) = people.iter().position(|(_, h)| h.id == "thief") else {
                continue;
            };
            found += 1;
            let name = people[i].0.name.clone();
            let r = Played {
                pick: Some(i as u8),
                ..Default::default()
            };
            let said = play(&mut w, Act::Recruit, r);
            assert!(said.text.en.starts_with(&name));
            let p = w.player_mut(ME).unwrap();
            assert!(p.crew.iter().any(|m| m.name == name));
            assert!(p.flags.iter().any(|f| f == "met:thief"));
            let due = p.scheduled[0].due;
            assert!(due > tick + 48);
            let mut gone = p.clone();
            gone.crew.clear();
            for q in [&mut *p, &mut gone] {
                q.tick(due, &mut Rng::for_tick(1, due));
            }
            let told = |q: &Player| q.ledger.iter().any(|e| e.text.en.contains("coffee can"));
            assert!(told(p) && !told(&gone));
            assert!(!p.crew.iter().any(|m| m.name == name), "the thief left");
        }
        assert!(found > 3);
    }

    #[test]
    fn everyone_who_wants_in_is_written_in_both_languages() {
        let all = hopefuls();
        assert!((12..=20).contains(&all.len()));
        for h in all {
            assert!(["who", "why", "money"].contains(&h.tell.as_str()));
            let later = h.later.iter().map(|l| &l.note);
            for t in [&h.claim, &h.who, &h.why, &h.money]
                .into_iter()
                .chain(later.clone())
            {
                assert!(
                    !t.en.is_empty() && !t.fr.is_empty() && t.en != t.fr,
                    "{t:?}"
                );
            }
            for t in later {
                assert!(t.en.contains("{name}") && t.fr.contains("{name}"), "{t:?}");
            }
            assert!(h.good || !h.later.is_empty(), "{} hides nothing", h.id);
            for l in &h.later {
                assert!(l.in_ticks >= 48, "{} comes out too soon", h.id);
            }
        }
    }

    /// Average play earns about what Auto earns; good play more; bad play about half.
    #[test]
    fn average_play_pays_about_what_auto_pays() {
        const N: u64 = 4_000;
        let auto = |act| {
            let mut sum = 0;
            for i in 0..N {
                let mut w = world(11);
                own(&mut w, 4);
                let p = w.player_mut(ME).unwrap();
                p.act(0, &mut Rng::for_tick(i, 1), act).unwrap();
                sum += p.cash - 1_000;
            }
            sum as f64 / N as f64
        };
        let mut w = world(11);
        own(&mut w, 4);
        let p = w.player(ME).unwrap();
        // How often each kind of player keeps the pot after n throws, measured on dice.js
        // (Medium, 40 000 games): stops after two throws; plays the odds.
        let ev = |keeps: [f64; 6]| {
            let pays = p.dice_pays();
            (0..6).map(|i| keeps[i] * pays[i] as f64).sum::<f64>() * (1.0 - 0.15 * 0.3)
        };
        let dice = auto(Act::Dice);
        let average = ev(KEEP_TWO);
        let good = ev(BY_THE_ODDS);
        assert!((0.9..=1.15).contains(&(average / dice)), "{average} {dice}");
        assert!((1.2..=1.7).contains(&(good / dice)), "{good} {dice}");
        let collect = auto(Act::Collect);
        let average = p.round_take() as f64;
        assert!(
            (0.95..=1.1).contains(&(average / collect)),
            "{average} {collect}"
        );
    }

    const KEEP_TWO: [f64; 6] = [0.0, 0.0, 0.605, 0.0, 0.0, 0.0];
    const BY_THE_ODDS: [f64; 6] = [0.0, 0.174, 0.177, 0.137, 0.056, 0.039];
}
