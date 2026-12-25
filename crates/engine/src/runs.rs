//! Goods runs: load up where a thing is cheap, sell it where it is wanted, and get it there.
//!
//! What a run earns is decided by the map. A box is cheaper in a city that makes it, dearer in a
//! city that asks for it, and the player's own ground helps at both ends; every gang on the road
//! makes trouble likelier. A load is only ever worth a part of what the player already brings in,
//! and never more than half their cash: a lost truck hurts, and that is all it does.
//!
//! One run at a time. It leaves, the weeks bring it, it may stop once on the way to ask something,
//! and it lands.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::calendar::{TICKS_PER_WEEK, date_at};
use crate::empire::{Table, YOU, next_door};
use crate::identity::Temperament;
use crate::player::{Entry, GameError, PEffect, Player, Stage, Tone, Trait, tx};
use crate::rng::{Rng, fnv};
use crate::street::{Trade, parse_spot, spots};
use crate::world::{Text, World};

/// Percent of its plain price a box costs in a city that makes it, and in one that wants it.
const CHEAP: i64 = 82;
const WANTED: i64 = 118;
/// What the player's own ground takes off the buying price and adds to the selling price.
const OWN_BUY: i64 = 95;
const OWN_SELL: i64 = 103;
/// Each city further than the first adds this much to the selling price.
const FAR: i64 = 3;
/// A city that just had some pays this much of the price, for this many weeks.
const FED: i64 = 84;
const FED_WEEKS: u64 = 6;
/// A rumour moves a price by this much, is heard two weeks ahead, and lasts three.
const WORD: i64 = 25;
const WORD_AHEAD: u64 = 2;
const WORD_LASTS: u64 = 3;

/// The load, in percent of what the player brings in a week, and what one dock or garage adds.
const ROOM: i64 = 76;
const ROOM_DEPOT: i64 = 6;
/// What the boot of a borrowed car holds, whatever the player earns.
const ROOM_LEAST: i64 = 160;

/// What is left of a load after buying a way out of trouble, in percent.
pub const SHARE: i64 = 50;
/// Nights in motels and gas on the long way, in percent of the price.
const LONG_WAY: i64 = 5;
/// The haggling at the end moves the price by this much at most, either way.
const HAGGLE: i64 = 8;

#[derive(Clone, Debug, Deserialize)]
pub struct Good {
    pub id: String,
    pub name: Text,
    /// The same thing in the middle of a sentence.
    pub load: Text,
    price: i64,
    years: (i32, i32),
    cheap: Vec<String>,
    wanted: Vec<String>,
    mood: Vec<(i32, i64)>,
}

impl Good {
    fn sold_in(&self, year: i32) -> bool {
        (self.years.0..=self.years.1).contains(&year)
    }

    /// What fashion does to its price that year, in percent.
    pub fn mood(&self, year: i32) -> i64 {
        (self.mood.iter().rev())
            .find(|(from, _)| *from <= year)
            .map_or(100, |(_, n)| *n)
    }

    /// Whether a city makes it.
    pub fn cheap_in(&self, city: &str) -> bool {
        self.cheap.iter().any(|c| c == city)
    }

    pub fn wanted_in(&self, city: &str) -> bool {
        self.wanted.iter().any(|c| c == city)
    }

    fn level(&self, city: &str) -> i64 {
        if self.cheap_in(city) {
            CHEAP
        } else if self.wanted_in(city) {
            WANTED
        } else {
            100
        }
    }
}

/// Everything that can be loaded, in every year.
pub fn goods() -> &'static [Good] {
    static ALL: OnceLock<Vec<Good>> = OnceLock::new();
    ALL.get_or_init(|| {
        ron::from_str(include_str!("../../../data/goods.ron")).expect("data/goods.ron is valid")
    })
}

pub fn good(id: &str) -> Option<&'static Good> {
    goods().iter().find(|g| g.id == id)
}

/// A run as the player plans it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunPlan {
    pub from: String,
    pub good: String,
    pub to: String,
    /// The long way round, instead of straight through.
    pub quiet: bool,
    /// A crew member's name, or nobody: the player drives.
    pub driver: Option<String>,
}

/// What a run costs, brings and risks, before it leaves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunQuote {
    pub plan: RunPlan,
    pub boxes: i64,
    pub cost: i64,
    /// What it sells for if nothing goes wrong, give or take the haggling.
    pub sale: i64,
    pub days: u64,
    /// The chance of trouble on the road, in percent.
    pub risk: u8,
    pub energy: u8,
    /// Every city on the road, both ends included.
    pub path: Vec<String>,
    /// The city on the road that weighs most on the risk, when one does.
    pub rough: Option<String>,
    /// The city at the end just had some of the same.
    pub fed: bool,
    /// What it should earn a week, trouble included.
    worth: i64,
}

impl RunQuote {
    pub fn profit(&self) -> i64 {
        self.sale - self.cost
    }
}

/// What a truck runs into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trouble {
    Roadblock,
    Tail,
    Breakdown,
}

/// The one moment on the way that asks the player something.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stop {
    pub kind: Trouble,
    /// The city it happens near.
    pub at: String,
    /// The chance, in percent, that holding on to the whole load works.
    pub chance: u8,
}

/// The load on the road.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Haul {
    pub plan: RunPlan,
    pub boxes: i64,
    pub cost: i64,
    pub sale: i64,
    pub path: Vec<String>,
    pub left: u64,
    pub due: u64,
    pub risk: u8,
    /// Past the middle of the road: whatever was going to happen has.
    pub past: bool,
    pub stop: Option<Stop>,
    /// What is left of the load, in percent.
    pub kept: i64,
}

/// How the last run ended.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Landing {
    /// Counts up, so the page can tell a fresh one from one it has shown.
    pub n: u32,
    pub from: String,
    pub to: String,
    pub good: String,
    pub cost: i64,
    pub sold: i64,
    pub text: Text,
}

/// A rumour: a city about to run out of something, or to drown in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rumour {
    pub city: String,
    pub good: String,
    /// The price goes up; otherwise down.
    pub up: bool,
    pub from: u64,
    pub until: u64,
}

/// The player's trade in goods. Older saves load with none of it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Runs {
    pub road: Option<Haul>,
    pub rumour: Option<Rumour>,
    pub last: Option<Landing>,
    /// City, good, and until when that city has had enough of it.
    pub fed: Vec<(String, String, u64)>,
    pub done: u32,
    /// Everything the runs have earned, the lost loads taken off.
    pub earned: i64,
}

impl Runs {
    fn fed(&self, city: &str, good: &str, tick: u64) -> bool {
        (self.fed.iter()).any(|(c, g, t)| c == city && g == good && *t > tick)
    }
}

/// What one kind of driver adds to the chance of trouble.
fn wheel(t: Trait) -> i64 {
    match t {
        Trait::Driver => -6,
        Trait::Careful => -4,
        Trait::Loyal => -2,
        Trait::Smart => -1,
        Trait::Muscle => 0,
        Trait::Greedy => 3,
        Trait::Hothead => 5,
    }
}

/// What a driver is worth when it gets tense.
fn nerve(kind: Trouble, t: Trait) -> i64 {
    match (kind, t) {
        (Trouble::Tail, Trait::Driver) => 18,
        (Trouble::Tail, Trait::Muscle) => 12,
        (Trouble::Roadblock, Trait::Smart) => 20,
        (Trouble::Roadblock, Trait::Careful) => 14,
        (Trouble::Roadblock, Trait::Loyal) => 6,
        (Trouble::Breakdown, Trait::Careful | Trait::Loyal) => 16,
        (Trouble::Breakdown, Trait::Muscle | Trait::Driver) => 10,
        (Trouble::Breakdown, Trait::Greedy) => -14,
        (_, Trait::Hothead) => -10,
        _ => 0,
    }
}

type Road = (i64, Vec<String>);

impl Player {
    /// How many docks and garages the player has in a city; a place with money in it counts twice.
    pub fn depots(&self, city: &str) -> i64 {
        (spots(city).iter().enumerate())
            .filter(|(i, s)| {
                matches!(s.0, Trade::Docks | Trade::Garage) && self.has_spot(city, *i as u8)
            })
            .map(|(i, _)| {
                let grown = (self.empire.hold(city)).is_some_and(|h| h.grown.contains(&(i as u8)));
                1 + i64::from(grown)
            })
            .sum()
    }

    /// Whether a load can leave from this city: Pops's shop at home, a dock or a garage elsewhere.
    pub fn can_load(&self, city: &str) -> bool {
        self.life.stage != Stage::Childhood && (self.city == city || self.depots(city) > 0)
    }

    /// Whether a load can leave from this very place: `city#slot`.
    pub fn is_depot(&self, spot: &str) -> bool {
        parse_spot(spot).is_some_and(|(city, slot)| {
            (spots(city).get(slot as usize))
                .is_some_and(|s| matches!(s.0, Trade::Docks | Trade::Garage))
                && self.has_spot(city, slot)
                && self.can_load(city)
        })
    }

    /// How many dollars of goods the player's people can move at once, cash aside.
    fn room(&self, from: &str) -> i64 {
        let week = self.weekly_net() + self.empire.take;
        // Big money does not all fit in one truck.
        let size = ROOM - (week / 300).clamp(0, 12) + ROOM_DEPOT * self.depots(from).min(3);
        self.false_floor((week * size / 100).max(ROOM_LEAST))
    }

    /// A stop on the road waits for the player's word, unless they cannot give it.
    fn at_the_phone(&self) -> bool {
        !self.in_prison() && self.life.regent.is_none() && self.life.stage != Stage::LastChapter
    }

    /// The truck stands still until the player says what to do.
    pub fn run_waits(&self) -> bool {
        (self.runs.road.as_ref()).is_some_and(|h| h.stop.is_some())
    }

    /// Whoever drives the load is nowhere else until it lands.
    fn mark_driver(&mut self) {
        let who = (self.runs.road.as_ref()).and_then(|h| h.plan.driver.clone());
        for m in &mut self.crew {
            m.road = who.as_deref() == Some(m.name.as_str());
        }
    }

    /// The two best people for the wheel, then the player.
    fn drivers(&self) -> Vec<(Option<String>, i64)> {
        let mut crew: Vec<_> = (self.crew.iter().filter(|m| m.up()))
            .map(|m| (Some(m.name.clone()), wheel(m.trait_)))
            .collect();
        crew.sort_by_key(|(_, n)| *n);
        crew.truncate(2);
        let own = match self.identity.temperament {
            Temperament::Cool | Temperament::Careful => -2,
            Temperament::Smooth => 0,
            Temperament::Hothead => 4,
        };
        crew.push((None, own));
        crew
    }

    /// The chance that holding on to the whole load works, with whoever is driving.
    fn hold_on(&self, kind: Trouble, driver: Option<&str>) -> u8 {
        let who = match driver {
            Some(name) => (self.crew.iter())
                .find(|m| m.name == name)
                .map_or(0, |m| nerve(kind, m.trait_)),
            None => match (kind, self.identity.temperament) {
                (Trouble::Roadblock, Temperament::Smooth | Temperament::Cool) => 12,
                (_, Temperament::Careful) => 10,
                (Trouble::Tail, Temperament::Hothead) => 10,
                (_, Temperament::Hothead) => -10,
                _ => 4,
            },
        };
        (44 + who + self.difficulty.odds()).clamp(25, 88) as u8
    }
}

impl Table<'_> {
    /// How rough a city is to drive through with a load.
    fn toll(&self, p: &Player, city: &str) -> i64 {
        let Some(c) = self.city(city) else { return 0 };
        let law = if c.heat >= 50 { 2 } else { 0 };
        let rival = (p.nemesis.as_ref())
            .is_some_and(|n| n.gang == c.owner && n.feud == crate::Feud::On && n.truce.is_none());
        law + if c.owner == YOU {
            0
        } else if p.empire.pact(&c.owner, self.tick).is_some() {
            1
        } else if rival {
            9
        } else {
            5
        }
    }

    /// The best road from a city to every other: the shortest, or the calmest.
    fn roads(&self, p: &Player, from: &str, quiet: bool) -> HashMap<String, Road> {
        let hop = if quiet { 3 } else { 1_000 };
        let mut out: HashMap<String, Road> = HashMap::new();
        let mut next = BinaryHeap::from([Reverse((0i64, vec![from.to_owned()]))]);
        while let Some(Reverse((cost, path))) = next.pop() {
            let at = path.last().expect("a road starts somewhere").clone();
            if out.contains_key(&at) {
                continue;
            }
            for n in next_door(&at) {
                if !out.contains_key(n) {
                    let mut far = path.clone();
                    far.push(n.clone());
                    next.push(Reverse((cost + hop + self.toll(p, n), far)));
                }
            }
            out.insert(at, (cost, path));
        }
        out
    }

    fn year(&self) -> i32 {
        date_at(self.tick).year
    }

    /// What one rumour does to a price on a given day, in percent.
    fn rumoured(&self, p: &Player, city: &str, g: &str, tick: u64) -> i64 {
        (p.runs.rumour.as_ref())
            .filter(|r| r.city == city && r.good == g && (r.from..r.until).contains(&tick))
            .map_or(100, |r| if r.up { 100 + WORD } else { 100 - WORD })
    }

    fn buy(&self, p: &Player, city: &str, g: &Good) -> i64 {
        let own = if p.depots(city) > 0 { OWN_BUY } else { 100 };
        g.level(city) * own
    }

    fn sell(&self, p: &Player, city: &str, g: &Good, hops: usize, due: u64) -> i64 {
        let own = if self.city(city).is_some_and(|c| c.owner == YOU) {
            OWN_SELL
        } else {
            100
        };
        let fed = if p.runs.fed(city, &g.id, due) {
            FED
        } else {
            100
        };
        let far = 100 + FAR * (hops as i64 - 1).max(0);
        g.level(city) * own / 100 * fed / 100 * far / 100
            * g.mood(self.year())
            * self.rumoured(p, city, &g.id, due)
            / 100
            * p.sway("road", 100)
            / 100
    }

    /// Every run worth looking at from a city, the most sensible first: up to three things to load,
    /// each to a few cities, by two roads, with three people who could drive.
    pub fn runs(&self, p: &Player, from: &str) -> Vec<RunQuote> {
        if !p.can_load(from) {
            return Vec::new();
        }
        let year = self.year();
        let (reach, cities) = match p.life.stage {
            _ if p.depots(from) > 0 => (3, 3),
            Stage::Childhood | Stage::CornerKid => (1, 1),
            Stage::Crew => (2, 2),
            _ => (3, 3),
        };
        let room = p.room(from).min(p.cash / 2);
        let straight = self.roads(p, from, false);
        let around = self.roads(p, from, true);
        let drivers = p.drivers();
        let depots: i64 = p.trade(Trade::Garage).min(3);
        let mut out: Vec<RunQuote> = Vec::new();
        for g in goods() {
            if !g.sold_in(year) || g.wanted_in(from) {
                continue;
            }
            let buy = self.buy(p, from, g);
            let boxes = room * 10_000 / (g.price * buy).max(1);
            if boxes == 0 {
                continue;
            }
            let cost = (boxes * g.price * buy / 10_000).max(1);
            let mut offers: Vec<RunQuote> = Vec::new();
            for (to, (_, short)) in &straight {
                let hops = short.len() - 1;
                if hops == 0 || hops > reach || g.cheap_in(to) {
                    continue;
                }
                for quiet in [false, true] {
                    let path = if quiet { &around[to].1 } else { short };
                    let legs = path.len() as u64 - 1;
                    let days = (2 * legs + if quiet { 4 } else { 1 }).min(13);
                    let due = self.tick + on_the_clock(days);
                    let keep = if quiet { 100 - LONG_WAY } else { 100 };
                    let full = boxes * g.price * self.sell(p, to, g, hops, due) / 10_000;
                    let sale = full * keep / 100 / 5 * 5;
                    let tolls = path[1..].iter().map(|c| (self.toll(p, c), c));
                    let rough = tolls.clone().max_by_key(|(n, _)| *n).filter(|t| t.0 >= 5);
                    let gangs: i64 = tolls.map(|(n, _)| n).sum();
                    for (driver, hand) in &drivers {
                        let base = 28 + i64::from(p.heat) / 12 - depots - p.difficulty.odds() / 2;
                        let risk = if quiet {
                            (base + hand + gangs / 2 - 5).clamp(6, 50)
                        } else {
                            (base + hand + gangs).clamp(12, 60)
                        };
                        // What trouble leaves on average is what buying your way out leaves.
                        let brings = sale * (100 - risk) + sale * SHARE / 100 * risk;
                        let turns = on_the_clock(days).div_ceil(TICKS_PER_WEEK) as i64;
                        // A week of the player's own time at the wheel is worth something too.
                        let own = if driver.is_none() { cost / 50 } else { 0 };
                        offers.push(RunQuote {
                            plan: RunPlan {
                                from: from.to_owned(),
                                good: g.id.clone(),
                                to: to.clone(),
                                quiet,
                                driver: driver.clone(),
                            },
                            boxes,
                            cost,
                            sale,
                            days,
                            risk: risk as u8,
                            energy: if driver.is_none() { 2 } else { 1 },
                            path: path.clone(),
                            rough: rough.map(|(_, c)| c.clone()),
                            fed: p.runs.fed(to, &g.id, due),
                            worth: (brings / 100 - cost - own) / turns,
                        });
                    }
                }
            }
            sort(&mut offers);
            // Nobody at the desk talks about a load that loses money on average.
            if offers.first().is_none_or(|q| q.worth <= 0) {
                continue;
            }
            // The few cities where it does best.
            let mut best: Vec<String> = Vec::new();
            for q in &offers {
                if !best.contains(&q.plan.to) && best.len() < cities {
                    best.push(q.plan.to.clone());
                }
            }
            offers.retain(|q| best.contains(&q.plan.to));
            out.extend(offers);
        }
        sort(&mut out);
        let mut best: Vec<String> = Vec::new();
        for q in &out {
            if !best.contains(&q.plan.good) && best.len() < 3 {
                best.push(q.plan.good.clone());
            }
        }
        out.retain(|q| best.contains(&q.plan.good));
        out
    }

    /// Why nothing can leave from here now.
    pub fn run_block(&self, p: &Player, quote: Option<&RunQuote>) -> Option<Text> {
        if p.runs.road.is_some() {
            return Some(tx(
                "One load at a time: the last one is still on the road.",
                "Un chargement à la fois : le dernier est encore sur la route.",
            ));
        }
        let Some(q) = quote else {
            return Some(tx(
                "Nobody loads on credit. Come back with more cash.",
                "Personne ne charge à crédit. Reviens avec plus d'argent.",
            ));
        };
        if q.plan.driver.is_none() && p.life.health < crate::campaign::HURT_HEALTH {
            return Some(tx(
                "You can hardly sit up. Let somebody else drive.",
                "Tu tiens à peine assis[|e]. Laisse conduire quelqu'un d'autre.",
            ));
        }
        (p.hustle < q.energy).then(|| {
            tx(
                "Not enough energy this week.",
                "Plus assez d'énergie cette semaine.",
            )
        })
    }
}

/// The most sensible first; ties fall the same way every time.
fn sort(list: &mut [RunQuote]) {
    list.sort_by(|a, b| {
        let key = |q: &RunQuote| (Reverse(q.worth), q.risk, q.energy);
        (key(a).cmp(&key(b)))
            .then_with(|| a.plan.good.cmp(&b.plan.good))
            .then_with(|| a.plan.to.cmp(&b.plan.to))
            .then_with(|| a.plan.quiet.cmp(&b.plan.quiet))
            .then_with(|| a.plan.driver.cmp(&b.plan.driver))
    });
}

/// Days on the road, in ticks.
fn on_the_clock(days: u64) -> u64 {
    (days * TICKS_PER_WEEK).div_ceil(7)
}

impl World {
    /// Loads up and leaves.
    pub fn send_run(&mut self, id: &str, plan: &RunPlan) -> Result<Entry, GameError> {
        // Somebody else at the wheel can leave while the player is in bed.
        self.can_act(id, plan.driver.is_some())?;
        let tick = self.tick;
        let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
        if p.in_first_night() {
            return Err(GameError::FirstNightFirst);
        }
        let t = self.table();
        let q = (t.runs(p, &plan.from).into_iter())
            .find(|q| q.plan == *plan)
            .ok_or(GameError::CannotSpend)?;
        if p.hustle < q.energy {
            return Err(GameError::NoHustle);
        }
        if t.run_block(p, Some(&q)).is_some() {
            return Err(GameError::CannotSpend);
        }
        let g = good(&plan.good).ok_or(GameError::CannotSpend)?;
        let to = t.city(&plan.to).map_or("", |c| &*c.name).to_owned();
        let p = self.player_mut(id)?;
        p.cash -= q.cost;
        p.hustle -= q.energy;
        let n = q.boxes;
        let text = match &plan.driver {
            Some(who) => tx(
                format!("{n} boxes of {}. {who} takes the road to {to}.", g.load.en),
                format!(
                    "{n} cartons de {}. {who} prend la route de {to}.",
                    g.load.fr
                ),
            ),
            None => tx(
                format!("{n} boxes of {}. You take the road to {to}.", g.load.en),
                format!("{n} cartons de {}. Tu prends la route de {to}.", g.load.fr),
            ),
        };
        p.runs.road = Some(Haul {
            due: tick + on_the_clock(q.days),
            left: tick,
            plan: q.plan,
            boxes: q.boxes,
            cost: q.cost,
            sale: q.sale,
            path: q.path,
            risk: q.risk,
            past: false,
            stop: None,
            kept: 100,
        });
        p.mark_driver();
        p.note(tick, text, Tone::Plain);
        p.mark_seen(tick);
        Ok(p.ledger.last().cloned().expect("just written"))
    }

    /// The player's word to a truck in trouble: hold on to everything, or buy a way out.
    pub fn answer_run(&mut self, id: &str, hold: bool) -> Result<Entry, GameError> {
        let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
        if p.campaign_over() {
            return Err(GameError::CampaignOver);
        }
        if !p.run_waits() {
            return Err(GameError::CannotSpend);
        }
        self.settle_stop(id, hold);
        let tick = self.tick;
        let p = self.player_mut(id)?;
        p.mark_seen(tick);
        Ok(p.ledger.last().cloned().expect("just written"))
    }

    /// Moves every truck on by a tick, and starts the rumours.
    pub(crate) fn runs_tick(&mut self) {
        let tick = self.tick;
        for i in 0..self.players.len() {
            let p = &self.players[i];
            if p.life.fallen.is_some() || p.campaign_over() {
                continue;
            }
            let id = p.id.clone();
            let mut rng = Rng::for_tick(self.seed ^ fnv(&id) ^ 0x72_0C, tick);
            if tick.is_multiple_of(TICKS_PER_WEEK) {
                self.whisper(&id, &mut rng);
            }
            let p = &self.players[i];
            let Some(h) = &p.runs.road else { continue };
            if h.stop.is_some() {
                if !p.at_the_phone() {
                    self.settle_stop(&id, h_holds(p));
                }
                continue;
            }
            if !h.past && tick >= h.left + (h.due - h.left) / 2 {
                let stop =
                    (rng.range(1, 100) <= i64::from(h.risk)).then(|| self.trouble(p, h, &mut rng));
                let p = &mut self.players[i];
                let h = p.runs.road.as_mut().expect("still on the road");
                h.past = true;
                h.stop = stop;
                if p.run_waits() {
                    // Nobody to ask: whoever drives does the sensible thing.
                    if !p.at_the_phone() {
                        let hold = h_holds(p);
                        self.settle_stop(&id, hold);
                    }
                    continue;
                }
            }
            if (self.players[i].runs.road.as_ref()).is_some_and(|h| h.stop.is_none()) {
                self.land(&id);
            }
        }
    }

    /// What the truck runs into: the gangs on its road, the Law, or its own engine.
    fn trouble(&self, p: &Player, h: &Haul, rng: &mut Rng) -> Stop {
        let t = self.table();
        let road = &h.path[1..];
        let gangs: i64 = road.iter().map(|c| t.toll(p, c)).sum();
        let law = 7 + i64::from(p.heat) / 8;
        let motor = if h.plan.quiet { 9 } else { 5 };
        let kind = match rng.range(1, gangs + law + motor) {
            n if n <= gangs => Trouble::Tail,
            n if n <= gangs + law => Trouble::Roadblock,
            _ => Trouble::Breakdown,
        };
        let at = if kind == Trouble::Tail {
            road.iter().max_by_key(|c| t.toll(p, c))
        } else {
            road.get(road.len() / 2)
        };
        Stop {
            kind,
            at: at.cloned().unwrap_or_default(),
            chance: p.hold_on(kind, h.plan.driver.as_deref()),
        }
    }

    fn settle_stop(&mut self, id: &str, hold: bool) {
        let tick = self.tick;
        let seed = self.seed ^ fnv(id) ^ 0x57_0B;
        let Ok(p) = self.player_mut(id) else { return };
        let Some(h) = p.runs.road.as_mut() else {
            return;
        };
        let Some(stop) = h.stop.take() else { return };
        // Tied to the day it left: asking twice gives the same answer.
        let held = Rng::for_tick(seed, h.left).range(1, 100) <= i64::from(stop.chance);
        if hold && !held {
            self.lose(id, stop.kind);
            return;
        }
        if !hold {
            h.kept = SHARE;
        }
        if tick < h.due {
            let text = match (hold, stop.kind) {
                (true, Trouble::Tail) => tx(
                    "Three red lights, one alley, and the mirror is empty. The load rolls on.",
                    "Trois feux rouges, une ruelle, et plus personne dans le rétro. Le chargement continue.",
                ),
                (true, Trouble::Roadblock) => tx(
                    "The cop looks at the papers, not at the boxes. The load rolls on.",
                    "Le flic regarde les papiers, pas les cartons. Le chargement continue.",
                ),
                (true, Trouble::Breakdown) => tx(
                    "Nobody looked in the back. At dawn the engine starts, and the load rolls on.",
                    "Personne n'a regardé à l'arrière. À l'aube le moteur démarre, et le chargement continue.",
                ),
                (false, _) => tx(
                    "Half the boxes stay behind. The rest rolls on.",
                    "La moitié des cartons reste derrière. Le reste continue.",
                ),
            };
            p.note(tick, text, Tone::Plain);
        }
        self.land(id);
    }

    /// The load is gone. Only the money in it is lost, and somebody may get hurt.
    fn lose(&mut self, id: &str, kind: Trouble) {
        let tick = self.tick;
        let Ok(p) = self.player_mut(id) else { return };
        let Some(h) = p.runs.road.take() else { return };
        p.mark_driver();
        let cost = h.cost;
        let mut text = match kind {
            Trouble::Tail => tx(
                format!("They cut the road at the third light. The truck is gone: ${cost}."),
                format!("Ils ont coupé la route au troisième feu. Le camion est perdu : {cost} $."),
            ),
            Trouble::Roadblock => tx(
                format!("They open the first box, then all of them. ${cost} in a police garage."),
                format!(
                    "Ils ouvrent le premier carton, puis tous les autres. {cost} $ au garage de la police."
                ),
            ),
            Trouble::Breakdown => tx(
                format!(
                    "In the morning the back doors are open and the truck is empty. ${cost} gone."
                ),
                format!(
                    "Au matin, les portes arrière sont ouvertes et le camion est vide. {cost} $ envolés."
                ),
            ),
        };
        match kind {
            Trouble::Roadblock => p.apply(tick, &[PEffect::Heat(5)]),
            Trouble::Breakdown => {}
            Trouble::Tail => match &h.plan.driver {
                Some(name) => {
                    if let Some(m) = p.crew.iter_mut().find(|m| m.name == *name) {
                        m.hurt = true;
                        m.loyalty = m.loyalty.saturating_sub(6);
                        text.en.push_str(&format!(" {name} is hurt."));
                        text.fr.push_str(&format!(" {name} est à l'hôpital."));
                    }
                }
                None => {
                    p.apply(tick, &[PEffect::Health(-8)]);
                    text.en.push_str(" You walk home with two broken ribs.");
                    text.fr
                        .push_str(" Tu rentres à pied avec deux côtes cassées.");
                }
            },
        }
        p.close_run(tick, h, 0, text);
    }

    /// Sells what is left of the load, if it has arrived.
    fn land(&mut self, id: &str) {
        let (tick, seed) = (self.tick, self.seed ^ fnv(id) ^ 0x1A_4D);
        let Some(h) = self.player(id).and_then(|p| p.runs.road.clone()) else {
            return;
        };
        if tick < h.due || h.stop.is_some() {
            return;
        }
        let mut rng = Rng::for_tick(seed, h.left);
        let sold = h.sale * h.kept / 100 * (100 + rng.range(-HAGGLE, HAGGLE)) / 100;
        let to = (self.cities.iter().find(|c| c.id == h.plan.to))
            .map_or_else(String::new, |c| c.name.clone());
        let g = good(&h.plan.good).map_or_else(|| tx("", ""), |g| g.name.clone());
        let gain = sold - h.cost;
        let text = if h.kept < 100 {
            tx(
                format!("{to} buys what is left of the load for ${sold}."),
                format!("{to} : ce qui reste du chargement part pour {sold} $."),
            )
        } else {
            match rng.range(0, 3) {
                0 => tx(
                    format!("{to}: sold off the tailgate in two hours. ${gain} clear."),
                    format!("{to} : tout vendu au cul du camion en deux heures. {gain} $ net."),
                ),
                1 => tx(
                    format!(
                        "{to}: they were waiting on the loading dock with the cash. ${gain} clear."
                    ),
                    format!("{to} : ils attendaient sur le quai avec le liquide. {gain} $ net."),
                ),
                2 => tx(
                    format!(
                        "{}: one phone call and {to} takes every box. ${gain} clear.",
                        g.en
                    ),
                    format!(
                        "{} : un coup de fil et {to} prend tous les cartons. {gain} $ net.",
                        g.fr
                    ),
                ),
                _ => tx(
                    format!(
                        "{to}: the truck comes back empty and the envelope comes back full. ${gain} clear."
                    ),
                    format!(
                        "{to} : le camion rentre vide, l'enveloppe rentre pleine. {gain} $ net."
                    ),
                ),
            }
        };
        let Ok(p) = self.player_mut(id) else { return };
        p.runs.road = None;
        p.mark_driver();
        p.cash += sold;
        p.apply(tick, &[PEffect::Heat(1)]);
        let until = tick + FED_WEEKS * TICKS_PER_WEEK;
        p.runs.fed.retain(|(_, _, t)| *t > tick);
        p.runs
            .fed
            .push((h.plan.to.clone(), h.plan.good.clone(), until));
        p.close_run(tick, h, sold, text);
        p.gain_rep(tick, 8);
    }

    /// Now and then somebody hears that a city is about to run out of something.
    fn whisper(&mut self, id: &str, rng: &mut Rng) {
        let tick = self.tick;
        let Ok(p) = self.player_mut(id) else { return };
        if p.runs.rumour.as_ref().is_some_and(|r| r.until <= tick) {
            p.runs.rumour = None;
        }
        if p.runs.rumour.is_some() || p.life.stage == Stage::LastChapter || rng.range(1, 100) > 30 {
            return;
        }
        // About a place the player could sell in, so it is news they can use.
        let p = &*p;
        let mut from: Vec<&str> = vec![&p.city];
        from.extend((p.empire.holds.iter().map(|h| &*h.city)).filter(|c| p.depots(c) > 0));
        let from = from[rng.range(0, from.len() as i64 - 1) as usize].to_owned();
        let Some(p) = self.player(id) else { return };
        let mut seen: Vec<(String, String)> = Vec::new();
        for q in self.table().runs(p, &from) {
            let pair = (q.plan.to, q.plan.good);
            if !seen.contains(&pair) {
                seen.push(pair);
            }
        }
        if seen.is_empty() {
            return;
        }
        let (city, good) = seen.swap_remove(rng.range(0, seen.len() as i64 - 1) as usize);
        let up = rng.range(1, 100) <= 65;
        let start = tick + WORD_AHEAD * TICKS_PER_WEEK;
        if let Ok(p) = self.player_mut(id) {
            p.runs.rumour = Some(Rumour {
                city,
                good,
                up,
                from: start,
                until: start + WORD_LASTS * TICKS_PER_WEEK + 1,
            });
        }
    }
}

/// What a sensible driver does alone: hold on when it beats paying up.
fn h_holds(p: &Player) -> bool {
    (p.runs.road.as_ref())
        .and_then(|h| h.stop.as_ref())
        .is_some_and(|s| i64::from(s.chance) > SHARE)
}

impl Player {
    fn close_run(&mut self, tick: u64, h: Haul, sold: i64, text: Text) {
        self.runs.done += 1;
        self.runs.earned += sold - h.cost;
        let tone = if sold > h.cost { Tone::Good } else { Tone::Bad };
        let text = self.says(&text);
        self.runs.last = Some(Landing {
            n: self.runs.done,
            from: h.plan.from,
            to: h.plan.to,
            good: h.plan.good,
            cost: h.cost,
            sold,
            text: text.clone(),
        });
        self.note(tick, text, tone);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::empire::{Hold, Policy};
    use crate::player::CrewMember;

    const ID: &str = "p-runs-0001";

    /// What a sensible player does with a week: answer the truck, then send the best load there is.
    pub(crate) fn haul(w: &mut World, id: &str) {
        let Some(p) = w.player(id) else { return };
        if p.run_waits() {
            let hold = h_holds(p);
            w.answer_run(id, hold).unwrap();
        }
        let p = w.player(id).unwrap();
        let mut from: Vec<String> = vec![p.city.clone()];
        from.extend(p.empire.holds.iter().map(|h| h.city.clone()));
        let t = w.table();
        let best = (from.iter().filter_map(|c| t.runs(p, c).into_iter().next()))
            .max_by_key(|q| q.worth)
            .filter(|q| q.worth > 0);
        if let Some(q) = best {
            let _ = w.send_run(id, &q.plan);
        }
    }

    fn mate(name: &str, trait_: Trait) -> CrewMember {
        CrewMember::new(name, trait_, 70)
    }

    /// Somebody with a crew and a name, and no corner yet.
    fn street(seed: u64, stage: Stage) -> World {
        let mut w = crate::starting_world(seed).unwrap();
        w.join(ID, "Rosa Vance", "", "cleveland").unwrap();
        let p = &mut w.players[0];
        p.situation = None;
        p.life.stage = stage;
        p.cash = 5_000;
        p.hustle = 6;
        p.crew = vec![mate("Lulu", Trait::Driver), mate("Ox", Trait::Muscle)];
        w
    }

    fn rule(w: &mut World, city: &str, income: i64) {
        let c = w.cities.iter_mut().find(|c| c.id == city).unwrap();
        c.owner = YOU.into();
        w.players[0].empire.holds.push(Hold {
            city: city.into(),
            chief: None,
            policy: Policy::Steady,
            grip: 60,
            dug_in: false,
            income,
            grown: Vec::new(),
        });
    }

    fn week(w: &mut World) {
        for _ in 0..TICKS_PER_WEEK {
            w.tick();
        }
    }

    fn best(w: &World) -> RunQuote {
        w.table().runs(&w.players[0], "cleveland").remove(0)
    }

    #[test]
    fn every_city_has_something_to_load_and_somewhere_to_sell_it_every_year() {
        let mut w = street(1, Stage::CornerKid);
        let ids: Vec<String> = w.cities.iter().map(|c| c.id.clone()).collect();
        for g in goods() {
            for c in g.cheap.iter().chain(&g.wanted) {
                assert!(ids.contains(c), "{}: no city {c}", g.id);
            }
            assert!(g.cheap.iter().all(|c| !g.wanted.contains(c)), "{}", g.id);
            assert!((80..=120).contains(&g.mood(g.years.0)), "{}", g.id);
        }
        for year in 1981..=2012 {
            w.tick = (year - 1980) * 365 * 24 / 7 + 24;
            let y = w.table().year();
            let on = goods().iter().filter(|g| g.sold_in(y)).count();
            assert!((5..=6).contains(&on), "{y}: {on} kinds");
            for city in &ids {
                w.players[0].city = city.clone();
                let runs = w.table().runs(&w.players[0], city);
                let mut kinds: Vec<&str> = runs.iter().map(|q| &*q.plan.good).collect();
                kinds.sort_unstable();
                kinds.dedup();
                assert!(kinds.len() > 1, "{city} {y}: only {kinds:?}");
                let q = runs
                    .first()
                    .unwrap_or_else(|| panic!("{city} {y}: nothing"));
                assert!(q.worth > 0, "{city} {y}: nothing worth it, {q:?}");
                assert!(q.profit() * 5 > q.cost, "{city} {y}: thin, {q:?}");
            }
        }
    }

    #[test]
    fn prices_follow_the_map_the_year_and_the_word() {
        let mut w = street(1, Stage::Boss);
        let parts = good("parts").unwrap();
        let sell = |w: &World, city: &str| {
            let t = w.table();
            t.sell(&w.players[0], city, parts, 1, w.tick)
        };
        // Cleveland makes them, Buffalo wants them, Boston is just a city that wants them too.
        assert!(sell(&w, "buffalo") > sell(&w, "detroit"));
        let before = sell(&w, "buffalo");
        rule(&mut w, "buffalo", 900);
        assert!(sell(&w, "buffalo") > before, "your own ground pays more");
        let plain = sell(&w, "buffalo");
        let now = w.tick;
        w.players[0].runs.rumour = Some(Rumour {
            city: "buffalo".into(),
            good: "parts".into(),
            up: true,
            from: now + 48,
            until: now + 120,
        });
        let t = w.table();
        let at = |due| t.sell(&w.players[0], "buffalo", parts, 1, due);
        assert_eq!(at(now + 24), plain, "not yet");
        assert!(at(now + 60) > plain * 12 / 10);
        assert_eq!(at(now + 120), plain, "over");
        w.players[0].runs.rumour = None;
        let own = w.table().buy(&w.players[0], "cleveland", parts);
        rule(&mut w, "cleveland", 1300);
        assert!(w.table().buy(&w.players[0], "cleveland", parts) < own);
        assert!(parts.mood(1980) > parts.mood(1990));
    }

    #[test]
    fn a_rumour_is_heard_two_weeks_ahead_and_comes_true() {
        let mut w = street(4, Stage::Boss);
        w.players[0].luck_seed = 4;
        for _ in 0..60 {
            week(&mut w);
            w.players[0].situation = None;
            if let Some(r) = w.players[0].runs.rumour.clone() {
                assert_eq!(r.from, w.tick + WORD_AHEAD * TICKS_PER_WEEK);
                assert!(r.until > r.from);
                let open = w.table().runs(&w.players[0], "cleveland");
                assert!(open.iter().any(|q| q.plan.good == r.good));
                return;
            }
        }
        panic!("nobody ever hears anything");
    }

    #[test]
    fn the_load_is_capped_by_cash_and_by_what_is_held() {
        let mut w = street(1, Stage::Crew);
        w.players[0].cash = 90_000;
        let small = best(&w).cost;
        assert!(small <= ROOM_LEAST, "no ground, a car boot: {small}");
        rule(&mut w, "cleveland", 1300);
        w.players[0].empire.take = 2_000;
        let big = best(&w).cost;
        assert!(big > small * 4 && big <= 2_000, "{big}");
        w.players[0].cash = 300;
        assert!(best(&w).cost <= 150, "half the cash at most");
        w.players[0].cash = 0;
        let t = w.table();
        assert!(t.runs(&w.players[0], "cleveland").is_empty());
        assert!(t.run_block(&w.players[0], None).is_some());
    }

    #[test]
    fn ground_opens_more_cities_and_safer_roads() {
        let mut w = street(1, Stage::CornerKid);
        let cities = |w: &World| {
            let mut to: Vec<_> = (w.table().runs(&w.players[0], "cleveland").iter())
                .map(|q| q.plan.to.clone())
                .collect();
            to.sort();
            to.dedup();
            to.len()
        };
        assert!(cities(&w) <= 3);
        let few = cities(&w);
        let to = best(&w).plan.to;
        let risk = |w: &World| {
            (w.table().runs(&w.players[0], "cleveland").iter())
                .filter(|q| q.plan.to == to && !q.plan.quiet)
                .map(|q| q.risk)
                .min()
                .unwrap()
        };
        let before = risk(&w);
        rule(&mut w, &to, 900);
        assert!(risk(&w) < before);
        rule(&mut w, "cleveland", 1300);
        assert!(cities(&w) > few);
        // Somewhere with no dock and no garage of the player's, nothing can be loaded.
        assert!(w.table().runs(&w.players[0], "miami").is_empty());
        w.players[0].life.stage = Stage::Childhood;
        assert!(w.table().runs(&w.players[0], "cleveland").is_empty());
    }

    #[test]
    fn the_long_way_is_slower_and_calmer() {
        let w = street(1, Stage::Boss);
        let all = w.table().runs(&w.players[0], "cleveland");
        for q in all.iter().filter(|q| !q.plan.quiet) {
            let slow = all
                .iter()
                .find(|s| {
                    s.plan
                        == RunPlan {
                            quiet: true,
                            ..q.plan.clone()
                        }
                })
                .unwrap();
            assert!(slow.days > q.days && slow.risk < q.risk, "{q:?} {slow:?}");
            assert!(q.days <= 7 && slow.days <= 14);
            assert!(q.risk >= 12 && slow.risk >= 6, "never a sure thing");
        }
    }

    #[test]
    fn a_run_leaves_lands_and_pays_what_it_said() {
        let mut w = street(1, Stage::Crew);
        let q = best(&w);
        let (cash, energy) = (w.players[0].cash, w.players[0].hustle);
        w.send_run(ID, &q.plan).unwrap();
        assert_eq!(w.players[0].cash, cash - q.cost);
        assert_eq!(w.players[0].hustle, energy - q.energy);
        assert!(w.send_run(ID, &q.plan).is_err(), "one at a time");
        w.players[0].runs.road.as_mut().unwrap().risk = 0;
        week(&mut w);
        week(&mut w);
        let last = w.players[0].runs.last.clone().expect("it landed");
        assert_eq!((last.n, last.cost), (1, q.cost));
        let off = (last.sold - q.sale).abs() * 100 / q.sale;
        assert!(off <= HAGGLE, "{} for {}", last.sold, q.sale);
        assert!(w.players[0].runs.road.is_none());
        // That city has had enough for a while.
        let again = w.table().runs(&w.players[0], "cleveland");
        let same =
            (again.iter()).find(|a| (&a.plan.good, &a.plan.to) == (&q.plan.good, &q.plan.to));
        assert!(same.is_none_or(|a| a.fed && a.profit() < q.profit()));
        // A plan nobody offered is refused, whatever the page sends.
        for bad in [
            RunPlan {
                to: "miami".into(),
                ..q.plan.clone()
            },
            RunPlan {
                good: "gold".into(),
                ..q.plan.clone()
            },
            RunPlan {
                driver: Some("Nobody".into()),
                ..q.plan
            },
        ] {
            assert!(w.send_run(ID, &bad).is_err());
        }
    }

    /// Puts a truck in trouble and leaves it there.
    fn stuck(w: &mut World, chance: u8) -> RunQuote {
        let q = best(w);
        w.send_run(ID, &q.plan).unwrap();
        w.players[0].runs.road.as_mut().unwrap().risk = 100;
        while !w.players[0].run_waits() {
            w.tick();
        }
        let h = w.players[0].runs.road.as_mut().unwrap();
        h.stop.as_mut().unwrap().chance = chance;
        q
    }

    #[test]
    fn trouble_waits_for_an_answer_and_costs_only_the_load() {
        let mut w = street(2, Stage::Crew);
        let q = stuck(&mut w, 0);
        for _ in 0..4 {
            week(&mut w);
            w.players[0].situation = None;
        }
        assert!(w.players[0].run_waits(), "it waits as long as it takes");
        let cash = w.players[0].cash;
        w.answer_run(ID, true).unwrap();
        let p = &w.players[0];
        assert_eq!(p.cash, cash, "nothing more to pay");
        assert_eq!(p.runs.last.as_ref().unwrap().sold, 0);
        assert_eq!(p.runs.earned, -q.cost);
        assert!(p.runs.road.is_none() && w.answer_run(ID, true).is_err());

        // Paying up always gets the rest through, on the spot when it is already late.
        let mut w = street(2, Stage::Crew);
        let q = stuck(&mut w, 0);
        week(&mut w);
        w.answer_run(ID, false).unwrap();
        let sold = w.players[0].runs.last.as_ref().unwrap().sold;
        assert!(sold > q.sale * 45 / 100 && sold < q.sale * 55 / 100);
    }

    #[test]
    fn a_driver_who_is_caught_gets_hurt() {
        let mut w = street(2, Stage::Crew);
        stuck(&mut w, 0);
        let h = w.players[0].runs.road.as_mut().unwrap();
        h.stop.as_mut().unwrap().kind = Trouble::Tail;
        h.plan.driver = Some("Lulu".into());
        w.answer_run(ID, true).unwrap();
        assert!(w.players[0].crew[0].hurt);
        // The wheel and the head are not the same people.
        let p = &w.players[0];
        assert!(p.hold_on(Trouble::Tail, Some("Lulu")) > p.hold_on(Trouble::Tail, Some("Ox")));
    }

    #[test]
    fn skipping_weeks_stops_at_a_truck_in_trouble() {
        let mut w = street(2, Stage::Crew);
        let q = best(&w);
        w.send_run(ID, &q.plan).unwrap();
        w.players[0].runs.road.as_mut().unwrap().risk = 100;
        w.fast_forward(ID, 8).unwrap();
        assert!(w.players[0].run_waits() || w.players[0].situation.is_some());
    }

    #[test]
    fn a_run_lands_within_the_year_in_old_age() {
        for seed in 0..12 {
            let mut w = street(seed, Stage::LastChapter);
            w.tick = 25 * 52 * TICKS_PER_WEEK;
            let q = best(&w);
            w.send_run(ID, &q.plan).unwrap();
            // Trouble or not: nobody is asked, whoever drives decides.
            w.players[0].runs.road.as_mut().unwrap().risk = if seed % 2 == 0 { 100 } else { 0 };
            w.end_year(ID).unwrap();
            let p = &w.players[0];
            assert!(p.runs.road.is_none(), "seed {seed}: still out there");
            assert_eq!(p.runs.last.as_ref().unwrap().n, 1);
        }
    }

    #[test]
    fn nobody_waits_for_a_call_from_prison() {
        let mut w = street(2, Stage::Crew);
        stuck(&mut w, 50);
        w.players[0].life.prison_until = Some(w.tick + 900);
        week(&mut w);
        assert!(w.players[0].runs.road.is_none());
        let plan = best(&w).plan;
        assert_eq!(w.send_run(ID, &plan), Err(GameError::InPrison));
    }

    /// Plays the same good week many times: what runs add to what the ground already brings in.
    fn share_of_income(stage: Stage, cities: &[&str], take: i64) -> (i64, i64, i64) {
        let (mut earned, mut runs, mut lost, mut weeks) = (0, 0, 0, 0);
        for seed in 0..40 {
            let mut w = street(seed, stage);
            for c in cities {
                rule(&mut w, c, 1_300);
            }
            let mut seen = 0;
            for _ in 0..50 {
                let p = &mut w.players[0];
                p.cash = 20_000;
                p.hustle = 6;
                p.heat = 20;
                p.situation = None;
                p.empire.take = take;
                p.life.health = 80;
                for m in &mut p.crew {
                    m.hurt = false;
                }
                w.intents.clear();
                haul(&mut w, ID);
                // The road alone: the street, the feud and the cities' own weeks are not the point.
                for _ in 0..TICKS_PER_WEEK {
                    w.tick += 1;
                    w.runs_tick();
                }
                weeks += 1;
                if let Some(l) = w.players[0].runs.last.as_ref().filter(|l| l.n != seen) {
                    seen = l.n;
                    lost += i64::from(l.sold < l.cost);
                }
            }
            let r = &w.players[0].runs;
            earned += r.earned;
            runs += i64::from(r.done);
        }
        println!("{stage:?} {cities:?}: {runs} runs in {weeks} weeks, {earned} earned, {lost}");
        let week = take.max(1);
        (earned * 100 / weeks / week, runs, lost)
    }

    #[test]
    fn runs_add_a_quarter_to_a_half_of_the_income_and_are_never_a_sure_win() {
        let mut shares = Vec::new();
        for (stage, cities, take) in [
            (Stage::Crew, &[][..], 700),
            (Stage::Boss, &["cleveland"][..], 1_500),
            (
                Stage::Kingpin,
                &["cleveland", "detroit", "pittsburgh", "buffalo"][..],
                6_000,
            ),
        ] {
            let (percent, runs, lost) = share_of_income(stage, cities, take);
            println!("  {percent}% of the week's income");
            shares.push(percent);
            assert!(
                runs > 500 && lost * 20 > runs,
                "{stage:?}: {runs} runs, {lost} lost"
            );
        }
        assert!(shares.iter().all(|n| (22..=42).contains(n)), "{shares:?}");
    }

    #[test]
    fn a_save_from_before_the_trucks_still_loads() {
        let old = r#"(id: "player-test-0001", name: "Kid", nickname: "", city: "philly",
            cash: 40, heat: 5, respect: 0, standing: 0, hustle: 3, corners: 0, crew: [],
            flags: [], ledger: [], scheduled: [], situation: None, joined: 0,
            last_situation: 0, actions: 0)"#;
        let p: Player = ron::from_str(old).unwrap();
        assert_eq!(p.runs, Runs::default());
        let mut w = street(2, Stage::Crew);
        stuck(&mut w, 50);
        let back: World = ron::from_str(&ron::to_string(&w).unwrap()).unwrap();
        assert_eq!(back, w);
    }
}
