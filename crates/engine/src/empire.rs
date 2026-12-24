//! The cities: from one neighbourhood to a country. Once the player is a boss they can send a
//! lieutenant against a city, take it place by place (see `street`), run what they win, keep it
//! linked to home, and buy peace or allies among the other gangs.
//!
//! Cities stay in `World::cities`, the same table every gang fights over: a city the player rules
//! is owned by the power `YOU`. `Table` reads that table, for the engine and for the page alike, so
//! the odds a player is shown are the odds that are played.

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::calendar::TICKS_PER_WEEK;
use crate::player::{CrewMember, Entry, GameError, Player, Stage, Tone, Trait, tx};
use crate::progress::EventKind;
use crate::rng::{Rng, fnv};
use crate::street::{Trade, spots};
use crate::turf::{Intent, News, WorldEvent};
use crate::world::{City, Pattern, Personality, Power, Text, World};

/// The power id of the player's own organization.
pub const YOU: &str = "you";
const INK: &str = "#c8201a";
/// The story flag for the player who took their own city.
const TOOK_CITY: &str = "beat_power";
/// The story flag for an unbroken chain of cities from one ocean to the other.
pub const COAST_TO_COAST: &str = "corner_to_coast";
const PACIFIC: [&str; 6] = ["seattle", "portland", "sf", "oakland", "la", "sandiego"];
const ATLANTIC: [&str; 6] = [
    "boston",
    "providence",
    "nyc",
    "newark",
    "baltimore",
    "miami",
];

/// Where a war starts, on a scale where 0 is lost and 100 is won.
pub const FRONT_START: i64 = 35;
const PUSH: i64 = 12;
pub const WAR_HUSTLE: u8 = 2;
/// Cities a boss runs before size starts to cost.
const FREE_CITIES: i64 = 3;
const GRIP_START: u8 = 40;
/// Below this a city may rise against you, and the player is told.
pub const GRIP_LOW: u8 = 25;
/// A chief below this is thinking about it; ten points lower, they may walk off with the city.
pub const SHAKY: u8 = 30;
const TRUCE_WEEKS: u64 = 26;
const ALLY_WEEKS: u64 = 52;

/// How a war is fought.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Plan {
    /// Soldiers in the street: loud, and people get hurt.
    Force,
    /// Buy the gang's people one by one: quiet, quick and dear.
    Buy,
    /// Someone on the inside: cheap and slow, until they are found out.
    Inside,
}

impl Plan {
    pub const ALL: [Plan; 3] = [Plan::Force, Plan::Buy, Plan::Inside];

    fn fits(self, t: Trait) -> bool {
        match self {
            Plan::Force => matches!(t, Trait::Muscle | Trait::Hothead),
            Plan::Buy => matches!(t, Trait::Greedy | Trait::Smart),
            Plan::Inside => matches!(t, Trait::Careful | Trait::Loyal | Trait::Driver),
        }
    }

    /// What this gang's temper makes of the plan.
    fn against(self, p: Personality) -> i64 {
        use Personality::*;
        match (self, p) {
            (Plan::Buy, Merchant | Banker | TollKeeper | Opportunist)
            | (Plan::Inside, Chaotic | Flashy | Diplomat)
            | (Plan::Force, Isolationist | Patient | Schemer) => 4,
            (Plan::Buy, Isolationist | Paranoid)
            | (Plan::Inside, Paranoid | Schemer)
            | (Plan::Force, Defensive | Expansionist) => -4,
            _ => 0,
        }
    }

    /// Weeks of the city's income it takes to start.
    fn price(self) -> i64 {
        match self {
            Plan::Force => 2,
            Plan::Buy => 4,
            Plan::Inside => 1,
        }
    }

    fn pace(self) -> i64 {
        match self {
            Plan::Force => 0,
            Plan::Buy => 4,
            Plan::Inside => -3,
        }
    }
}

/// How a city is ruled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Policy {
    Squeeze,
    #[default]
    Steady,
    Protect,
}

impl Policy {
    pub const ALL: [Policy; 3] = [Policy::Squeeze, Policy::Steady, Policy::Protect];

    /// Percent of the city's income that reaches the player.
    fn share(self) -> i64 {
        match self {
            Policy::Squeeze => 45,
            Policy::Steady => 30,
            Policy::Protect => 18,
        }
    }

    fn grip(self) -> i64 {
        match self {
            Policy::Squeeze => -4,
            Policy::Steady => 1,
            Policy::Protect => 4,
        }
    }
}

/// A city the player rules.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hold {
    pub city: String,
    /// Runs it, and is not in the crew meanwhile.
    pub chief: Option<CrewMember>,
    pub policy: Policy,
    /// 0 to 100: how firmly it is held.
    pub grip: u8,
    /// Ready for the attack that has been announced.
    pub dug_in: bool,
    pub income: i64,
    /// The places the player put money in.
    #[serde(default)]
    pub grown: Vec<u8>,
}

/// The war being fought, one at a time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct War {
    pub city: String,
    pub from: String,
    pub power: String,
    pub lead: CrewMember,
    pub plan: Plan,
    /// 0 is lost, 100 is won.
    pub front: i64,
    /// What the last week did to it.
    pub swing: i64,
    pub weeks: u32,
    /// Reinforced this week already.
    pub pushed: bool,
    pub spent: i64,
    /// The four places of the city, in the order they fall.
    #[serde(default = "in_order")]
    pub order: [u8; 4],
    /// Places the player went after this week.
    #[serde(default)]
    pub hits: u8,
}

fn in_order() -> [u8; 4] {
    [0, 1, 2, 3]
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pact {
    pub power: String,
    pub ally: bool,
    pub until: u64,
}

/// Everything the empire adds to a player. Older saves load with none of it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Empire {
    pub holds: Vec<Hold>,
    pub war: Option<War>,
    pub pacts: Vec<Pact>,
    /// The gang that ran the player's own city before they did: the story still knows it.
    pub ousted: Option<String>,
    /// The home city has been won once, on the map or in the story.
    pub crowned: bool,
    /// What the cities paid last week.
    pub take: i64,
    /// Nobody moves on the player before this tick.
    pub quiet_until: u64,
    /// No new war before this tick: a city just won has to settle first.
    pub settle_until: u64,
    /// Cities whose chief did not follow the heir: they go back at the next turn.
    pub adrift: Vec<String>,
    /// Places the player robbed, and when.
    pub robbed: Vec<(String, u64)>,
    /// Cities shaken by those robberies: a fight for them starts further on.
    pub soft: Vec<(String, u8)>,
}

impl Empire {
    pub fn hold(&self, city: &str) -> Option<&Hold> {
        self.holds.iter().find(|h| h.city == city)
    }

    fn hold_mut(&mut self, city: &str) -> Option<&mut Hold> {
        self.holds.iter_mut().find(|h| h.city == city)
    }

    pub fn pact(&self, power: &str, tick: u64) -> Option<&Pact> {
        (self.pacts.iter()).find(|p| p.power == power && p.until > tick)
    }
}

/// One line of a forecast: what helps, what hurts, and by how much a week.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason {
    pub name: Text,
    pub n: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Forecast {
    pub reasons: Vec<Reason>,
    /// How far the front moves in a week, luck aside.
    pub pace: i64,
    pub cost: i64,
}

impl Forecast {
    /// Weeks to win from `front`, if it goes on like this.
    pub fn weeks(&self, front: i64) -> Option<i64> {
        (self.pace > 0).then(|| ((100 - front).max(0) + self.pace - 1) / self.pace)
    }
}

/// An order for the empire, as the page sends it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Order {
    War {
        city: String,
        plan: Plan,
        lead: String,
    },
    Push,
    PullBack,
    Rule {
        city: String,
        policy: Policy,
    },
    /// Puts a crew member in charge; an empty name calls the chief back.
    Chief {
        city: String,
        name: String,
    },
    DigIn {
        city: String,
    },
    /// Puts money in one of the four places of a city the player holds.
    Grow {
        city: String,
        slot: u8,
    },
    Pact {
        power: String,
        ally: bool,
    },
}

/// City id to the cities next door, both ways. The map never moves, so it is worked out once.
fn links() -> &'static HashMap<String, Vec<String>> {
    static LINKS: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();
    LINKS.get_or_init(|| {
        let w = crate::starting_world(0).expect("data files are valid");
        let mut out: HashMap<String, BTreeSet<String>> = HashMap::new();
        for c in &w.cities {
            for n in w.neighbours(&c.id) {
                out.entry(c.id.clone()).or_default().insert(n.id.clone());
                out.entry(n.id.clone()).or_default().insert(c.id.clone());
            }
        }
        (out.into_iter())
            .map(|(k, v)| (k, v.into_iter().collect()))
            .collect()
    })
}

pub fn next_door(city: &str) -> &'static [String] {
    links().get(city).map_or(&[], Vec::as_slice)
}

fn round(n: i64) -> i64 {
    if n < 100 { n } else { n / 10 * 10 }
}

/// The table as it stands: who holds what, who is moving on whom.
#[derive(Clone, Copy)]
pub struct Table<'a> {
    pub tick: u64,
    pub cities: &'a [City],
    pub powers: &'a [Power],
    pub intents: &'a [Intent],
}

impl<'a> Table<'a> {
    pub fn city(&self, id: &str) -> Option<&'a City> {
        self.cities.iter().find(|c| c.id == id)
    }

    pub fn power(&self, id: &str) -> Option<&'a Power> {
        self.powers.iter().find(|p| p.id == id)
    }

    fn yours(&self, id: &str) -> bool {
        self.city(id).is_some_and(|c| c.owner == YOU)
    }

    /// The player's cities with an unbroken road home. Without the home city, none.
    pub fn linked(&self, p: &Player) -> BTreeSet<&'a str> {
        let mut seen = BTreeSet::new();
        let mut next: VecDeque<&str> = VecDeque::from([p.city.as_str()]);
        while let Some(id) = next.pop_front() {
            let Some(c) = self.city(id).filter(|c| c.owner == YOU) else {
                continue;
            };
            if seen.insert(c.id.as_str()) {
                next.extend(next_door(&c.id).iter().map(String::as_str));
            }
        }
        seen
    }

    /// Where the player can strike: their own city first, then whatever touches what they hold.
    pub fn targets(&self, p: &Player) -> Vec<&'a City> {
        if !p.empire_open() {
            return Vec::new();
        }
        let near = |c: &City| next_door(&c.id).iter().any(|n| self.yours(n));
        (self.cities.iter())
            .filter(|c| c.owner != YOU && (c.id == p.city || near(c)))
            .collect()
    }

    fn held(&self, power: &str) -> i64 {
        self.cities.iter().filter(|c| c.owner == power).count() as i64
    }

    /// How a war for `city` would go, and why.
    pub fn forecast(
        &self,
        p: &Player,
        city: &str,
        plan: Plan,
        lead: &CrewMember,
    ) -> Option<Forecast> {
        let c = self.city(city)?;
        let foe = self.power(&c.owner)?;
        let mut why = Vec::new();
        let mut add = |n: i64, en: &str, fr: &str| {
            if n != 0 {
                why.push(Reason {
                    name: tx(en, fr),
                    n,
                });
            }
        };
        let crew = (p.crew.iter().filter(|m| m.name != lead.name && m.fights())).count() as i64;
        add(3 + crew.min(10) / 2, "Your people", "Tes gens");
        add(plan.pace(), "The method", "La méthode");
        if plan.fits(lead.trait_) {
            add(5, "The right person for it", "La bonne personne pour ça");
        }
        add(
            (lead.loyalty as i64 - 50) / 10,
            "Their loyalty to you",
            "Sa loyauté envers toi",
        );
        add(
            lead.level() as i64 - 1,
            "How good they got",
            "Son expérience",
        );
        add(
            plan.against(foe.personality),
            "How this gang takes it",
            "Le caractère de ce gang",
        );
        let linked = self.linked(p);
        let supplied = c.id == p.city || next_door(&c.id).iter().any(|n| linked.contains(&**n));
        add(
            if supplied { 3 } else { -4 },
            "Home is close",
            "La maison est proche",
        );
        let busy = (self.intents.iter())
            .any(|i| i.power == foe.id || self.city(&i.city).is_some_and(|c| c.owner == foe.id));
        if busy {
            add(5, "They are fighting elsewhere", "Ils se battent ailleurs");
        }
        add(
            p.trade(Trade::Gym).min(3),
            "Your boxing gyms",
            "Tes salles de boxe",
        );
        if c.heat >= 30 {
            add(
                3,
                "The police are on their backs",
                "La police est sur leur dos",
            );
        }
        let allied = (p.empire.pacts.iter()).any(|a| {
            a.ally
                && a.until > self.tick
                && a.power != foe.id
                && next_door(&c.id)
                    .iter()
                    .any(|n| self.city(n).is_some_and(|c| c.owner == a.power))
        });
        if allied {
            add(6, "Your ally next door", "Ton allié juste à côté");
        }
        add(
            -(1 + c.income / 400),
            "The size of the city",
            "La taille de la ville",
        );
        if foe.home_states.contains(&c.state) {
            add(-3, "They are at home", "Ils sont chez eux");
        }
        add(
            -(self.held(&foe.id) / 2).min(4),
            "The cities they hold",
            "Les villes qu'ils tiennent",
        );
        add(
            -(foe.cash / 5_000).clamp(0, 3),
            "Their money",
            "Leur argent",
        );
        add(
            -((self.held(YOU) - FREE_CITIES) * 2 / 3).clamp(0, 12),
            "You are spread thin",
            "Tu es partout à la fois",
        );
        add(p.difficulty.war(), "The difficulty", "La difficulté");
        Some(Forecast {
            pace: why.iter().map(|r| r.n).sum(),
            reasons: why,
            cost: self.war_cost(p, c, plan),
        })
    }

    fn war_cost(&self, p: &Player, c: &City, plan: Plan) -> i64 {
        // The bigger the name, the more everybody asks.
        let name = 100 + 10 * self.held(YOU);
        let cars = 100 - 8 * p.trade(Trade::Garage).min(4);
        round(
            (c.income * plan.price()).max(600) * name / 100 * cars / 100 * p.difficulty.prices()
                / 100,
        )
    }

    /// Weeks before the next war can start.
    pub fn settling(&self, p: &Player) -> u64 {
        (p.empire.settle_until.saturating_sub(self.tick)).div_ceil(TICKS_PER_WEEK)
    }

    /// What one week's reinforcements cost.
    pub fn push_cost(&self, p: &Player) -> i64 {
        let income = (p.empire.war.as_ref())
            .and_then(|w| self.city(&w.city))
            .map_or(0, |c| c.income);
        round((income / 2).max(300) * p.difficulty.prices() / 100)
    }

    /// What a city pays the player in a week.
    pub fn take_of(&self, p: &Player, h: &Hold) -> i64 {
        let link = if self.linked(p).contains(&*h.city) {
            100
        } else {
            50
        };
        let grip = 50 + h.grip as i64 / 2;
        let street = 100 + 12 * h.trade(Trade::Numbers) + 20 * h.trade(Trade::Docks);
        h.income * h.policy.share() / 100 * street / 100 * grip / 100 * link / 100
            * p.difficulty.income()
            / 100
    }

    /// The move announced on one of the player's cities, if there is one.
    pub fn attack(&self) -> Option<&'a Intent> {
        self.intents.iter().find(|i| self.yours(&i.city))
    }

    /// The chance, in percent, that the announced attack takes the city.
    pub fn risk(&self, p: &Player, i: &Intent) -> i64 {
        let Some(h) = p.empire.hold(&i.city) else {
            return 0;
        };
        let stake = (i.stake / 1_500).clamp(0, 12);
        let chief = if h.chief.is_some() { 10 } else { 0 };
        let dug = if h.dug_in { 30 } else { 0 };
        let mode = -p.difficulty.war() * 3;
        (55 + stake + mode - h.grip as i64 * 2 / 5 - chief - dug).clamp(5, 80)
    }

    pub fn dig_cost(&self, p: &Player, city: &str) -> i64 {
        let income = self.city(city).map_or(0, |c| c.income);
        round((income * 3 / 4).max(400) * p.difficulty.prices() / 100)
    }

    pub fn pact_cost(&self, p: &Player, power: &str, ally: bool) -> i64 {
        let worth: i64 = (self.cities.iter())
            .filter(|c| c.owner == power)
            .map(|c| c.income)
            .sum();
        let base = (worth / 2).max(600) * if ally { 5 } else { 2 } / 2;
        round(base * p.difficulty.prices() / 100)
    }

    /// The fewest cities still missing for an unbroken chain from the Pacific to the Atlantic.
    pub fn coast_missing(&self) -> usize {
        self.coast_with("")
    }

    /// Whether taking `city` shortens the road from ocean to ocean.
    pub fn on_the_road(&self, city: &str) -> bool {
        self.coast_with(city) < self.coast_missing()
    }

    /// The cities missing if `more` were the player's too.
    fn coast_with(&self, more: &str) -> usize {
        let cost = |id: &str| usize::from(id != more && !self.yours(id));
        let mut best: HashMap<&str, usize> = HashMap::new();
        let mut next: VecDeque<(&str, usize)> = PACIFIC.iter().map(|c| (*c, cost(c))).collect();
        while let Some((id, n)) = next.pop_front() {
            if best.get(id).is_some_and(|b| *b <= n) {
                continue;
            }
            best.insert(id, n);
            next.extend((next_door(id).iter()).map(|o| (o.as_str(), n + cost(o))));
        }
        (ATLANTIC.iter())
            .filter_map(|c| best.get(c).copied())
            .min()
            .unwrap_or(usize::MAX)
    }

    /// The next step in plain words, and the city it is about when it is out on the map.
    pub fn next_step(&self, p: &Player) -> (Text, Option<String>) {
        let urgent = p.situation.is_some() || p.threat.is_some() || p.foe_warned();
        let corner = p.goal_corner().is_some() && self.attack().is_none();
        match self.goal(p).filter(|_| p.empire_open()) {
            Some((text, city)) if !urgent && !corner => (text, Some(city)),
            _ => (p.goal(), None),
        }
    }

    /// The next step for a boss, and the city it is about.
    pub fn goal(&self, p: &Player) -> Option<(Text, String)> {
        let name = |id: &str| self.city(id).map_or("", |c| &*c.name);
        let gang = |id: &str| {
            self.power(id)
                .map_or_else(|| tx("", ""), |p| p.name.clone())
        };
        if let Some(i) = self.attack() {
            let (city, who) = (name(&i.city), gang(&i.power));
            return Some((
                tx(
                    format!("{} are coming for {city}. Get it ready.", who.en),
                    format!("{city} va être attaquée par {}. Prépare la ville.", who.fr),
                ),
                i.city.clone(),
            ));
        }
        if let Some(w) = &p.empire.war {
            let (city, n) = (name(&w.city), w.taken().len());
            let left = 4 - n;
            return Some((
                tx(
                    match left {
                        4 => {
                            format!("{city}: your people are there. Go and take their first place.")
                        }
                        0 => format!("{city}: only the boss's room is left. Go and get it."),
                        _ => format!(
                            "{city}: {n} of their 4 places are yours. Go and hit the next one."
                        ),
                    },
                    match left {
                        4 => format!(
                            "{city} : tes gens sont sur place. Va prendre une première affaire."
                        ),
                        0 => format!(
                            "{city} : il ne reste que l'arrière-salle du boss. Va la prendre."
                        ),
                        _ => format!(
                            "{city} : tu tiens {n} de leurs 4 affaires. Va prendre la suivante."
                        ),
                    },
                ),
                w.city.clone(),
            ));
        }
        if let Some(h) = (p.empire.holds.iter()).find(|h| h.grip < GRIP_LOW) {
            let city = name(&h.city);
            return Some((
                tx(
                    format!("{city} is slipping. Ease off, or put someone in charge."),
                    format!("{city} t'échappe. Relâche la pression, ou mets quelqu'un à sa tête."),
                ),
                h.city.clone(),
            ));
        }
        let weeks = self.settling(p);
        if weeks > 0 {
            let many = if weeks == 1 { "" } else { "s" };
            let city = &p.empire.holds.last()?.city;
            let name = name(city);
            return Some((
                tx(
                    format!(
                        "{name} is still getting used to you. Next city in {weeks} week{many}."
                    ),
                    format!(
                        "{name} s'habitue encore à toi. Prochaine ville dans {weeks} semaine{many}."
                    ),
                ),
                city.clone(),
            ));
        }
        let lead = p.crew.iter().find(|m| m.up())?;
        let best = (self.targets(p).into_iter())
            .filter(|c| p.empire.pact(&c.owner, self.tick).is_none())
            .filter_map(|c| {
                let f = self.forecast(p, &c.id, Plan::Force, lead)?;
                let road = i64::from(self.on_the_road(&c.id)) * 4;
                Some((c.id == p.city, f.pace + road, c))
            })
            .max_by_key(|(home, pace, _)| (*home, *pace))?
            .2;
        let who = gang(&best.owner);
        let left = self.coast_missing();
        let (mut en, mut fr) = (
            format!("Take {} from {}.", best.name, who.en),
            format!("{} : prends la ville à {}.", best.name, who.fr),
        );
        if !p.empire.holds.is_empty() && left > 0 {
            let (towns, villes) = match left {
                1 => ("city", "ville"),
                _ => ("cities", "villes"),
            };
            en.push_str(&format!(" Coast to coast: {left} {towns} to go."));
            fr.push_str(&format!(" D'un océan à l'autre : encore {left} {villes}."));
        }
        Some((tx(en, fr), best.id.clone()))
    }
}

impl Player {
    /// The country opens to a boss, and stays open after.
    pub fn empire_open(&self) -> bool {
        matches!(
            self.life.stage,
            Stage::Boss | Stage::Kingpin | Stage::LastChapter
        ) || !self.empire.holds.is_empty()
    }

    fn raise(&mut self, flag: &str) {
        if !self.flags.iter().any(|f| f == flag) {
            self.flags.push(flag.into());
        }
    }

    fn call_back(&mut self, m: CrewMember) {
        if !self.crew.iter().any(|c| c.name == m.name) {
            self.crew.push(m);
        }
    }

    /// The heir keeps the cities whose chief believes in the name. The others go their own way.
    pub(crate) fn empire_inherits(&mut self) {
        let e = &mut self.empire;
        e.war = None;
        e.pacts.clear();
        let (kept, lost): (Vec<Hold>, Vec<Hold>) = std::mem::take(&mut e.holds)
            .into_iter()
            .partition(|h| h.chief.as_ref().is_some_and(|c| c.loyalty >= 50));
        e.holds = kept;
        e.adrift.extend(lost.into_iter().map(|h| h.city));
        for h in &mut e.holds {
            h.grip = (h.grip - h.grip / 4).max(GRIP_LOW);
        }
    }
}

impl World {
    pub fn table(&self) -> Table<'_> {
        Table {
            tick: self.tick,
            cities: &self.cities,
            powers: &self.powers,
            intents: &self.intents,
        }
    }

    /// Carries out an order for the player's empire.
    pub fn order(&mut self, id: &str, order: Order) -> Result<Entry, GameError> {
        self.can_act(id, false)?;
        let tick = self.tick;
        match order {
            Order::War { city, plan, lead } => self.wage_war(id, &city, plan, &lead)?,
            Order::Push => {
                let cost = self
                    .table()
                    .push_cost(self.player(id).ok_or(GameError::UnknownPlayer)?);
                let p = self.player_mut(id)?;
                let Some(w) = p.empire.war.as_mut().filter(|w| !w.pushed) else {
                    return Err(GameError::CannotSpend);
                };
                if p.cash < cost {
                    return Err(GameError::CannotAfford);
                }
                w.pushed = true;
                w.front = (w.front + PUSH).min(100);
                w.spent += cost;
                p.cash -= cost;
                p.note(
                    tick,
                    tx(
                        format!("More people on the night bus: ${cost}. The street feels it."),
                        format!("Du monde en plus par le bus de nuit : {cost} $. La rue le sent."),
                    ),
                    Tone::Good,
                );
            }
            Order::PullBack => {
                let p = self.player_mut(id)?;
                let w = p.empire.war.take().ok_or(GameError::CannotSpend)?;
                let back = w.spent * w.front.clamp(0, 60) / 100 / 2;
                p.cash += back;
                let name = w.lead.name.clone();
                p.call_back(w.lead);
                p.note(
                    tick,
                    tx(
                        format!("You call it off. {name} comes home with ${back} of the money."),
                        format!("Tu arrêtes tout. {name} rentre avec {back} $ de la mise."),
                    ),
                    Tone::Plain,
                );
            }
            Order::Rule { city, policy } => {
                let name = self.name_of(&city);
                let p = self.player_mut(id)?;
                let h = p.empire.hold_mut(&city).ok_or(GameError::UnknownCity)?;
                h.policy = policy;
                let text = match policy {
                    Policy::Squeeze => tx(
                        format!("{name} pays more from now on. Nobody there says thank you."),
                        format!("{name} paiera plus, désormais. Là-bas, personne ne dit merci."),
                    ),
                    Policy::Steady => tx(
                        format!("Business as usual in {name}."),
                        format!("{name} : les affaires suivent leur cours."),
                    ),
                    Policy::Protect => tx(
                        format!("You take less from {name}, and look after it. It is noticed."),
                        format!("{name} : tu prends moins, et tu protèges. Ça se remarque."),
                    ),
                };
                p.note(tick, text, Tone::Plain);
            }
            Order::Chief { city, name } => {
                let place = self.name_of(&city);
                let p = self.player_mut(id)?;
                if p.empire.hold(&city).is_none() {
                    return Err(GameError::UnknownCity);
                }
                let new = if name.is_empty() {
                    None
                } else {
                    let i = (p.crew.iter())
                        .position(|m| m.name == name && m.up())
                        .ok_or(GameError::CannotSpend)?;
                    Some(p.crew.remove(i))
                };
                let h = p.empire.hold_mut(&city).expect("just checked");
                let old = std::mem::replace(&mut h.chief, new);
                if let Some(m) = old {
                    p.call_back(m);
                }
                let text = if name.is_empty() {
                    tx(
                        format!("Nobody runs {place} for you now."),
                        format!("{place} : plus personne ne la dirige pour toi."),
                    )
                } else {
                    tx(
                        format!("{name} runs {place} for you."),
                        format!("{place} : c'est {name} qui dirige pour toi."),
                    )
                };
                p.note(tick, text, Tone::Plain);
            }
            Order::DigIn { city } => {
                let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
                let t = self.table();
                let ready = t.attack().is_some_and(|i| i.city == city)
                    && p.empire.hold(&city).is_some_and(|h| !h.dug_in);
                if !ready {
                    return Err(GameError::CannotSpend);
                }
                let (cost, name) = (t.dig_cost(p, &city), self.name_of(&city));
                let p = self.player_mut(id)?;
                if p.cash < cost {
                    return Err(GameError::CannotAfford);
                }
                p.cash -= cost;
                p.empire.hold_mut(&city).expect("just checked").dug_in = true;
                p.note(
                    tick,
                    tx(
                        format!("{name} is ready: lookouts, cars, doors that lock. ${cost}."),
                        format!(
                            "{name} est prête : guetteurs, voitures, portes blindées. {cost} $."
                        ),
                    ),
                    Tone::Good,
                );
            }
            Order::Grow { city, slot } => self.grow_spot(id, &city, slot)?,
            Order::Pact { power, ally } => self.make_pact(id, &power, ally)?,
        }
        let p = self.player_mut(id)?;
        p.mark_seen(tick);
        Ok(p.ledger.last().cloned().expect("just written"))
    }

    fn name_of(&self, city: &str) -> String {
        (self.cities.iter().find(|c| c.id == city)).map_or_else(String::new, |c| c.name.clone())
    }

    fn wage_war(&mut self, id: &str, city: &str, plan: Plan, lead: &str) -> Result<(), GameError> {
        let tick = self.tick;
        let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
        let t = self.table();
        let c = (t.targets(p).into_iter())
            .find(|c| c.id == city)
            .ok_or(GameError::CannotTake)?;
        if p.empire.war.is_some() || t.settling(p) > 0 || p.empire.pact(&c.owner, tick).is_some() {
            return Err(GameError::CannotTake);
        }
        if p.hustle < WAR_HUSTLE {
            return Err(GameError::NoHustle);
        }
        let at = (p.crew.iter())
            .position(|m| m.name == lead && m.up())
            .ok_or(GameError::CannotTake)?;
        let cost = t.war_cost(p, c, plan);
        if p.cash < cost {
            return Err(GameError::CannotAfford);
        }
        let linked = t.linked(p);
        let near = next_door(city);
        let from = (near.iter().find(|n| linked.contains(&***n)))
            .or_else(|| near.iter().find(|n| t.yours(n)))
            .cloned()
            .unwrap_or_else(|| p.city.clone());
        let (power, name) = (c.owner.clone(), c.name.clone());
        let p = self.player_mut(id)?;
        p.cash -= cost;
        p.hustle -= WAR_HUSTLE;
        let lead = p.crew.remove(at);
        let who = lead.name.clone();
        let soft = (p.empire.soft.iter())
            .find(|(c, _)| c == city)
            .map_or(0, |(_, n)| *n);
        p.empire.soft.retain(|(c, _)| c != city);
        p.empire.war = Some(War {
            city: city.into(),
            from,
            power,
            lead,
            plan,
            front: FRONT_START + i64::from(soft),
            swing: 0,
            weeks: 0,
            pushed: false,
            spent: cost,
            order: in_order(),
            hits: 0,
        });
        let text = match plan {
            Plan::Force => tx(
                format!("{who} leaves for {name} with four cars and a list of addresses."),
                format!("{who} part pour {name} avec quatre voitures et une liste d'adresses."),
            ),
            Plan::Buy => tx(
                format!("{who} leaves for {name} with a suitcase. People there have prices."),
                format!("{who} part pour {name} avec une valise. Là-bas, les gens ont un prix."),
            ),
            Plan::Inside => tx(
                format!("{who} takes a room in {name} and a job in the wrong kitchen."),
                format!("{who} prend une chambre à {name} et une place dans la mauvaise cuisine."),
            ),
        };
        p.note(tick, text, Tone::Plain);
        Ok(())
    }

    fn make_pact(&mut self, id: &str, power: &str, ally: bool) -> Result<(), GameError> {
        let tick = self.tick;
        let p = self.player(id).ok_or(GameError::UnknownPlayer)?;
        let foe = (self.power(power))
            .filter(|w| w.id != YOU && p.empire_open())
            .ok_or(GameError::CannotSpend)?;
        let known = p.empire.pact(power, tick);
        let at_war = p.empire.war.as_ref().is_some_and(|w| w.power == power);
        if at_war || known.is_some_and(|k| k.ally || !ally) {
            return Err(GameError::CannotSpend);
        }
        let cost = self.table().pact_cost(p, power, ally);
        if p.cash < cost {
            return Err(GameError::CannotAfford);
        }
        let name = foe.name.clone();
        let weeks = if ally { ALLY_WEEKS } else { TRUCE_WEEKS };
        let mine: BTreeSet<String> = (p.empire.holds.iter().map(|h| h.city.clone())).collect();
        self.intents
            .retain(|i| i.power != power || !mine.contains(&i.city));
        let p = self.player_mut(id)?;
        p.cash -= cost;
        p.empire
            .pacts
            .retain(|k| k.power != power && k.until > tick);
        p.empire.pacts.push(Pact {
            power: power.into(),
            ally,
            until: tick + weeks * TICKS_PER_WEEK,
        });
        let text = if ally {
            tx(
                format!(
                    "A long dinner, ${cost}, two handshakes. {} fight beside you for a year.",
                    name.en
                ),
                format!(
                    "Un long dîner, {cost} $, deux poignées de main. Allié pour un an : {}.",
                    name.fr
                ),
            )
        } else {
            tx(
                format!(
                    "${cost} changes hands. {} leave you alone for six months.",
                    name.en
                ),
                format!(
                    "{cost} $ changent de main. Trêve de six mois : {}.",
                    name.fr
                ),
            )
        };
        p.note(tick, text, Tone::Good);
        Ok(())
    }

    /// Everything that happens to the empire at the end of a week.
    pub(crate) fn empire_week(&mut self) {
        if !self.tick.is_multiple_of(TICKS_PER_WEEK) {
            return;
        }
        for i in 0..self.players.len() {
            let p = &self.players[i];
            if p.campaign_over() || (p.empire == Empire::default() && !p.empire_open()) {
                continue;
            }
            let id = p.id.clone();
            let mut rng = Rng::for_tick(self.seed ^ fnv(&id) ^ 0xE3_91, self.tick);
            self.shed(&id);
            self.crown(&id);
            self.war_week(&id, &mut rng);
            self.rule_week(&id, &mut rng);
            self.threaten(&id, &mut rng);
        }
    }

    /// The story can win the home city too: the map follows it.
    fn crown(&mut self, id: &str) {
        let Some(p) = self.player(id) else { return };
        if p.empire.crowned || !p.has_flag(TOOK_CITY) {
            return;
        }
        let home = p.city.clone();
        self.raise_flag(id);
        if let Some(c) = self.cities.iter().find(|c| c.id == home).cloned() {
            self.annex(id, &c, None);
        }
    }

    /// Puts a city in the player's hands.
    fn annex(&mut self, id: &str, c: &City, chief: Option<CrewMember>) {
        let tick = self.tick;
        if let Some(city) = self.cities.iter_mut().find(|o| o.id == c.id) {
            city.owner = YOU.into();
        }
        self.intents.retain(|i| i.city != c.id);
        self.print(News::Takeover {
            city: c.id.clone(),
            from: c.owner.clone(),
            to: YOU.into(),
        });
        let Ok(p) = self.player_mut(id) else { return };
        p.empire.holds.push(Hold {
            city: c.id.clone(),
            chief,
            policy: Policy::Steady,
            grip: GRIP_START,
            dug_in: false,
            income: c.income,
            grown: Vec::new(),
        });
        if p.city == c.id {
            p.empire.ousted = Some(c.owner.clone());
            p.empire.crowned = true;
            p.raise(TOOK_CITY);
        }
        p.empire.quiet_until = p.empire.quiet_until.max(tick + 6 * TICKS_PER_WEEK);
    }

    /// Hands back the cities that did not follow the heir.
    fn shed(&mut self, id: &str) {
        let Ok(p) = self.player_mut(id) else { return };
        for city in std::mem::take(&mut p.empire.adrift) {
            self.city_lost(id, &city, None);
        }
    }

    /// A city leaves the player's hands: to `to`, or to whoever is strongest next door.
    fn city_lost(&mut self, id: &str, city: &str, to: Option<String>) {
        let tick = self.tick;
        let to = to
            .or_else(|| {
                (next_door(city).iter())
                    .filter_map(|n| self.cities.iter().find(|c| c.id == *n))
                    .filter(|c| c.owner != YOU)
                    .max_by_key(|c| c.income)
                    .map(|c| c.owner.clone())
            })
            .or_else(|| self.player(id)?.empire.ousted.clone())
            .or_else(|| {
                self.powers
                    .iter()
                    .find(|p| p.id != YOU)
                    .map(|p| p.id.clone())
            });
        let (Some(to), Some(c)) = (to, self.cities.iter_mut().find(|c| c.id == city)) else {
            return;
        };
        c.owner = to.clone();
        self.print(News::Takeover {
            city: city.into(),
            from: YOU.into(),
            to,
        });
        self.intents.retain(|i| i.city != city);
        if let Ok(p) = self.player_mut(id) {
            if let Some(at) = p.empire.holds.iter().position(|h| h.city == city) {
                let h = p.empire.holds.remove(at);
                if let Some(mut m) = h.chief {
                    m.hurt = true;
                    m.loyalty = m.loyalty.saturating_sub(15);
                    p.call_back(m);
                }
            }
            if p.city == city {
                p.empire.ousted = None;
            }
            p.empire.quiet_until = tick + 12 * TICKS_PER_WEEK;
        }
    }

    fn print(&mut self, news: News) {
        self.news.push(WorldEvent {
            tick: self.tick,
            news,
        });
    }

    fn war_week(&mut self, id: &str, rng: &mut Rng) {
        let tick = self.tick;
        let Some(p) = self.player(id) else { return };
        let Some(mut w) = p.empire.war.clone() else {
            return;
        };
        let t = self.table();
        let Some(c) = t.city(&w.city).cloned() else {
            return;
        };
        let peace = p.empire.pact(&c.owner, tick).is_some();
        let f = t.forecast(p, &w.city, w.plan, &w.lead);
        let name = c.name.clone();
        let Some(f) = f.filter(|_| c.owner != YOU && !peace) else {
            // The city changed hands meanwhile, to a friend: nothing left to fight for.
            let Ok(p) = self.player_mut(id) else { return };
            p.empire.war = None;
            p.call_back(w.lead);
            p.note(
                tick,
                tx(
                    format!("Nothing left to fight for in {name}. Your people come home."),
                    format!("Plus rien à prendre à {name}. Tes gens rentrent."),
                ),
                Tone::Plain,
            );
            return;
        };
        if w.power != c.owner {
            w.power = c.owner.clone();
        }
        let mut swing = f.pace + rng.range(-6, 6);
        let mut trouble = None;
        match w.plan {
            Plan::Force if rng.range(1, 100) <= 12 => {
                swing -= 8;
                w.lead.loyalty = w.lead.loyalty.saturating_sub(4);
                trouble = Some(tx(
                    "An ambush. You bury two people whose names you had just learned.",
                    "Une embuscade. Tu enterres deux personnes dont tu venais d'apprendre le nom.",
                ));
            }
            Plan::Inside if rng.range(1, 100) <= 10 => {
                swing -= 18;
                trouble = Some(tx(
                    "Someone talked. The room has to be cleared before breakfast.",
                    "Quelqu'un a parlé. Il faut vider la chambre avant le petit-déjeuner.",
                ));
            }
            _ => {}
        }
        // Reinforcements that reach the top settle it: no week of bad luck takes that back.
        let settled = w.front >= 100;
        let had = w.taken().to_vec();
        w.front += swing;
        w.swing = swing;
        w.weeks += 1;
        w.pushed = false;
        w.hits = 0;
        let has = w.taken().to_vec();
        let loud = w.plan == Plan::Force;
        if let Some(c) = self.cities.iter_mut().find(|c| c.id == w.city) {
            c.heat = c.heat.saturating_add(if loud { 8 } else { 2 }).min(100);
        }
        let Ok(p) = self.player_mut(id) else { return };
        if loud {
            p.heat = p.heat.saturating_add(3).min(100);
        }
        if let Some(text) = trouble {
            p.note(tick, text, Tone::Bad);
        }
        if settled || w.front >= 100 {
            self.city_won(id, w, &c);
        } else if w.front <= 0 {
            p.empire.war = None;
            w.lead.hurt = true;
            w.lead.loyalty = w.lead.loyalty.saturating_sub(10);
            let who = w.lead.name.clone();
            p.call_back(w.lead);
            p.respect = (p.respect - 6).max(0);
            let text = tx(
                format!("{name} is lost. {who} comes back on the train, alone, with nothing."),
                format!("{name}, c'est perdu. {who} rentre en train, sans personne et sans rien."),
            );
            p.headline(3, text.clone());
            p.note(tick, text, Tone::Bad);
        } else {
            // What the week did to the street, in one line.
            let door = |s: u8| &spots(&w.city)[s as usize].1;
            if let Some(s) = has.get(had.len()..).and_then(<[u8]>::last) {
                let place = door(*s);
                p.note(
                    tick,
                    tx(
                        format!("{} takes {place} in {name}. It is yours.", w.lead.name),
                        format!("{} prend {place} à {name}. C'est à toi.", w.lead.name),
                    ),
                    Tone::Good,
                );
            } else if let Some(s) = had.get(has.len()..).and_then(<[u8]>::first) {
                let place = door(*s);
                p.note(
                    tick,
                    tx(
                        format!("They take {place} back in the night."),
                        format!("Ils reprennent {place} dans la nuit."),
                    ),
                    Tone::Bad,
                );
            }
            p.empire.war = Some(w);
        }
    }

    fn city_won(&mut self, id: &str, mut w: War, c: &City) {
        let tick = self.tick;
        w.lead.led(tick, &c.name);
        let who = w.lead.name.clone();
        self.raise_flag(id);
        self.annex(id, c, Some(w.lead));
        let coast = self.table().coast_missing() == 0;
        let Ok(p) = self.player_mut(id) else { return };
        p.empire.war = None;
        p.empire.settle_until = tick + p.difficulty.city_settles() * TICKS_PER_WEEK;
        p.respect += 8;
        let text = tx(
            format!("{} is yours. {who} runs it for you.", c.name),
            format!("{} est à toi. {who} la dirige pour toi.", c.name),
        );
        p.headline(4, text.clone());
        p.note(tick, text, Tone::Good);
        let rep = 60;
        p.event(
            tick,
            EventKind::GoalDone {
                name: tx(
                    format!("{} is yours", c.name),
                    format!("{} est à toi", c.name),
                ),
                reward: tx(
                    format!("{who} runs the city. It pays you every week."),
                    format!("{who} dirige la ville. Elle te paie chaque semaine."),
                ),
                rep,
            },
        );
        p.gain_rep(tick, rep);
        if coast && !p.has_flag(COAST_TO_COAST) {
            p.raise(COAST_TO_COAST);
            let text = tx(
                "Corner to coast. You can drive from one ocean to the other and sleep in your own cities every night.",
                "D'un océan à l'autre. Tu peux traverser le pays et dormir chaque nuit dans une ville à toi.",
            );
            p.headline(9, text.clone());
            p.note(tick, text, Tone::Good);
            p.event(
                tick,
                EventKind::GoalDone {
                    name: tx("Corner to coast", "Du coin à la côte"),
                    reward: tx(
                        "One road, two oceans, and your name all the way.",
                        "Une route, deux océans, et ton nom tout du long.",
                    ),
                    rep: 300,
                },
            );
            p.gain_rep(tick, 300);
        }
    }

    /// The player's flag joins the table the first time they win a city.
    fn raise_flag(&mut self, id: &str) {
        if self.power(YOU).is_some() {
            return;
        }
        let Some(p) = self.player(id) else { return };
        let name = p.name.split_whitespace().next().unwrap_or("").to_owned();
        self.powers.push(Power {
            id: YOU.into(),
            name: tx(format!("{name}'s crew"), format!("le clan {name}")),
            boss: p.name.clone(),
            style: tx("Started on one corner", "Parti d'un seul coin"),
            personality: Personality::Patient,
            ink: INK.into(),
            pattern: Pattern::Solid,
            home_states: Vec::new(),
            cash: 0,
        });
    }

    /// Payday in the cities, and how each one bears its rule.
    fn rule_week(&mut self, id: &str, rng: &mut Rng) {
        let tick = self.tick;
        let Some(p) = self.player(id) else { return };
        if p.empire.holds.is_empty() {
            return;
        }
        let t = self.table();
        let take: i64 = p.empire.holds.iter().map(|h| t.take_of(p, h)).sum();
        let linked: BTreeSet<String> = (t.linked(p).into_iter()).map(str::to_owned).collect();
        let hot: BTreeSet<String> = (self.cities.iter())
            .filter(|c| c.owner == YOU && c.heat >= 50)
            .map(|c| c.id.clone())
            .collect();
        let names: HashMap<String, String> = (self.cities.iter())
            .map(|c| (c.id.clone(), c.name.clone()))
            .collect();
        let Ok(p) = self.player_mut(id) else { return };
        p.cash += p.till(take, 0);
        p.empire.take = take;
        let old = p.life.stage == Stage::LastChapter;
        let (mut told, mut lost) = (Vec::new(), Vec::new());
        let mut squeezed = 0u8;
        for h in &mut p.empire.holds {
            let was = h.grip;
            let chief = match &h.chief {
                Some(c) if c.trait_ == Trait::Loyal => 2,
                Some(_) => 1,
                None => -3,
            };
            // In old age a turn is a year: the cities move slower, so there is time to answer.
            let step = if old && !tick.is_multiple_of(8 * TICKS_PER_WEEK) {
                0
            } else {
                h.policy.grip() + chief + h.trade(Trade::Club)
                    - i64::from(!linked.contains(&h.city))
                    - i64::from(hot.contains(&h.city))
            };
            h.grip = (was as i64 + step).clamp(0, 100) as u8;
            squeezed += u8::from(h.policy == Policy::Squeeze);
            let name = names.get(&h.city).cloned().unwrap_or_default();
            let bar = h.trade(Trade::Bar);
            if let Some(c) = h.chief.as_mut() {
                let had = c.loyalty;
                let even = tick.is_multiple_of(2 * TICKS_PER_WEEK);
                if even && had < 85 {
                    c.loyalty += bar as u8;
                }
                match h.policy {
                    Policy::Squeeze if even => c.loyalty = c.loyalty.saturating_sub(1),
                    Policy::Steady if even && had < 70 => c.loyalty += 1,
                    Policy::Protect if had < 80 => c.loyalty += 1,
                    _ => {}
                }
                if had >= SHAKY && c.loyalty < SHAKY {
                    let who = &c.name;
                    told.push(tx(
                        format!("{who} answers the phone late in {name}, and too politely."),
                        format!("{name} : {who} répond tard au téléphone, et trop poliment."),
                    ));
                }
                if c.loyalty < SHAKY - 10 && rng.range(1, 100) <= 3 {
                    let who = c.name.clone();
                    // Gone with the city: a chief who breaks away does not come back.
                    h.chief = None;
                    lost.push((
                        h.city.clone(),
                        tx(
                            format!("{who} changes the locks in {name}. The city answers to someone else now."),
                            format!("{who} change les serrures à {name}. La ville répond à quelqu'un d'autre, maintenant."),
                        ),
                    ));
                    continue;
                }
            }
            if h.grip <= 10 && rng.range(1, 100) <= 30 {
                lost.push((
                    h.city.clone(),
                    tx(
                        format!("{name} rises. By morning there is not one door there that opens for you."),
                        format!("{name} se soulève. Au matin, plus une porte ne s'ouvre pour toi."),
                    ),
                ));
            } else if was >= GRIP_LOW && h.grip < GRIP_LOW {
                told.push(tx(
                    format!("{name} is slipping: shutters down, eyes on the floor."),
                    format!("{name} t'échappe : rideaux baissés, regards au sol."),
                ));
            }
        }
        p.heat = p.heat.saturating_add(squeezed.min(3)).min(100);
        for text in told {
            p.note(tick, text, Tone::Bad);
        }
        for (city, text) in lost {
            if let Ok(p) = self.player_mut(id) {
                p.headline(4, text.clone());
                p.note(tick, text, Tone::Bad);
            }
            self.city_lost(id, &city, None);
        }
    }

    /// Now and then a gang next door announces a move on one of the player's cities, a full turn
    /// ahead, so there is always time to answer.
    fn threaten(&mut self, id: &str, rng: &mut Rng) {
        let tick = self.tick;
        let Some(p) = self.player(id) else { return };
        // An attack nobody could answer is not a fair one.
        let away = p.in_prison() || p.life.regent.is_some() || p.life.stage == Stage::LastChapter;
        if p.empire.holds.is_empty()
            || away
            || tick < p.empire.quiet_until
            || self.table().attack().is_some()
        {
            return;
        }
        // The more there is to take, the more often somebody tries.
        let chance = (4 + p.empire.holds.len() as i64).min(14) * p.difficulty.trouble() / 100;
        if rng.range(1, 100) > chance {
            return;
        }
        let mut open: Vec<(i64, &str, &City)> = Vec::new();
        for h in &p.empire.holds {
            for n in next_door(&h.city) {
                let Some(from) = self.cities.iter().find(|c| c.id == *n) else {
                    continue;
                };
                if from.owner != YOU && p.empire.pact(&from.owner, tick).is_none() {
                    open.push((h.grip as i64, &h.city, from));
                }
            }
        }
        open.sort_by_key(|(grip, city, from)| (*grip, *city, &from.id));
        if open.is_empty() {
            return;
        }
        let pick = rng.range(0, open.len().min(4) as i64 - 1) as usize;
        let (_, city, from) = open[pick];
        let (city, from, power) = (city.to_owned(), from.id.clone(), from.owner.clone());
        let Some(at) = self.powers.iter().position(|w| w.id == power) else {
            return;
        };
        let stake = (self.powers[at].cash / 3).max(0);
        self.powers[at].cash -= stake;
        let (who, name) = (self.powers[at].name.clone(), self.name_of(&city));
        self.intents.push(Intent {
            power,
            from,
            city,
            due: tick + 2 * TICKS_PER_WEEK,
            stake,
        });
        if let Ok(p) = self.player_mut(id) {
            p.note(
                tick,
                tx(
                    format!(
                        "{} are getting ready to move on {name}. You have two weeks.",
                        who.en
                    ),
                    format!(
                        "{name} va être attaquée. Qui vient : {}. Tu as deux semaines.",
                        who.fr
                    ),
                ),
                Tone::Bad,
            );
        }
    }

    /// An announced attack on one of the player's cities lands.
    pub(crate) fn defend(&mut self, i: &Intent, rng: &mut Rng) {
        let tick = self.tick;
        let Some(p) = (self.players.iter()).find(|p| p.empire.hold(&i.city).is_some()) else {
            return;
        };
        let (id, name) = (p.id.clone(), self.name_of(&i.city));
        let risk = self.table().risk(p, i);
        let won = rng.range(1, 100) > risk;
        if won {
            self.print(News::Repelled {
                city: i.city.clone(),
                by: YOU.into(),
                attacker: i.power.clone(),
            });
        } else {
            self.city_lost(&id, &i.city, Some(i.power.clone()));
        }
        let Ok(p) = self.player_mut(&id) else { return };
        let text = if won {
            tx(
                format!("{name} holds. They leave six cars burning on the bridge, all theirs."),
                format!(
                    "{name} tient bon. Ils laissent six voitures en feu sur le pont, toutes à eux."
                ),
            )
        } else {
            tx(
                format!("{name} is gone. They took the city in one night."),
                format!("{name} est tombée. Ils ont pris la ville en une nuit."),
            )
        };
        if won {
            p.respect += 5;
            if let Some(h) = p.empire.hold_mut(&i.city) {
                h.dug_in = false;
                h.grip = (h.grip + 8).min(100);
            }
            p.empire.quiet_until = tick + 10 * TICKS_PER_WEEK;
        }
        p.headline(3, text.clone());
        p.note(tick, text, if won { Tone::Good } else { Tone::Bad });
    }

    /// What a fast-forward must not run past: a war over, a front breaking, an attack announced,
    /// a city lost.
    pub(crate) fn empire_alarm(&self, id: &str) -> (bool, bool, bool, usize) {
        let Some(p) = self.player(id) else {
            return Default::default();
        };
        (
            p.empire.war.is_none(),
            p.empire.war.as_ref().is_some_and(|w| w.front < 20),
            self.table().attack().is_some(),
            p.empire.holds.len(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "p-empire-01";

    fn mate(name: &str, t: Trait) -> CrewMember {
        CrewMember::new(name, t, 70)
    }

    /// A boss in Cleveland with money, people and time.
    fn boss() -> World {
        let mut w = crate::starting_world(3).unwrap();
        w.join(ID, "Rosa Vance", "", "cleveland").unwrap();
        let p = &mut w.players[0];
        p.situation = None;
        p.life.stage = Stage::Boss;
        p.cash = 60_000;
        p.hustle = 6;
        p.crew = vec![
            mate("Ox", Trait::Muscle),
            mate("Lulu", Trait::Driver),
            mate("Deacon", Trait::Smart),
        ];
        w
    }

    fn give(w: &mut World, city: &str) {
        w.raise_flag(ID);
        let c = w.cities.iter_mut().find(|c| c.id == city).unwrap();
        let was = std::mem::replace(&mut c.owner, YOU.into());
        let income = c.income;
        let p = &mut w.players[0];
        if p.city == city {
            p.empire.ousted = Some(was);
        }
        p.empire.holds.push(Hold {
            city: city.into(),
            chief: Some(mate(city, Trait::Smart)),
            policy: Policy::Steady,
            grip: GRIP_START,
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

    fn war(city: &str, plan: Plan, lead: &str) -> Order {
        Order::War {
            city: city.into(),
            plan,
            lead: lead.into(),
        }
    }

    #[test]
    fn the_first_war_is_for_the_players_own_city() {
        let mut w = boss();
        let near = |w: &World| -> Vec<String> {
            (w.table().targets(&w.players[0]).iter())
                .map(|c| c.id.clone())
                .collect()
        };
        assert_eq!(near(&w), ["cleveland"]);
        assert_eq!(
            w.order(ID, war("detroit", Plan::Force, "Ox")).unwrap_err(),
            GameError::CannotTake
        );
        w.players[0].life.stage = Stage::Crew;
        assert!(near(&w).is_empty(), "the country is closed to a small crew");
        w.players[0].life.stage = Stage::Boss;
        give(&mut w, "cleveland");
        let next = near(&w);
        assert!(
            next.len() >= 3 && !next.contains(&"cleveland".into()),
            "{next:?}"
        );
    }

    #[test]
    fn a_war_is_paid_led_and_won_on_the_map() {
        let mut w = boss();
        w.order(ID, war("cleveland", Plan::Force, "Ox")).unwrap();
        let p = &w.players[0];
        assert!(p.cash < 60_000 && p.hustle == 4 && p.crew.len() == 2);
        for _ in 0..40 {
            if w.players[0].empire.war.is_none() {
                break;
            }
            w.players[0].cash = 60_000;
            let _ = w.order(ID, Order::Push);
            week(&mut w);
        }
        let p = &w.players[0];
        assert_eq!(p.empire.holds.len(), 1, "{:?}", p.ledger.last());
        assert_eq!(p.empire.holds[0].chief.as_ref().unwrap().name, "Ox");
        assert_eq!(w.table().city("cleveland").unwrap().owner, YOU);
        assert!(p.has_flag(TOOK_CITY) && p.empire.ousted.is_some());
        assert!(w.power(YOU).is_some());
    }

    #[test]
    fn reinforcements_that_reach_the_top_win_the_city() {
        let mut w = boss();
        w.order(ID, war("cleveland", Plan::Force, "Lulu")).unwrap();
        w.players[0].empire.war.as_mut().unwrap().front = 100 - PUSH;
        w.order(ID, Order::Push).unwrap();
        week(&mut w);
        assert_eq!(w.players[0].empire.holds.len(), 1);
    }

    #[test]
    fn the_right_lead_and_a_link_home_make_a_better_forecast() {
        let mut w = boss();
        give(&mut w, "cleveland");
        let p = &w.players[0];
        let t = w.table();
        let city = t.targets(p)[0].id.clone();
        let pace = |plan, m| t.forecast(p, &city, plan, m).unwrap().pace;
        assert!(pace(Plan::Force, &p.crew[0]) > pace(Plan::Force, &p.crew[1]));
        let f = t.forecast(p, &city, Plan::Force, &p.crew[0]).unwrap();
        assert_eq!(f.pace, f.reasons.iter().map(|r| r.n).sum::<i64>());
        let linked = f.pace;
        // The home city falls: the road home is cut, and the same war gets harder.
        let mut cut = w.clone();
        give(&mut cut, "miami");
        let home = cut.cities.iter_mut().find(|c| c.id == "cleveland").unwrap();
        home.owner = "saints".into();
        let far = cut.table();
        let p = &cut.players[0];
        assert!(far.linked(p).is_empty());
        let tampa = far.forecast(p, "tampa", Plan::Force, &p.crew[0]).unwrap();
        assert!(tampa.reasons.iter().any(|r| r.n == -4));
        assert!(linked > -20);
    }

    #[test]
    fn a_city_cut_off_from_home_pays_half() {
        let mut w = boss();
        give(&mut w, "cleveland");
        give(&mut w, "miami");
        let p = &w.players[0];
        let t = w.table();
        let miami = p.empire.hold("miami").unwrap();
        let cut = t.take_of(p, miami);
        let mut home = p.clone();
        home.city = "miami".into();
        assert_eq!(t.take_of(&home, miami) / 2, cut);
    }

    #[test]
    fn squeezing_pays_now_and_costs_the_city_later() {
        let run = |policy| {
            let mut w = boss();
            give(&mut w, "cleveland");
            w.players[0].empire.quiet_until = u64::MAX;
            w.order(
                ID,
                Order::Rule {
                    city: "cleveland".into(),
                    policy,
                },
            )
            .unwrap();
            week(&mut w);
            let first = w.players[0].empire.take;
            for _ in 0..40 {
                week(&mut w);
            }
            (first, w.players[0].empire.hold("cleveland").map(|h| h.grip))
        };
        let (squeeze, left) = run(Policy::Squeeze);
        let (protect, kept) = run(Policy::Protect);
        assert!(squeeze > protect * 2);
        assert_eq!(left, None, "a squeezed city rises in the end");
        assert_eq!(kept, Some(100));
    }

    #[test]
    fn an_attack_is_announced_two_weeks_ahead_and_digging_in_helps() {
        let mut w = boss();
        give(&mut w, "cleveland");
        w.players[0].difficulty = crate::Difficulty::Hard;
        for _ in 0..200 {
            if w.table().attack().is_some() {
                break;
            }
            w.players[0].situation = None;
            week(&mut w);
        }
        let i = w.table().attack().expect("somebody tries").clone();
        assert!(i.due >= w.tick + TICKS_PER_WEEK, "a whole turn to answer");
        w.players[0].cash = 50_000;
        w.players[0].life.health = 80;
        let before = w.table().risk(&w.players[0], &i);
        w.order(
            ID,
            Order::DigIn {
                city: i.city.clone(),
            },
        )
        .unwrap();
        assert!(w.table().risk(&w.players[0], &i) < before);
        week(&mut w);
        week(&mut w);
        assert!(w.table().attack().is_none_or(|n| n.due != i.due));
    }

    #[test]
    fn a_truce_stops_the_war_both_ways() {
        let mut w = boss();
        give(&mut w, "cleveland");
        let (city, power) = {
            let t = w.table();
            let c = t.targets(&w.players[0])[0];
            (c.id.clone(), c.owner.clone())
        };
        let pact = |ally| Order::Pact {
            power: power.clone(),
            ally,
        };
        w.order(ID, pact(false)).unwrap();
        assert_eq!(
            w.order(ID, war(&city, Plan::Buy, "Deacon")).unwrap_err(),
            GameError::CannotTake
        );
        assert_eq!(
            w.order(ID, pact(false)).unwrap_err(),
            GameError::CannotSpend
        );
        w.players[0].cash = 90_000;
        w.order(ID, pact(true)).unwrap();
        assert!(w.players[0].empire.pact(&power, w.tick).unwrap().ally);
    }

    #[test]
    fn the_country_can_be_crossed_and_it_is_noticed() {
        let mut w = boss();
        let far = w.table().coast_missing();
        assert!((5..=12).contains(&far), "{far}");
        let all: Vec<String> = w.cities.iter().map(|c| c.id.clone()).collect();
        for c in &all[1..] {
            give(&mut w, c);
        }
        assert!(w.table().coast_missing() <= 1);
        let last = w.cities[0].clone();
        let lead = w.players[0].crew.remove(0);
        w.city_won(
            ID,
            War {
                city: last.id.clone(),
                from: "newark".into(),
                power: last.owner.clone(),
                lead,
                plan: Plan::Buy,
                front: 100,
                swing: 0,
                weeks: 3,
                pushed: false,
                spent: 0,
                order: in_order(),
                hits: 0,
            },
            &last,
        );
        assert_eq!(w.table().coast_missing(), 0);
        assert!(w.players[0].has_flag(COAST_TO_COAST));
    }

    #[test]
    fn an_heir_keeps_the_cities_whose_chief_believes_in_the_name() {
        let mut w = boss();
        for c in ["cleveland", "detroit"] {
            give(&mut w, c);
        }
        // A firm grip is loosened by the change of hands, not lost.
        w.players[0].empire.holds[0].grip = 100;
        w.players[0].empire.holds[1].chief.as_mut().unwrap().loyalty = 20;
        w.players[0].empire_inherits();
        assert_eq!(w.players[0].empire.holds[0].grip, 75);
        week(&mut w);
        assert!(w.players[0].empire.hold("cleveland").is_some());
        assert!(w.players[0].empire.hold("detroit").is_none());
        assert_ne!(w.table().city("detroit").unwrap().owner, YOU);
    }
}
