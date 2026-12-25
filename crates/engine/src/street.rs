//! The street level of a city: the four places its gang lives on, and the room its boss sits in.
//! A player walks in, robs them, or takes them one by one; a city falls when the boss's room does.
//!
//! A place is named `city#slot` wherever the page names a corner, so the same standoff, the same
//! server calls and the same Auto button serve both.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::calendar::{TICKS_PER_WEEK, date_at};
use crate::empire::{Hold, Reason, Table, War, YOU, next_door};
use crate::heist::{self, Haul};
use crate::hood::{Approach, Holder};
use crate::identity::Temperament;
use crate::law::Cause;
use crate::play::{Game, Mate, Opening, Outcome, Played};
use crate::player::{CrewMember, Due, Entry, GameError, PEffect, Player, Stage, Tone, tx};
use crate::powers::ODDS;
use crate::rng::{Rng, fnv};
use crate::world::{Personality, Power, Text, World};

/// The slot of the boss's room, after the four places.
pub const BOSS_ROOM: u8 = 4;
/// Energy to go and hit a place.
pub const HIT_COST: u8 = 2;
/// Hits on one city in a week.
const HITS_A_WEEK: u8 = 2;
/// Weeks before the same place can be robbed again.
const ROB_AGAIN: u64 = 8;
/// What each robbery adds to the start of a later fight for the city, and the most it adds.
const SOFT: u8 = 4;
const SOFT_MOST: u8 = 12;

/// What a place does for whoever holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Trade {
    Bar,
    Garage,
    Numbers,
    Docks,
    Gym,
    Pawn,
    Wash,
    Club,
}

impl Trade {
    pub fn id(self) -> &'static str {
        match self {
            Trade::Bar => "bar",
            Trade::Garage => "garage",
            Trade::Numbers => "numbers",
            Trade::Docks => "docks",
            Trade::Gym => "gym",
            Trade::Pawn => "pawn",
            Trade::Wash => "wash",
            Trade::Club => "club",
        }
    }

    pub fn name(self) -> Text {
        match self {
            Trade::Bar => tx("Bar", "Bar"),
            Trade::Garage => tx("Chop shop", "Garage clandestin"),
            Trade::Numbers => tx("Betting room", "Salle de paris"),
            Trade::Docks => tx("Smuggling dock", "Quai de contrebande"),
            Trade::Gym => tx("Boxing gym", "Salle de boxe"),
            Trade::Pawn => tx("Pawnshop", "Prêteur sur gages"),
            Trade::Wash => tx("Laundry front", "Blanchisserie"),
            Trade::Club => tx("Nightclub", "Boîte de nuit"),
        }
    }

    /// What you see when you walk in.
    pub fn line(self) -> Text {
        match self {
            Trade::Bar => tx(
                "The music stops for a second when you come in. Then everybody looks at their glass.",
                "La musique s'arrête une seconde quand tu entres. Puis chacun regarde son verre.",
            ),
            Trade::Garage => tx(
                "Four cars with no plates, and a radio turned up to cover the grinder.",
                "Quatre voitures sans plaques, et une radio poussée à fond pour couvrir la meuleuse.",
            ),
            Trade::Numbers => tx(
                "Six telephones, one pencil each. Nobody writes a name down.",
                "Six téléphones, un crayon chacun. Personne n'écrit jamais un nom.",
            ),
            Trade::Docks => tx(
                "The crates say oranges. Nobody unloads oranges at three in the morning.",
                "Les caisses disent « oranges ». Personne ne décharge des oranges à trois heures du matin.",
            ),
            Trade::Gym => tx(
                "Kids hit the bags. The ones who hit hardest get offered a job.",
                "Des gamins cognent dans les sacs. À ceux qui cognent le plus fort, on propose un travail.",
            ),
            Trade::Pawn => tx(
                "A wall of wedding rings, and a man who never asks where they come from.",
                "Un mur d'alliances, et un homme qui ne demande jamais d'où elles viennent.",
            ),
            Trade::Wash => tx(
                "Clean shirts at the front. In the back, the money gets the same treatment.",
                "Devant, des chemises propres. Derrière, l'argent a droit au même traitement.",
            ),
            Trade::Club => tx(
                "Red light, heavy bass, and a door in the back with two men in front of it.",
                "Lumière rouge, grosses basses, et au fond une porte gardée par deux hommes.",
            ),
        }
    }

    /// What it is worth once it is yours.
    pub fn perk(self) -> Text {
        match self {
            Trade::Bar => tx("Keeps your people loyal", "Garde tes gens loyaux"),
            Trade::Garage => tx("Hits on cities cost less", "Prendre une ville coûte moins"),
            Trade::Numbers => tx("Pays more every week", "Rapporte plus chaque semaine"),
            Trade::Docks => tx(
                "Pays a lot more every week",
                "Rapporte beaucoup plus chaque semaine",
            ),
            Trade::Gym => tx("Gives you fighters", "Te donne des bagarreurs"),
            Trade::Pawn => tx("Robberies pay more", "Les braquages rapportent plus"),
            Trade::Wash => tx("Hides more cash", "Cache plus d'argent"),
            Trade::Club => tx("Makes the city like you", "Fait aimer ton nom en ville"),
        }
    }

    /// Percent of the city's weekly income lying around to be robbed.
    fn loot(self) -> i64 {
        match self {
            Trade::Numbers | Trade::Docks => 24,
            Trade::Pawn | Trade::Club => 20,
            Trade::Wash => 18,
            Trade::Garage => 16,
            Trade::Bar => 14,
            Trade::Gym => 10,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Racket(pub Trade, pub String);

#[derive(Deserialize)]
struct Streets {
    city: String,
    spots: Vec<Racket>,
}

/// The four places of a city.
pub fn spots(city: &str) -> &'static [Racket] {
    static ALL: OnceLock<HashMap<String, Vec<Racket>>> = OnceLock::new();
    ALL.get_or_init(|| {
        let list: Vec<Streets> = ron::from_str(include_str!("../../../data/rackets.ron"))
            .expect("data/rackets.ron is valid");
        list.into_iter().map(|s| (s.city, s.spots)).collect()
    })
    .get(city)
    .map_or(&[], Vec::as_slice)
}

/// Splits `city#slot`.
pub fn parse_spot(id: &str) -> Option<(&str, u8)> {
    let (city, slot) = id.split_once('#')?;
    let slot: u8 = slot.parse().ok()?;
    (slot <= BOSS_ROOM && !spots(city).is_empty()).then_some((city, slot))
}

/// What `city#slot` deals in; `None` for the boss's room.
pub fn trade_of(id: &str) -> Option<Trade> {
    let (city, slot) = parse_spot(id)?;
    spots(city).get(slot as usize).map(|s| s.0)
}

/// The room the boss of a gang sits in.
pub fn boss_room(gang: &Power) -> Text {
    let last = gang.boss.split(' ').next_back().unwrap_or_default();
    if gang.boss.starts_with("No boss") {
        tx("The council's garage", "Le garage du conseil")
    } else {
        tx(
            format!("{last}'s back room"),
            format!("L'arrière-salle de {last}"),
        )
    }
}

/// The name on the door of `city#slot`.
pub fn spot_name(id: &str, gang: Option<&Power>) -> Option<Text> {
    let (city, slot) = parse_spot(id)?;
    if slot == BOSS_ROOM {
        return gang.map(boss_room);
    }
    let name = &spots(city)[slot as usize].1;
    Some(tx(name.as_str(), name.as_str()))
}

/// What can be done at a place right now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Door {
    /// Yours already.
    Yours,
    /// Take it: the fight for this city is on.
    Take,
    /// Rob it and run.
    Rob,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreetOdds {
    pub door: Door,
    pub chance: u8,
    pub cash: i64,
    pub heat: i16,
    /// The least and the most a robbery brings in.
    pub loot: (i64, i64),
    /// What makes the chance: at most two things about the team, and what they are up against.
    pub why: Vec<Reason>,
    /// Why not now.
    pub block: Option<Text>,
}

/// Where the fight for a city has to stand for each of the four places to fall.
const FALLS: [i64; 4] = [50, 62, 74, 86];
/// The least a hit moves the fight, when the next place was about to fall anyway.
const HIT: i64 = 6;
/// How far past its mark a place just taken stands, so one quiet week does not lose it.
const HOLD_ON: i64 = 5;

impl War {
    /// The places already taken from the gang, in the order they fell.
    pub fn taken(&self) -> &[u8] {
        let n = FALLS.iter().filter(|f| **f <= self.front).count();
        &self.order[..n]
    }

    /// The next place falls, and it is `slot`. Returns how many are left before the boss.
    fn fall(&mut self, slot: u8) -> usize {
        let n = self.taken().len();
        if let (Some(at), Some(mark)) = (self.order.iter().position(|s| *s == slot), FALLS.get(n)) {
            self.order[n..=at].rotate_right(1);
            let next = FALLS.get(n + 1).map_or(99, |f| f - 1);
            self.front = (self.front + HIT).clamp(mark + HOLD_ON, next);
        }
        FALLS.len() - self.taken().len()
    }
}

impl Hold {
    /// 0, 1, or 2 for a place the player put money in.
    pub fn trade(&self, t: Trade) -> i64 {
        (spots(&self.city).iter().enumerate())
            .filter(|(_, s)| s.0 == t)
            .map(|(i, _)| 1 + i64::from(self.grown.contains(&(i as u8))))
            .sum()
    }
}

impl Player {
    /// How much of one trade the player holds, over every city.
    pub fn trade(&self, t: Trade) -> i64 {
        self.empire.holds.iter().map(|h| h.trade(t)).sum()
    }

    /// Whether a place is in the player's hands: the city is theirs, or it fell in the fight.
    pub fn has_spot(&self, city: &str, slot: u8) -> bool {
        let fallen = |w: &War| w.taken().contains(&slot) || (slot == BOSS_ROOM && w.front >= 100);
        self.empire.hold(city).is_some()
            || (self.empire.war.as_ref()).is_some_and(|w| w.city == city && fallen(w))
    }

    fn robbed_at(&self, id: &str) -> Option<u64> {
        (self.empire.robbed.iter())
            .find(|(s, _)| s == id)
            .map(|(_, t)| *t)
    }
}

impl Table<'_> {
    /// Cities close enough to drive to and back in one night.
    fn in_reach(&self, p: &Player, city: &str) -> bool {
        let near = |a: &str| a == city || next_door(a).iter().any(|n| n == city);
        near(&p.city) || p.empire.holds.iter().any(|h| near(&h.city))
    }

    /// The odds at `city#slot`, and what stands in the way.
    /// With a sensible team, see `crew`.
    pub fn street_odds(&self, p: &Player, id: &str, approach: Approach) -> Option<StreetOdds> {
        self.street_odds_with(p, id, approach, &p.team_for(approach, trade_of(id)))
    }

    /// The same, with the people the player picked.
    pub fn street_odds_with(
        &self,
        p: &Player,
        id: &str,
        approach: Approach,
        team: &[&CrewMember],
    ) -> Option<StreetOdds> {
        let (city, slot) = parse_spot(id)?;
        let c = self.city(city)?;
        let foe = self.power(&c.owner)?;
        let war = p.empire.war.as_ref().filter(|w| w.city == city);
        let door = if p.has_spot(city, slot) {
            Door::Yours
        } else if war.is_some() {
            Door::Take
        } else {
            Door::Rob
        };
        let crew = p.crew.iter().filter(|m| m.up()).count() as i64;
        let (part, mut why) = crate::crew::team_part(team, approach, trade_of(id));
        let bonus = |on: bool, n: i64| if on { n } else { 0 };
        let temper = p.identity.temperament;
        let guard = bonus(foe.home_states.contains(&c.state), 5)
            + bonus(foe.personality == Personality::Defensive, 8)
            + bonus(slot == BOSS_ROOM, 12)
            + c.income / 600;
        let (chance, cash, heat) = match approach {
            Approach::Force => (
                44 + part
                    + bonus(temper == Temperament::Hothead, 6)
                    + p.edge("stare", ODDS)
                    + 2 * p.trade(Trade::Gym).min(4)
                    + p.room_force(approach)
                    - i64::from(p.heat) / 4
                    - guard,
                0,
                8,
            ),
            Approach::Pay => (
                88 - i64::from(p.heat) / 5 - guard / 2,
                p.sway(
                    "haggle",
                    (c.income * 3 / 4).max(400) * p.difficulty.prices() / 100,
                ) / 10
                    * 10,
                2,
            ),
            Approach::Talk => (
                34 + part
                    + bonus(temper == Temperament::Smooth, 10)
                    + p.edge("tongue", ODDS)
                    + i64::from(p.respect).clamp(0, 100) / 4
                    - guard,
                0,
                1,
            ),
        };
        why.truncate(2);
        let watched = match approach {
            Approach::Force => i64::from(p.heat) / 4,
            Approach::Pay => i64::from(p.heat) / 5,
            Approach::Talk => 0,
        };
        let guard = if approach == Approach::Pay {
            guard / 2
        } else {
            guard
        };
        let (name, n) = if watched > guard {
            (
                tx("The police watch you", "La police te surveille"),
                watched,
            )
        } else if slot == BOSS_ROOM {
            (tx("His guards", "Ses gardes"), guard)
        } else {
            (tx("They guard it", "C'est gardé"), guard)
        };
        if n > 0 {
            why.push(Reason { name, n: -n });
        }
        let chance = (chance + p.difficulty.odds()).clamp(8, 92) as u8;
        let loot = spots(city).get(slot as usize).map_or((0, 0), |s| {
            let base = c.income * s.0.loot() / 100 * (100 + 20 * p.trade(Trade::Pawn).min(5)) / 100;
            let base = p.sway("door", base);
            (base * 4 / 5 / 10 * 10, base * 13 / 10 / 10 * 10)
        });
        let block = self.street_block(p, id, city, slot, &door, approach, crew);
        let block = block
            .or_else(|| {
                (approach == Approach::Force && team.is_empty())
                    .then(|| tx("Pick who goes with you.", "Choisis qui vient avec toi."))
            })
            .or_else(|| (p.cash < cash).then(|| tx("Not enough cash.", "Pas assez d'argent.")));
        Some(StreetOdds {
            door,
            chance,
            cash,
            heat,
            loot,
            why,
            block,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn street_block(
        &self,
        p: &Player,
        id: &str,
        city: &str,
        slot: u8,
        door: &Door,
        approach: Approach,
        crew: i64,
    ) -> Option<Text> {
        let owner = &self.city(city)?.owner;
        match door {
            Door::Yours => return Some(tx("It is yours.", "C'est à toi.")),
            Door::Take => {
                let w = p.empire.war.as_ref()?;
                if slot == BOSS_ROOM && w.taken().len() < spots(city).len() {
                    return Some(tx(
                        "Take their four places first. Then the boss has nowhere left to go.",
                        "Prends d'abord leurs quatre affaires. Après, le boss n'aura plus où aller.",
                    ));
                }
                if w.hits >= HITS_A_WEEK {
                    return Some(tx(
                        "Two hits this week already. The whole street is awake: wait for the next one.",
                        "Déjà deux coups cette semaine. Toute la rue est réveillée : attends la prochaine.",
                    ));
                }
            }
            Door::Rob => {
                if approach != Approach::Force {
                    return Some(tx(
                        "Send your people to this city first.",
                        "Envoie d'abord tes gens dans cette ville.",
                    ));
                }
                if slot == BOSS_ROOM {
                    return Some(tx(
                        "Too many men at the door. This one falls last.",
                        "Trop d'hommes à la porte. Celle-là tombera en dernier.",
                    ));
                }
                if p.life.stage == Stage::Childhood {
                    return Some(tx(
                        "You are sixteen, with a bus pass. Later.",
                        "Tu as seize ans et une carte de bus. Plus tard.",
                    ));
                }
                if p.empire.pact(owner, self.tick).is_some() {
                    return Some(tx(
                        "You shook hands with this gang.",
                        "Tu as serré la main de ce gang.",
                    ));
                }
                if !self.in_reach(p, city) {
                    return Some(tx(
                        "Too far to drive back before morning.",
                        "Trop loin pour rentrer avant le matin.",
                    ));
                }
                let ready = p
                    .robbed_at(id)
                    .map_or(0, |t| t + ROB_AGAIN * TICKS_PER_WEEK);
                if ready > self.tick {
                    let n = (ready - self.tick).div_ceil(TICKS_PER_WEEK);
                    return Some(tx(
                        format!("They are waiting for you now. Try again in {n} weeks."),
                        format!("Ils t'attendent, maintenant. Reviens dans {n} semaines."),
                    ));
                }
            }
        }
        if p.life.health < crate::campaign::HURT_HEALTH {
            return Some(tx(
                "You can hardly stand. Lie low until you are better.",
                "Tu tiens à peine debout. Fais-toi oublier le temps de guérir.",
            ));
        }
        if crew == 0 && !p.crew.is_empty() && approach == Approach::Force {
            return Some(tx(
                "Nobody is on their feet. Call the doctor, pay the bail, or wait.",
                "Personne ne tient debout. Appelle le médecin, paie la caution, ou attends.",
            ));
        }
        if crew == 0 && approach == Approach::Force {
            return Some(tx(
                "Not alone. Recruit somebody first.",
                "Pas sans renfort. Recrute quelqu'un d'abord.",
            ));
        }
        (p.hustle < HIT_COST).then(|| {
            tx(
                "Not enough energy this week.",
                "Plus assez d'énergie cette semaine.",
            )
        })
    }
}

impl World {
    /// Deals the game of a place, like the one at a corner.
    pub(crate) fn street_open(
        &self,
        id: &str,
        spot: &str,
        approach: Approach,
        crew: &str,
    ) -> Result<Option<Opening>, GameError> {
        let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
        let team = p.read_team(crew, approach, trade_of(spot))?;
        let odds = (self.table().street_odds_with(p, spot, approach, &team))
            .ok_or(GameError::NoSuchCorner)?;
        if odds.block.is_some() {
            return Err(GameError::CannotTake);
        }
        let (seed, _) = p.deal(self.seed ^ fnv(id), self.tick);
        let crew = team.into_iter().map(Mate::of).collect();
        let racket = parse_spot(spot).and_then(|(c, slot)| spots(c).get(slot as usize));
        let game = match (&odds.door, racket) {
            (Door::Rob, Some(racket)) => Game::Heist(heist::Job {
                spot: spot.into(),
                trade: racket.0,
                year: date_at(self.tick).year,
                odds: odds.chance,
                take: heist::average(odds.loot),
                crew,
            }),
            _ => {
                let odds = crate::Odds {
                    chance: odds.chance,
                    cash: odds.cash,
                    heat: 0,
                    blocker: None,
                };
                Game::taking(approach, spot.into(), Holder::Owner, &odds, p.cash, crew)
            }
        };
        Ok(Some(Opening {
            cost: HIT_COST,
            seed,
            game,
        }))
    }

    /// Robs a place or takes it. With `played`, the standoff the player fought replaces the roll.
    pub(crate) fn hit_spot(
        &mut self,
        id: &str,
        spot: &str,
        approach: Approach,
        crew: &str,
        played: Option<&Played>,
    ) -> Result<Entry, GameError> {
        let tick = self.tick;
        let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
        let team = p.read_team(crew, approach, trade_of(spot))?;
        let odds = (self.table().street_odds_with(p, spot, approach, &team))
            .ok_or(GameError::NoSuchCorner)?;
        if odds.block.is_some() {
            return Err(GameError::CannotTake);
        }
        // Money needs no company: nobody goes, nobody is left behind.
        let team: Vec<String> = match approach {
            Approach::Pay => Vec::new(),
            _ => team.iter().map(|m| m.name.clone()).collect(),
        };
        if let Some(played) = played {
            let opening = self.street_open(id, spot, approach, crew)?;
            if opening.is_none_or(|o| o.seed != played.seed) {
                return Err(GameError::StaleGame);
            }
        }
        let mut rng = Rng::for_tick(
            self.seed ^ fnv(id) ^ 0x57_2E,
            tick.wrapping_mul(1_000) + p.actions,
        );
        // A robbery played by hand is judged by the bag, everything else by the standoff.
        let haul = (played.filter(|_| odds.door == Door::Rob)).map(|g| heist::judge(g, odds.loot));
        let won = match (haul, played) {
            (Some(h), _) => matches!(h, Haul::Out { .. }),
            (None, Some(g)) => g.outcome == Outcome::Won,
            (None, None) => rng.range(1, 100) <= i64::from(odds.chance),
        };
        let backed = haul.map_or_else(
            || played.is_some_and(|g| g.outcome == Outcome::Backed),
            |h| h == Haul::Nothing,
        );
        let edge = played.map_or(0, |g| g.edge.min(3));
        let (city, slot) = parse_spot(spot).ok_or(GameError::NoSuchCorner)?;
        let gang = (self.cities.iter().find(|c| c.id == city)).and_then(|c| self.power(&c.owner));
        let who = gang.map_or_else(|| tx("", ""), |g| g.name.clone());
        let name = spot_name(spot, gang).unwrap_or_else(|| tx("", ""));
        let p = self.player_mut(id)?;
        p.hustle -= HIT_COST;
        p.actions += 1;
        if odds.door == Door::Take
            && let Some(w) = p.empire.war.as_mut()
        {
            w.hits += 1;
        }
        if won && !team.is_empty() {
            p.team_won(tick, &team, &odds.door, &name);
        }
        if backed {
            p.team_went(&team);
            p.apply(tick, &[PEffect::Respect(-1)]);
            let text = tx(
                format!(
                    "{}: you read the room and walked back out. Everybody is home.",
                    name.en
                ),
                format!(
                    "{} : tu as senti le coup et tu es ressorti[|e]. Tout le monde est rentré.",
                    name.fr
                ),
            );
            p.note(tick, text, Tone::Plain);
        } else if !won {
            p.hit_failed(tick, &mut rng, &name, approach, &odds, &team);
            if let Some(Haul::Caught { pocket }) = haul {
                p.note_caught(&name, pocket);
            }
        } else if odds.door == Door::Rob {
            let haul = haul.unwrap_or_else(|| Haul::Out {
                loot: rng.range(odds.loot.0, odds.loot.1),
                heat: 8,
                respect: 3,
                real: true,
            });
            p.rob(tick, &mut rng, spot, haul, &odds, (&name, &who));
        } else {
            p.cash -= played.map_or(odds.cash, |g| g.price(odds.cash, p.cash));
            p.take_spot(tick, slot, approach, edge, &name);
        }
        p.mark_seen(tick);
        Ok(p.ledger.last().cloned().expect("just written"))
    }

    /// Puts money in a place the player holds: it does twice as much.
    pub(crate) fn grow_spot(&mut self, id: &str, city: &str, slot: u8) -> Result<(), GameError> {
        let tick = self.tick;
        let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
        let cost = (self.table().grow_cost(p, city, slot)).ok_or(GameError::CannotSpend)?;
        let p = self.player_mut(id)?;
        if p.cash < cost {
            return Err(GameError::CannotAfford);
        }
        p.cash -= cost;
        let h = (p.empire.holds.iter_mut().find(|h| h.city == city)).expect("checked by the cost");
        h.grown.push(slot);
        let name = &spots(city)[slot as usize].1;
        p.note(
            tick,
            tx(
                format!("${cost} into {name}: new locks, new faces, twice the business."),
                format!("{cost} $ dans {name} : serrures neuves, nouvelles têtes, deux fois plus d'affaires."),
            ),
            Tone::Good,
        );
        Ok(())
    }
}

impl Table<'_> {
    /// What it costs to make a place bigger; `None` when it is not yours or is big already.
    pub fn grow_cost(&self, p: &Player, city: &str, slot: u8) -> Option<i64> {
        let h = p.empire.hold(city)?;
        let open = self.city(city)?.owner == YOU
            && (slot as usize) < spots(city).len()
            && !h.grown.contains(&slot);
        open.then(|| (h.income * 3 / 2).max(600) * p.difficulty.prices() / 100 / 10 * 10)
    }
}

impl Player {
    fn hit_failed(
        &mut self,
        tick: u64,
        rng: &mut Rng,
        name: &Text,
        approach: Approach,
        odds: &StreetOdds,
        team: &[String],
    ) {
        if odds.door == Door::Take
            && let Some(w) = self.empire.war.as_mut()
        {
            // Ground is lost, but no place that already fell: only their own push takes one back.
            let kept = FALLS.iter().rfind(|f| **f <= w.front).copied().unwrap_or(1);
            w.front = (w.front - 5).max(kept);
        }
        let mut text = match approach {
            Approach::Force => {
                self.apply(
                    tick,
                    &[
                        PEffect::Heat(10),
                        PEffect::Respect(-2),
                        PEffect::Health(-10),
                    ],
                );
                tx(
                    format!(
                        "{}: they were waiting. You leave through the kitchen, bleeding.",
                        name.en
                    ),
                    format!(
                        "{} : ils t'attendaient. Tu ressors par la cuisine, en sang.",
                        name.fr
                    ),
                )
            }
            Approach::Pay => {
                self.cash -= odds.cash / 2;
                tx(
                    format!("{}: they keep half the envelope, and the place.", name.en),
                    format!(
                        "{} : ils gardent la moitié de l'enveloppe, et l'affaire aussi.",
                        name.fr
                    ),
                )
            }
            Approach::Talk => {
                self.apply(tick, &[PEffect::Respect(-2)]);
                tx(
                    format!(
                        "{}: the manager listens to the end, then calls the boss in front of you.",
                        name.en
                    ),
                    format!(
                        "{} : le gérant t'écoute jusqu'au bout, puis appelle son boss devant toi.",
                        name.fr
                    ),
                )
            }
        };
        match approach {
            Approach::Force => {
                let paid = self.team_lost(tick, rng, team, name);
                text.en.push_str(&paid.en);
                text.fr.push_str(&paid.fr);
            }
            Approach::Talk => self.team_went(team),
            Approach::Pay => {}
        }
        if approach == Approach::Force {
            self.leave_clue(tick, Cause::Botched, name, &mut text);
        }
        self.note(tick, text, Tone::Bad);
    }

    fn rob(
        &mut self,
        tick: u64,
        rng: &mut Rng,
        spot: &str,
        haul: Haul,
        odds: &StreetOdds,
        (name, who): (&Text, &Text),
    ) {
        let Haul::Out {
            loot,
            heat,
            respect,
            real,
        } = haul
        else {
            return;
        };
        self.cash += loot;
        self.apply(tick, &[PEffect::Heat(heat), PEffect::Respect(respect)]);
        self.empire.robbed.retain(|(s, _)| s != spot);
        self.empire.robbed.push((spot.into(), tick));
        let city = spot.split('#').next().unwrap_or_default();
        match self.empire.soft.iter_mut().find(|(c, _)| c == city) {
            _ if !real => {}
            Some((_, n)) => *n = (*n + SOFT).min(SOFT_MOST),
            None => self.empire.soft.push((city.into(), SOFT)),
        }
        // Somebody always talks: sooner or later the gang finds out who it was.
        if rng.range(1, 100) <= 30 * self.difficulty.trouble() / 100 {
            let back = loot * 3 / 4;
            self.scheduled.push(Due {
                due: tick + rng.range(1, 3) as u64 * TICKS_PER_WEEK,
                effects: vec![PEffect::Cash(-back), PEffect::Health(-8)],
                note: tx(
                        format!("{} found out who robbed {}. Four men by your car, one bat each. They took ${back}.", who.en, name.en),
                        format!("On a su qui avait braqué {}. Quatre hommes près de ta voiture, une batte chacun ({}). Ils ont pris {back} $.", name.fr, who.fr),
                    ),
                tone: Tone::Bad,
                who: None,
            });
        }
        let mut text = heist::line(name, loot, heist::average(odds.loot));
        self.leave_clue(tick, Cause::Rob, name, &mut text);
        self.note(tick, text, Tone::Good);
        self.gain_rep(tick, if real { 10 } else { 3 });
    }

    fn take_spot(&mut self, tick: u64, slot: u8, approach: Approach, edge: u8, name: &Text) {
        let (respect, heat, health) = match approach {
            Approach::Force => (5, 8, if edge >= 2 { 0 } else { -4 }),
            Approach::Pay => (2, 2, 0),
            Approach::Talk => (4, 1, 0),
        };
        self.apply(
            tick,
            &[
                PEffect::Respect(respect),
                PEffect::Heat(heat),
                PEffect::Health(health),
            ],
        );
        let Some(w) = self.empire.war.as_mut() else {
            return;
        };
        let mut text = if slot == BOSS_ROOM {
            w.front = 100;
            tx(
                format!(
                    "{}: the chair is still warm. The city is yours by the end of the week.",
                    name.en
                ),
                format!(
                    "{} : le fauteuil est encore chaud. La ville est à toi en fin de semaine.",
                    name.fr
                ),
            )
        } else {
            let left = w.fall(slot);
            match (approach, left) {
                (_, 0) => tx(
                    format!(
                        "{} is yours. That was the last one: only the boss is left.",
                        name.en
                    ),
                    format!(
                        "{} est à toi. C'était la dernière : il ne reste que le boss.",
                        name.fr
                    ),
                ),
                (Approach::Force, n) => tx(
                    format!(
                        "You walk in, their men walk out. {} is yours. {n} to go.",
                        name.en
                    ),
                    format!(
                        "Tu entres, leurs hommes sortent. {} est à toi. Encore {n}.",
                        name.fr
                    ),
                ),
                (Approach::Pay, n) => tx(
                    format!(
                        "An envelope on the counter, a set of keys back. {} is yours. {n} to go.",
                        name.en
                    ),
                    format!(
                        "Une enveloppe sur le comptoir, un trousseau de clés en retour. {} est à toi. Encore {n}.",
                        name.fr
                    ),
                ),
                (Approach::Talk, n) => tx(
                    format!(
                        "The manager was tired of them anyway. {} works for you now. {n} to go.",
                        name.en
                    ),
                    format!(
                        "Le gérant en avait assez d'eux. {} travaille pour toi. Encore {n}.",
                        name.fr
                    ),
                ),
            }
        };
        if approach == Approach::Force {
            self.leave_clue(tick, Cause::Hit, name, &mut text);
        }
        self.note(tick, text, Tone::Good);
        self.gain_rep(tick, 15);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::empire::{Order, Plan};
    use crate::player::Trait;

    const ID: &str = "p-street-01";

    fn kid() -> World {
        let mut w = crate::starting_world(5).unwrap();
        w.join(ID, "Rosa Vance", "", "cleveland").unwrap();
        let p = &mut w.players[0];
        p.situation = None;
        p.life.stage = Stage::CornerKid;
        p.hustle = 6;
        p.cash = 500;
        p.crew = (["Ox", "Lulu"].iter().zip([Trait::Muscle, Trait::Driver]))
            .map(|(n, t)| CrewMember::new(*n, t, 70))
            .collect();
        w
    }

    fn fight(w: &mut World) {
        let p = &mut w.players[0];
        p.life.stage = Stage::Boss;
        p.cash = 60_000;
        let (city, lead) = ("cleveland".into(), "Ox".into());
        w.order(
            ID,
            Order::War {
                city,
                plan: Plan::Force,
                lead,
            },
        )
        .unwrap();
        w.players[0].hustle = 6;
    }

    fn odds(w: &World, id: &str, a: Approach) -> StreetOdds {
        w.table().street_odds(&w.players[0], id, a).unwrap()
    }

    /// Plays the standoff at a place and wins it.
    fn win(w: &mut World, id: &str) {
        let act = crate::Act::TakeCorner;
        let o = (w.play_open(ID, act, id, Approach::Force).unwrap()).unwrap();
        let g = Played {
            seed: o.seed,
            outcome: Outcome::Won,
            bag: 100,
            ..Played::default()
        };
        w.play_act(ID, act, id, Approach::Force, &g).unwrap();
    }

    #[test]
    fn every_city_has_four_different_places() {
        let w = crate::starting_world(1).unwrap();
        let mut names = std::collections::HashSet::new();
        for c in &w.cities {
            let s = spots(&c.id);
            assert_eq!(s.len(), 4, "{}", c.id);
            for (i, a) in s.iter().enumerate() {
                assert!(names.insert(&a.1), "{} is there twice", a.1);
                assert!(s[..i].iter().all(|b| b.0 != a.0), "{}", c.id);
            }
        }
        assert!(parse_spot("cleveland#5").is_none());
        assert!(parse_spot("cleveland").is_none());
        assert!(parse_spot("lyon#1").is_none());
    }

    #[test]
    fn a_robbery_pays_once_and_softens_the_city() {
        let mut w = kid();
        assert_eq!(odds(&w, "cleveland#0", Approach::Force).door, Door::Rob);
        win(&mut w, "cleveland#0");
        assert!(w.players[0].cash > 500);
        assert_eq!(w.players[0].hustle, 4);
        assert!(odds(&w, "cleveland#0", Approach::Force).block.is_some());
        assert!(odds(&w, "cleveland#1", Approach::Force).block.is_none());
        assert!(odds(&w, "cleveland#1", Approach::Pay).block.is_some());
        assert!(odds(&w, "cleveland#4", Approach::Force).block.is_some());
        assert!(odds(&w, "la#0", Approach::Force).block.is_some(), "too far");
        w.players[0].hustle = 6;
        fight(&mut w);
        let front = w.players[0].empire.war.as_ref().unwrap().front;
        assert_eq!(front, crate::FRONT_START + i64::from(SOFT));
    }

    #[test]
    fn a_city_falls_place_by_place_then_the_boss() {
        let mut w = kid();
        fight(&mut w);
        assert!(odds(&w, "cleveland#4", Approach::Force).block.is_some());
        for (i, slot) in [2, 0, 3, 1].into_iter().enumerate() {
            w.players[0].empire.war.as_mut().unwrap().hits = 0;
            w.players[0].hustle = 6;
            win(&mut w, &format!("cleveland#{slot}"));
            let p = &w.players[0];
            assert_eq!(p.empire.war.as_ref().unwrap().taken().len(), i + 1);
            assert!(p.has_spot("cleveland", slot));
        }
        let war = w.players[0].empire.war.as_mut().unwrap();
        assert_eq!(war.taken(), [2, 0, 3, 1]);
        war.hits = 0;
        win(&mut w, "cleveland#4");
        assert!(w.players[0].empire.hold("cleveland").is_none());
        assert_eq!(odds(&w, "cleveland#4", Approach::Force).door, Door::Yours);
        for _ in 0..TICKS_PER_WEEK {
            w.tick();
        }
        assert!(w.players[0].empire.hold("cleveland").is_some());
        assert!(w.players[0].has_spot("cleveland", 4));
    }

    #[test]
    fn two_hits_a_week_and_no_more() {
        let mut w = kid();
        fight(&mut w);
        win(&mut w, "cleveland#0");
        win(&mut w, "cleveland#1");
        w.players[0].hustle = 6;
        assert!(odds(&w, "cleveland#2", Approach::Force).block.is_some());
    }

    #[test]
    fn a_lost_hit_costs_ground_but_no_place() {
        let mut w = kid();
        fight(&mut w);
        win(&mut w, "cleveland#1");
        w.players[0].empire.war.as_mut().unwrap().front = 58;
        let act = crate::Act::TakeCorner;
        let o = (w
            .play_open(ID, act, "cleveland#0", Approach::Force)
            .unwrap())
        .unwrap();
        let g = Played {
            seed: o.seed,
            outcome: Outcome::Lost,
            ..Played::default()
        };
        w.play_act(ID, act, "cleveland#0", Approach::Force, &g)
            .unwrap();
        let war = w.players[0].empire.war.as_ref().unwrap();
        assert_eq!((war.front, war.taken().len()), (53, 1));
    }

    #[test]
    fn money_in_a_place_doubles_it_once() {
        let mut w = kid();
        fight(&mut w);
        w.players[0].empire.war.as_mut().unwrap().front = 100;
        for _ in 0..TICKS_PER_WEEK {
            w.tick();
        }
        let p = &mut w.players[0];
        p.cash = 60_000;
        // Cleveland: a garage, a dock, a bar and a betting room.
        assert_eq!((p.trade(Trade::Docks), p.trade(Trade::Gym)), (1, 0));
        let before = w
            .table()
            .take_of(&w.players[0], &w.players[0].empire.holds[0]);
        let grow = Order::Grow {
            city: "cleveland".into(),
            slot: 1,
        };
        w.order(ID, grow.clone()).unwrap();
        assert_eq!(w.players[0].trade(Trade::Docks), 2);
        assert!(
            w.table()
                .take_of(&w.players[0], &w.players[0].empire.holds[0])
                > before
        );
        assert!(w.order(ID, grow).is_err());
    }
}
